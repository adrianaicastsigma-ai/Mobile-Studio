# NOTICE - MobileStudio

MobileStudio is a modified fork, not an official Rustudio release.

## Upstream

- Android fork: GoyDevv/Rustudio-Android (https://github.com/GoyDevv/Rustudio-Android), now BludosG/Rustudio-Android (https://github.com/BludosG/Rustudio-Android)
- Original project: rustudio-org/rustudio (https://github.com/rustudio-org/rustudio) - a native Roblox Studio written in Rust. This Android port credits rippelz for the PC rework; see CREDITS.md.

## License

GPL-3.0-only (see LICENSE; LICENSE-MIT is retained from upstream). Copyright in the original and upstream work remains with its respective authors. This fork must comply with the GPL-3.0 license and preserve this attribution.

## Modifications in this fork (MobileStudio)

1. Identity. Android package renamed from com.logosforgestudios.rustudio to com.mobilestudio.android across crates/rustudio-android/manifest.yaml, the Java sources (moved to java/com/mobilestudio/android/), the JNI symbols in crates/rustudio-android/src/lib.rs, the SAF provider authority (com.mobilestudio.android.documents), and the CI workflow. The app label is MobileStudio, so it installs beside upstream instead of overwriting it. The committed classes.dex is regenerated from these Java sources by CI before packaging.
2. Red and black UI. The default dark theme palette (src/theme.rs: dark_palette and the legacy constants) was re-skinned from blue-on-slate to red (#E11D2E accents, selection and tabs) on near-black surfaces.
3. Potato-device defaults. The Android automatic graphics quality now starts at level 1 (src/mech.rs QUALITY_DEFAULT_PHONE) instead of level 3, so low-end devices begin at the lowest quality and Automatic raises it only when the device can take it.
4. In-app naming. Every user-visible name inside the app now reads MobileStudio: menu bar and start page wordmarks, window titles, settings page name (rustudio kept as a hidden alias), dialogs, clipboard messages and log prefixes, file picker roots and default folder/file names, crash report file names, Java notification and SAF names, XML theme template, update prompt, and MCP server identity and config snippets. App storage folders moved from rustudio to mobile-studio in config, data and cache (settings file mobile-studio-settings.json). Internal technical identifiers users never see (crate and library names, egui ids, Lua registry keys, MCP tool names, env vars, saved-place attribute names, rbxtemp asset ids) are unchanged for compatibility.
5. Own release feed. The in-app updater and changelog screens read releases from adrianaicastsigma-ai/Mobile-Studio instead of upstream.
6. Version 1.3.0 (workspace crates in Cargo.toml/Cargo.lock and version_name/version_code in manifest.yaml).
7. CI signing. The universal-apk job signs with this fork's own ANDROID_SIGNING_PEM repository secret; APK file names are mobile-studio-v1.3.0-*.
8. README, fork notices, and issue-template links point at this repository.

9. Mobile/Desktop interface mode also drives the virtual mouse pad and joystick defaults (explicit toggles still win), with a toggle button in the top menu bar.

10. Start screen offers big Mobile and Desktop picker buttons beside the wordmark; the selected mode is highlighted.

11. Potato mode setting for low-end devices (forces lowest quality with shadows, SSAO, bloom, DOF and clouds off and the lite shader on; on by default on Android) and in-app branding renamed to MobileStudio.

Everything else is unchanged upstream code.
