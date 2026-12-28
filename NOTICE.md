# NOTICE - Rustudio Fork

Rustudio Fork is a modified fork, not an official Rustudio release.

## Upstream

- Android fork: GoyDevv/Rustudio-Android (https://github.com/GoyDevv/Rustudio-Android), now BludosG/Rustudio-Android (https://github.com/BludosG/Rustudio-Android)
- Original project: rustudio-org/rustudio (https://github.com/rustudio-org/rustudio) - a native Roblox Studio written in Rust. This Android port credits rippelz for the PC rework; see CREDITS.md.

## License

GPL-3.0-only (see LICENSE; LICENSE-MIT is retained from upstream). Copyright in the original and upstream work remains with its respective authors. This fork must comply with the GPL-3.0 license and preserve this attribution.

## Modifications in this fork

1. Side-by-side identity. Android package renamed from com.logosforgestudios.rustudio to com.rustudiofork.android across crates/rustudio-android/manifest.yaml, the Java sources (moved to java/com/rustudiofork/android/), the JNI symbols in crates/rustudio-android/src/lib.rs, the SAF provider authority (com.rustudiofork.android.documents), and the CI workflow. The app label is now Rustudio Fork, so it installs beside upstream instead of overwriting it. The committed classes.dex is regenerated from these Java sources by CI before packaging.
2. Own release feed. The in-app updater and changelog screens now read releases from adrianaicastsigma-ai/rustudio-fork instead of upstream.
3. Version 1.1.4 (workspace crates in Cargo.toml/Cargo.lock and version_name/version_code in manifest.yaml).
4. CI signing. The universal-apk job signs with this fork's own ANDROID_SIGNING_PEM repository secret; APK and library file names are unchanged from upstream.
5. README, fork notices, and issue-template links point at this repository.

Everything else is unchanged upstream code.
