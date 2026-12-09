# AGENTS.md

Smile: GNOME emoji picker (Rust, iced), distributed as a Flatpak. App ID: `com.darkrockstudios.apps.smile`.

## Build & Run

```sh
cargo run --release -p smile-ui     # run
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all
flatpak-builder build/ com.darkrockstudios.apps.smile.json --user --force-clean   # Flatpak build
```

Requires the system *Noto Color Emoji* font at runtime and `wl-copy` on Wayland. No CI beyond the release workflow.

## Layout

Cargo workspace in `crates/`:

- `smile-data`: emoji dataset (`data/emojis.json`, compiled in with `include_str!`) and tag search.
- `smile-config`: `settings.json`, `usage_history.json`, `custom_tags.json` in the user config dir.
- `smile-dbus`: bus name, signals, GNOME extension detection.
- `smile-ui`: the `smile` binary. `main.rs` (state, update, keys), `view.rs`, `theme.rs`, `system.rs` (clipboard, paste keystroke).

`extension/smile-extension@mijorus.it/` is the GNOME Shell extension (JS, loaded by GNOME Shell, not built by cargo). It subscribes to the app's `CopiedEmoji` signal, sets the clipboard, and sends Ctrl+V; it also raises the Smile window above others, matching it by app ID and title `Smile`. It still listens for the legacy `it.mijorus.smile` ID too. GNOME Shell on Wayland only reloads extension code at login.

`data/` holds the desktop file, metainfo, and icons installed by the Flatpak manifest. `extras/` has optional Wayland auto-paste helper scripts.

## Gotchas

- The app ID is also the window `app_id` and the D-Bus name. The D-Bus name, object path `/com/darkrockstudios/apps/smile/actions`, interface, and the `CopiedEmoji` / `CopiedEmojiBroadcast` signals are a contract with the GNOME extension and `extras/` scripts. Do not rename them.
- `usage_history.json` and `custom_tags.json` keep the layout written by the old Python app; do not change their shape.
- Version lives in `[workspace.package]` in the root `Cargo.toml`. The release workflow triggers on any push touching `Cargo.toml`, derives the git tag from that version, and publishes a GitHub release with the flatpak bundle. Keep `data/com.darkrockstudios.apps.smile.metainfo.xml` releases in sync.
- The `smile` module in the Flatpak manifest builds with `--share=network` (fine for local builds). Flathub requires vendored crate sources instead.
- `crates/smile-data/data/` was generated from OpenMoji and Emojibase by scripts that no longer exist; edit them directly.
- Release CI uses `bilelmoussaoui/flatpak-github-actions:gnome-44` even though the manifest targets runtime 50. Trust the manifest.

## Known gaps

- `crates/smile-data/data/locales/*.json` (localized tags) is not loaded by anything; `SearchOpts` supports it.
- `custom_tags.json` and `usage_history.json` can be read and written by `smile-config`, but the UI never loads custom tags or records usage, so the Recents category is always empty.
- The settings screen saves to `settings.json`, but nothing reads those values yet, so the toggles and skin tone have no effect.
- Keyboard focus on emoji does not exist, so `focused_emoji`, `Enter`, `Shift+Enter` and the multi-select buffer are only reachable if a copy fails.
