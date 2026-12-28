//! Check Rust's hard-coded UI text against the egui families available on a
//! clean machine. Tokenize Rust so comments, raw strings and escapes work.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use skrifa::MetadataProvider;

fn collect(tokens: TokenStream, path: &Path, glyphs: &mut BTreeMap<char, BTreeSet<String>>) {
    fn has_ident(tokens: TokenStream, name: &str) -> bool {
        tokens.into_iter().any(|t| match t {
            TokenTree::Ident(id) => id == name,
            TokenTree::Group(g) => has_ident(g.stream(), name),
            _ => false,
        })
    }
    let mut iter = tokens.into_iter().peekable();
    let mut skip_brace = false;
    while let Some(token) = iter.next() {
        match token {
            TokenTree::Punct(p) if p.as_char() == '#' => {
                // #[cfg(test)] item: its brace body is test code, not UI text.
                let cfg_test = match iter.peek() {
                    Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Bracket => {
                        let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                        let is_cfg = matches!(inner.first(), Some(TokenTree::Ident(id)) if id == "cfg");
                        let has_test = has_ident(g.stream(), "test");
                        is_cfg && has_test
                    }
                    _ => false,
                };
                if cfg_test {
                    iter.next();
                    skip_brace = true;
                }
            }
            TokenTree::Punct(p) if p.as_char() == ';' || p.as_char() == ',' => {
                skip_brace = false;
            }
            TokenTree::Group(group) => {
                if skip_brace && group.delimiter() == Delimiter::Brace {
                    skip_brace = false;
                    continue;
                }
                // Doc comments are desugared to #[doc = "..."].
                if group.delimiter() == Delimiter::Bracket
                    && matches!(group.stream().into_iter().next(), Some(TokenTree::Ident(id)) if id == "doc")
                {
                    continue;
                }
                collect(group.stream(), path, glyphs);
            }
            TokenTree::Literal(literal) => {
                let line = literal.span().start().line;
                let Ok(value) = syn::parse2::<syn::Lit>(TokenTree::Literal(literal).into()) else {
                    continue;
                };
                let value = match value {
                    syn::Lit::Str(text) => text.value(),
                    syn::Lit::Char(ch) => ch.value().to_string(),
                    _ => continue,
                };
                for ch in value.chars().filter(|c| !c.is_ascii()) {
                    let file = path.file_name().unwrap().to_str().unwrap();
                    // Private-use codepoints are icon-font and internal glyph
                    // machinery (tabler via ti::glyph, color-glyph and
                    // ligature markers), not UI text to cover here.
                    if ('\u{e000}'..='\u{f8ff}').contains(&ch) {
                        continue;
                    }
                    if matches!(
                        (file, ch),
                        // Unicode transport/segmentation test data.
                        ("scripts.rs" | "writer.rs", '🦊')
                            | ("globals_parity.rs", '\u{200d}')
                        // The Studio font fixtures exercise runtime-provided fonts.
                            | ("gui.rs", 'ו' | 'ל' | 'ם' | 'ע' | 'ש' | '\u{200d}' | '\u{fe0f}' | '🛒')
                        // The Output stack marker is stripped before display.
                            | ("runtime.rs" | "ui_shots.rs", '\u{2063}')
                        // The Android clipboard's seed text is never shown.
                            | ("clipboard.rs", '\u{200b}')
                        // Code that explicitly matches invisible characters.
                            | ("session.rs", '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{feff}')
                            | ("doc.rs", '\u{fffd}')
                    ) {
                        continue;
                    }
                    glyphs
                        .entry(ch)
                        .or_default()
                        .insert(format!("{}:{line}", path.display()));
                }
            }
            _ => {}
        }
    }
}
fn rust_files(dir: &Path, paths: &mut Vec<PathBuf>) {
    for entry in dir.read_dir().unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, paths);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            paths.push(path);
        }
    }
}

#[test]
fn ui_literals_use_bundled_glyphs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = Vec::new();
    rust_files(&root.join("src"), &mut paths);
    if let Ok(crates) = root.join("crates").read_dir() {
        for krate in crates {
            let src = krate.unwrap().path().join("src");
            if src.is_dir() {
                rust_files(&src, &mut paths);
            }
        }
    }

    let mut glyphs = BTreeMap::new();
    for path in paths {
        let source = std::fs::read_to_string(&path).unwrap();
        let tokens = source
            .parse()
            .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        collect(tokens, path.strip_prefix(root).unwrap(), &mut glyphs);
    }

    let defs = rustudio_engine::ti::bundled_fonts();
    let covered = |family: &egui::FontFamily, ch| {
        defs.families[family].iter().any(|name| {
            let font = &defs.font_data[name];
            skrifa::FontRef::from_index(&font.font, font.index)
                .unwrap()
                .charmap()
                .map(ch)
                .is_some()
        })
    };
    for name in ["check", "chevron-down", "pencil", "x"] {
        let (ch, family) = rustudio_engine::ti::glyph(name).unwrap();
        assert!(covered(&family, ch), "Missing bundled icon {name}");
    }
    // A glyph only has to render in one bundled family: symbol fallbacks
    // ship in Proportional only and Builder Mono in Monospace only
    // (ti::install), so requiring both flags family-specific UI glyphs
    // that render fine where they are actually used.
    let missing: Vec<_> = glyphs
        .iter()
        .filter_map(|(&ch, paths)| {
            (!covered(&egui::FontFamily::Proportional, ch)
                && !covered(&egui::FontFamily::Monospace, ch))
            .then(|| format!("{ch} (U+{:04X}) {paths:?}", ch as u32))
        })
        .collect();
    println!(
        "Checked {} glyphs: {}",
        glyphs.len(),
        glyphs.keys().collect::<String>()
    );
    assert!(
        missing.is_empty(),
        "Missing bundled UI glyphs:\n{}",
        missing.join("\n")
    );
}
