#!/usr/bin/env bash
# Remove Smile and its GNOME Shell extension for the current user.
# Settings and history in ~/.config are left alone.

set -euo pipefail

APP_ID=com.darkrockstudios.apps.smile
EXT_UUID=smile-extension@mijorus.it
KEYS_SCHEMA=org.gnome.settings-daemon.plugins.media-keys
KEY_PATH=/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/smile/

DATA_HOME=${XDG_DATA_HOME:-$HOME/.local/share}

have_gsettings_schema() {
    command -v gsettings >/dev/null || return 1
    # Capture first: `grep -q` exiting early would SIGPIPE the writer under pipefail.
    local schemas
    schemas=$(gsettings list-schemas 2>/dev/null) || return 1
    grep -qx "$1" <<<"$schemas"
}

# Remove $3 from the string-array key $2 of schema $1.
gs_array_remove() {
    local cur new
    cur=$(gsettings get "$1" "$2")
    case $cur in *"'$3'"*) ;; *) return ;; esac
    new=$(sed -e "s|, '$3'||" -e "s|'$3', ||" -e "s|'$3'||" <<<"$cur")
    [[ $new == "[]" ]] && new="@as []"
    gsettings set "$1" "$2" "$new"
}

rm -f "$HOME/.local/bin/smile" \
    "$DATA_HOME/applications/$APP_ID.desktop" \
    "$DATA_HOME/icons/hicolor/scalable/apps/$APP_ID.svg" \
    "$DATA_HOME/icons/hicolor/symbolic/apps/$APP_ID-symbolic.svg"
rm -rf "$DATA_HOME/gnome-shell/extensions/$EXT_UUID"

if have_gsettings_schema org.gnome.shell; then
    gs_array_remove org.gnome.shell enabled-extensions "$EXT_UUID"
fi
if have_gsettings_schema $KEYS_SCHEMA; then
    gs_array_remove $KEYS_SCHEMA custom-keybindings "$KEY_PATH"
    key="$KEYS_SCHEMA.custom-keybinding:$KEY_PATH"
    for k in name command binding; do gsettings reset "$key" "$k"; done
fi

update-desktop-database "$DATA_HOME/applications" 2>/dev/null || true
gtk-update-icon-cache -q "$DATA_HOME/icons/hicolor" 2>/dev/null || true

# Last, since this script may be running from this directory.
rm -rf "$DATA_HOME/$APP_ID"
echo "Smile removed. Log out and back in to unload the extension."
