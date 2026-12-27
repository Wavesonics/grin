# Grin
<p align="center">
  <img width="150" src="docs/com.darkrockstudios.apps.smile.svg">
</p>

A simple emoji picker for GNOME, written in Rust with [iced](https://iced.rs).

Grin is a Rust rewrite of [Smile](https://github.com/mijorus/smile) by mijorus, the original Python/GTK app. I was frustrated with the amount of time it took to launch because the original was written in Python, so Rust was a natural fit to speed things up.

<p align="center">
  <img width="320" alt="Grin emoji picker" src="docs/grin.png">
</p>

##  Support the original author

<a href="https://ko-fi.com/mijorus" align="center">
  <img width="250" src="https://mijorus.it/kofi-support.png">
</a>

##  Install

Download and install the latest release (3.1.1), x86_64 only:

```sh
curl -LO https://github.com/Wavesonics/grin/releases/download/3.1.1/grin-3.1.1-x86_64-linux.tar.gz
tar xzf grin-3.1.1-x86_64-linux.tar.gz
cd grin-3.1.1-x86_64-linux
./install.sh --shortcut
```

Other versions are on the [releases page](https://github.com/Wavesonics/grin/releases).

This installs Grin to `~/.local/bin`, adds a launcher and icons, installs the GNOME Shell paste extension, and with `--shortcut` binds `Super+.` (use `--shortcut='<Super>e'` for another key). `--no-extension` skips the extension. Remove everything with `~/.local/share/com.darkrockstudios.apps.smile/uninstall.sh`.

On a first install, log out and back in so GNOME loads the extension. To upgrade, run the new version's `install.sh` the same way; no logout is needed, and the updated extension loads at your next login.

Requirements: *Noto Color Emoji*, and on X11, `xdotool`. The installer offers to install whichever are missing (`--install-deps` to accept without asking, `--no-deps` to skip the offer). It knows apt, dnf, pacman and zypper.

### Updates

Once a day at launch, Grin asks GitHub for the latest release and shows a bar when there is a newer one. *Update* downloads it, verifies its checksum and runs its installer; your shortcut and extension choices are kept, and the new version starts at the next launch. *Later* hides that version for a week. Turn the check off, or run one by hand, in the settings. This applies to copies installed with `install.sh`, not to Flatpak or source builds.

##  Usage

Run `grin`, search or browse by category, and click an emoji. It is copied to the clipboard and pasted into the app you were using.

| Key | Action |
| --- | --- |
| `Esc`, `Ctrl+Q` | Quit without pasting |
| `Alt+Left` / `Alt+Right` | Previous / next category |
| `Ctrl+Backspace` | Clear the search field |

The `☰` button opens the settings.

### Automatic paste

* **X11**: Grin sends `Ctrl+V` with `xdotool`.
* **Wayland**: Grin emits a D-Bus signal that the extension in `extension/` turns into a paste. Without the extension, `extras/autopaste-service-install.sh` installs a user service that pastes with `dotool`.

### Center new windows on GNOME

```sh
gsettings set org.gnome.mutter center-new-windows true
```

##  Building

You will need a Rust toolchain (1.85 or newer). Emoji are drawn with the system *Noto Color Emoji* font; on X11, `xdotool` sends the paste keystroke.

```sh
cargo run --release -p grin-ui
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
| `grin-data` | Emoji dataset (embedded in the binary) and tag search |
| `grin-config` | Settings, usage history and custom tags (JSON files in the config directory) |
| `grin-dbus` | D-Bus name, signals and extension detection |
| `grin-update` | Finds releases on GitHub, verifies and installs them |
| `grin-ui` | The `grin` binary: the iced application |

The GNOME Shell extension that performs the paste on Wayland lives in `extension/`.

The extension integration relies on this D-Bus contract:

* bus name and interface: `com.darkrockstudios.apps.smile`
* object path: `/com/darkrockstudios/apps/smile/actions`
* signals: `CopiedEmoji(s)` and `CopiedEmojiBroadcast(s)`

##  Changelog
Please check out [https://smile.mijorus.it/changelog](https://smile.mijorus.it/changelog)

##  Third party licences
Awesome resources that made Grin possible:

- [Openmoji](https://openmoji.org/) for the emoji list and english tags
- [Emojibase](https://github.com/milesj/emojibase) for the translated tags

##  Thanks to

- [Emote](https://github.com/tom-james-watson/Emote) for the inspiration and some code
