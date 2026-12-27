#!/usr/bin/env bash
# Install Grin for the current user.
#
# Run from the release tarball, or from a source checkout after
# `cargo build --release -p grin-ui`.
#
#   ./install.sh [--shortcut[=ACCELERATOR]] [--no-extension] [--install-deps | --no-deps]
#
#   --shortcut        bind a GNOME keyboard shortcut (default <Super>period)
#   --no-extension    do not install the GNOME Shell paste extension
#   --install-deps    install missing dependencies (xdotool on X11, and the
#                     emoji font) with sudo, without asking
#   --no-deps         never offer to install dependencies

set -euo pipefail

APP_ID=com.darkrockstudios.apps.smile
# Must match the directory name under extension/.
EXT_UUID=smile-extension@mijorus.it
KEYS_SCHEMA=org.gnome.settings-daemon.plugins.media-keys
KEY_PATH=/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/grin/

SRC=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
DATA_HOME=${XDG_DATA_HOME:-$HOME/.local/share}
BIN_DIR=$HOME/.local/bin
BIN=$BIN_DIR/grin

shortcut=""
install_extension=1
deps=ask
for arg in "$@"; do
    case $arg in
        --shortcut) shortcut='<Super>period' ;;
        --shortcut=*) shortcut=${arg#--shortcut=} ;;
        --no-extension) install_extension=0 ;;
        --install-deps) deps=yes ;;
        --no-deps) deps=no ;;
        -h | --help) sed -n '2,13p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "Unknown option: $arg" >&2; exit 1 ;;
    esac
done

have_gsettings_schema() {
    command -v gsettings >/dev/null || return 1
    # Capture first: `grep -q` exiting early would SIGPIPE the writer under pipefail.
    local schemas
    schemas=$(gsettings list-schemas 2>/dev/null) || return 1
    grep -qx "$1" <<<"$schemas"
}

# Append $3 to the string-array key $2 of schema $1 if it is not there yet.
gs_array_add() {
    local cur new
    cur=$(gsettings get "$1" "$2")
    case $cur in *"'$3'"*) return ;; esac
    if [[ $cur == "@as []" || $cur == "[]" ]]; then
        new="['$3']"
    else
        new="${cur%]}, '$3']"
    fi
    gsettings set "$1" "$2" "$new"
}

# Offer to install the packages behind the given logical names
# (xdotool, emoji-font) with the system package manager.
install_missing() {
    local pm="" candidate item pkg
    local -a pkgs=() cmd=()
    for candidate in apt-get dnf pacman zypper; do
        if command -v "$candidate" >/dev/null; then pm=$candidate; break; fi
    done
    if [[ -z $pm ]]; then
        echo "Missing: $*. Install them with your package manager." >&2
        return
    fi

    for item in "$@"; do
        case $item:$pm in
            emoji-font:apt-get) pkg=fonts-noto-color-emoji ;;
            emoji-font:dnf) pkg=google-noto-color-emoji-fonts ;;
            emoji-font:pacman) pkg=noto-fonts-emoji ;;
            emoji-font:zypper) pkg=noto-coloremoji-fonts ;;
            *) pkg=$item ;;
        esac
        pkgs+=("$pkg")
    done

    [[ $EUID -eq 0 ]] || cmd+=(sudo)
    case $pm in
        apt-get) cmd+=(apt-get install -y) ;;
        dnf) cmd+=(dnf install -y) ;;
        pacman) cmd+=(pacman -S --needed --noconfirm) ;;
        zypper) cmd+=(zypper install -y) ;;
    esac
    cmd+=("${pkgs[@]}")

    echo
    echo "Grin needs: ${pkgs[*]}"
    case $deps in
        no)
            echo "Install them with: ${cmd[*]}" >&2
            return
            ;;
        ask)
            if [[ ! -t 0 ]]; then
                echo "Install them with: ${cmd[*]}" >&2
                return
            fi
            local answer
            read -r -p "Run '${cmd[*]}' now? [y/N] " answer
            [[ $answer == [yY]* ]] || return 0
            ;;
    esac
    "${cmd[@]}" || echo "Warning: package installation failed; run it yourself: ${cmd[*]}" >&2
}

