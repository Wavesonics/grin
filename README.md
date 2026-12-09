# Smile
<p align="center">
  <img width="150" src="docs/com.darkrockstudios.apps.smile.svg">
</p>

A simple emoji picker for GNOME, written in Rust with [iced](https://iced.rs).

A Rust rewrite of [Smile](https://github.com/mijorus/smile) by mijorus, the original Python/GTK app. I was frustrated with the amount of time it took to launch because the original was written in Python, so Rust was a natural fit to speed things up.

##  Support the original author

<a href="https://ko-fi.com/mijorus" align="center">
  <img width="250" src="https://mijorus.it/kofi-support.png">
</a>

##  Install

Download `smile-<version>-x86_64-linux.tar.gz` from the [releases page](../../releases), then:

```sh
tar xzf smile-*-x86_64-linux.tar.gz
cd smile-*-x86_64-linux
./install.sh --shortcut
```

This installs Smile to `~/.local/bin`, adds a launcher and icons, installs the GNOME Shell paste extension, and with `--shortcut` binds `Super+.` (use `--shortcut='<Super>e'` for another key). Log out and back in afterwards so GNOME loads the extension. `--no-extension` skips it. Remove everything with `~/.local/share/com.darkrockstudios.apps.smile/uninstall.sh`.

Requirements: *Noto Color Emoji* and, on Wayland, `wl-clipboard`; on X11, `xdotool`. The installer offers to install whichever are missing (`--install-deps` to accept without asking, `--no-deps` to skip the offer). It knows apt, dnf, pacman and zypper.

##  Usage

Run `smile`, search or browse by category, and click an emoji. It is copied to the clipboard and pasted into the app you were using.

| Key | Action |
| --- | --- |
| `Esc`, `Ctrl+Q` | Quit without pasting |
| `Alt+Left` / `Alt+Right` | Previous / next category |
| `Ctrl+Backspace` | Clear the search field |

The `☰` button opens the settings.

### Automatic paste

* **X11**: Smile sends `Ctrl+V` with `xdotool`.
* **Wayland**: Smile emits a D-Bus signal that the extension in `extension/` turns into a paste. Without the extension, `extras/autopaste-service-install.sh` installs a user service that pastes with `dotool`.

### Center new windows on GNOME

```sh
gsettings set org.gnome.mutter center-new-windows true
```

##  Building

You will need a Rust toolchain (1.85 or newer). Emoji are drawn with the system *Noto Color Emoji* font, and on Wayland `wl-copy` (from `wl-clipboard`) is used for the clipboard.

```sh
cargo run --release -p smile-ui
```

### Flatpak

You will need `flatpak`, `flatpak-builder`, `org.gnome.Platform//50`, `org.gnome.Sdk//50` and the matching `org.freedesktop.Sdk.Extension.rust-stable`.

```sh
# kill any running instance
flatpak kill com.darkrockstudios.apps.smile

# build and run
flatpak-builder build/ com.darkrockstudios.apps.smile.json --user --force-clean
flatpak-builder --run build/ com.darkrockstudios.apps.smile.json smile

# build and install
flatpak-builder build/ com.darkrockstudios.apps.smile.json --user --install --force-clean
```

##  Layout

| Crate | Purpose |
| --- | --- |
| `smile-data` | Emoji dataset (embedded in the binary) and tag search |
| `smile-config` | Settings, usage history and custom tags (JSON files in the config directory) |
| `smile-dbus` | D-Bus name, signals and extension detection |
| `smile-ui` | The `smile` binary: the iced application |

The GNOME Shell extension that performs the paste on Wayland lives in `extension/`.

The extension integration relies on this D-Bus contract:

* bus name and interface: `com.darkrockstudios.apps.smile`
* object path: `/com/darkrockstudios/apps/smile/actions`
* signals: `CopiedEmoji(s)` and `CopiedEmojiBroadcast(s)`

##  Changelog
Please check out [https://smile.mijorus.it/changelog](https://smile.mijorus.it/changelog)

##  Third party licences
Awesome resources that made Smile possible:

- [Openmoji](https://openmoji.org/) for the emoji list and english tags
- [Emojibase](https://github.com/milesj/emojibase) for the translated tags

##  Thanks to

- [Emote](https://github.com/tom-james-watson/Emote) for the inspiration and some code
