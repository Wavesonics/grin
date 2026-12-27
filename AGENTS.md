# AGENTS.md

Grin: GNOME emoji picker (Rust, iced), distributed as a GitHub release tarball with an install script. App ID: `com.darkrockstudios.apps.smile`.

## Build & Run

```sh
cargo run --release -p grin-ui     # run
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all
scripts/make-tarball.sh             # release tarball into dist/
```

Requires the system *Noto Color Emoji* font at runtime and `xdotool` on X11.

## Layout

Cargo workspace in `crates/`:

- `grin-data`: emoji dataset (`data/emojis.json`, compiled in with `include_str!`) and tag search.
- `grin-config`: `settings.json`, `usage_history.json`, `custom_tags.json`, `grin_update.json` in the user config dir.
- `grin-dbus`: bus name, signals, GNOME extension detection.
- `grin-update`: finds the latest GitHub release, decides whether to offer it, downloads, verifies and runs its `install.sh`. Blocking calls.
- `grin-ui`: the `grin` binary. `main.rs` (state, update, keys), `updater.rs` (update flow), `view.rs`, `theme.rs`, `system.rs` (clipboard, paste keystroke, install detection).

On Wayland the app sets the clipboard through iced's window clipboard, not `wl-copy`: GNOME has no data-control protocol, so `wl-copy` needs focus, shows a "wl-copy is ready" notification and blocks.

`extension/smile-extension@mijorus.it/` is the GNOME Shell extension (JS, loaded by GNOME Shell, not built by cargo). It subscribes to the app's `CopiedEmoji` signal, sets the clipboard, and sends Ctrl+V; it also raises the Grin window above others, matching it by app ID and title `Grin` (the original `Smile` title and the `it.mijorus.smile` ID are still accepted). The extension keeps its `smile-extension@mijorus.it` UUID and the app ID and D-Bus names keep `smile` so installed copies keep working. GNOME Shell on Wayland only reloads extension code at login.

`data/` holds the desktop file, metainfo, and icons installed by `install.sh` and the Flatpak manifest. `extras/` has optional Wayland auto-paste helper scripts.

## Gotchas

- The app ID is also the window `app_id` and the D-Bus name. The D-Bus name, object path `/com/darkrockstudios/apps/smile/actions`, interface, and the `CopiedEmoji` / `CopiedEmojiBroadcast` signals are a contract with the GNOME extension and `extras/` scripts. Do not rename them.
- `usage_history.json` and `custom_tags.json` keep the layout written by the old Python app; do not change their shape.
- Releases: push a semver tag (`1.2.3` or `v1.2.3`, optional `-rc.1` suffix) on a commit that is on `main`. `.github/workflows/release.yml` checks the tag is semver, is on `main`, and matches `version` in `[workspace.package]` in the root `Cargo.toml`, then runs the tests and publishes `scripts/make-tarball.sh`'s tarball as a GitHub release. Bump `Cargo.toml` (and the `data/com.darkrockstudios.apps.smile.metainfo.xml` releases) before tagging.
- Installed copies update themselves from GitHub releases. The tarball name `grin-<version>-x86_64-linux.tar.gz`, its top directory, and `install.sh`'s `--no-deps` and `--no-extension` flags are a contract with them. Do not rename them.
- Quit through `App::finish`, not `iced::exit()`: it waits for a running update.
- `install.sh` / `uninstall.sh` ship in the tarball and also work from a source checkout. They hard-code the extension UUID; keep it in sync with `extension/` and `grin-dbus`'s `GNOME_EXTENSION_UUID`.
- The Flatpak manifest is for local builds only (it builds with `--share=network`) and is not part of the release. It is untested.
- `crates/grin-data/data/` was generated from OpenMoji and Emojibase by scripts that no longer exist; edit them directly.

## Known gaps

- `crates/grin-data/data/locales/*.json` (localized tags) is not loaded by anything; `SearchOpts` supports it.
- `custom_tags.json` and `usage_history.json` can be read and written by `grin-config`, but the UI never loads custom tags or records usage, so the Recents category is always empty.
- The settings screen saves to `settings.json`, but only `check_for_updates` is read, so the other toggles and the skin tone have no effect.