src_bin=""
for candidate in "$SRC/grin" "$SRC/target/release/grin"; do
    # Not -x: the tarball may be unpacked on a noexec mount.
    if [[ -f $candidate ]]; then src_bin=$candidate; break; fi
done
if [[ -z $src_bin ]]; then
    echo "Could not find the grin binary. Build it with: cargo build --release -p grin-ui" >&2
    exit 1
fi

echo "Installing Grin..."
# Swap the binary in with a rename: Grin may be running this script to update itself.
install -Dm755 "$src_bin" "$BIN.new"
mv -f "$BIN.new" "$BIN"

sed "s|^Exec=.*|Exec=$BIN|" "$SRC/data/$APP_ID.desktop" |
    install -Dm644 /dev/stdin "$DATA_HOME/applications/$APP_ID.desktop"
install -Dm644 "$SRC/data/icons/hicolor/scalable/apps/$APP_ID.svg" \
    -t "$DATA_HOME/icons/hicolor/scalable/apps"
install -Dm644 "$SRC/data/icons/hicolor/symbolic/apps/$APP_ID-symbolic.svg" \
    -t "$DATA_HOME/icons/hicolor/symbolic/apps"
install -Dm755 "$SRC/uninstall.sh" "$DATA_HOME/$APP_ID/uninstall.sh"

update-desktop-database "$DATA_HOME/applications" 2>/dev/null || true
gtk-update-icon-cache -q "$DATA_HOME/icons/hicolor" 2>/dev/null || true

if [[ $install_extension -eq 1 ]]; then
    ext_dest=$DATA_HOME/gnome-shell/extensions/$EXT_UUID
    ext_upgrade=0
    [[ -d $ext_dest ]] && ext_upgrade=1
    rm -rf "$ext_dest"
    mkdir -p "$(dirname "$ext_dest")"
    cp -r "$SRC/extension/$EXT_UUID" "$ext_dest"
    if [[ $ext_upgrade -eq 1 ]]; then
        : # Leave it off if the user disabled it.
    elif have_gsettings_schema org.gnome.shell; then
        gs_array_add org.gnome.shell enabled-extensions "$EXT_UUID"
    else
        echo "Could not enable the extension automatically; run: gnome-extensions enable $EXT_UUID"
    fi
fi

if [[ -n $shortcut ]]; then
    if have_gsettings_schema $KEYS_SCHEMA; then
        key="$KEYS_SCHEMA.custom-keybinding:$KEY_PATH"
        gsettings set "$key" name "'Grin emoji picker'"
        gsettings set "$key" command "'$BIN'"
        gsettings set "$key" binding "'$shortcut'"
        gs_array_add $KEYS_SCHEMA custom-keybindings "$KEY_PATH"
        echo "Shortcut $shortcut now launches Grin."
    else
        echo "Not on GNOME: bind $BIN to a shortcut in your desktop settings."
    fi
fi

echo
echo "Installed to $BIN"
[[ ":$PATH:" == *":$BIN_DIR:"* ]] || echo "Note: $BIN_DIR is not in your PATH."

missing=()
if [[ ${XDG_SESSION_TYPE:-} != wayland ]]; then
    command -v xdotool >/dev/null || missing+=(xdotool)
fi
fonts=$(fc-list 2>/dev/null || true)
grep -qi "Noto Color Emoji" <<<"$fonts" || missing+=(emoji-font)

if [[ ${#missing[@]} -gt 0 ]]; then
    install_missing "${missing[@]}"
fi

if [[ $install_extension -eq 1 ]]; then
    if [[ $ext_upgrade -eq 1 ]]; then
        echo "The updated paste extension loads at your next login; the current one keeps working until then."
    else
        echo "Log out and back in to load the paste extension (required on Wayland)."
    fi
fi
echo "To remove Grin: $DATA_HOME/$APP_ID/uninstall.sh"
