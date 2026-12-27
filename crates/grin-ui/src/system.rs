//! Clipboard, paste keystroke and other access to the user's system.

use grin_dbus::GNOME_EXTENSION_UUID;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn is_wayland() -> bool {
    std::env::var("XDG_SESSION_TYPE").is_ok_and(|t| t == "wayland")
}

/// Put `text` on the clipboard outside Wayland. On Wayland the clipboard is set
/// through iced's window clipboard instead: the focused window is the only
/// client GNOME lets own the selection, and Mutter keeps the text after exit.
pub fn copy_to_clipboard(text: &str) -> Result<(), String> {
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(text))
        .map_err(|e| format!("clipboard: {e}"))
}

/// Send Ctrl+V to the focused X11 window.
pub fn send_paste_keystroke() {
    if let Err(e) = Command::new("xdotool").args(["key", "ctrl+v"]).status() {
        eprintln!("xdotool: {e}");
    }
}

/// Whether this is the copy `install.sh` put in place, on a platform that
/// releases are built for. Other builds are updated by other means.
pub fn updates_supported() -> bool {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64"))
        || Path::new("/.flatpak-info").exists()
    {
        return false;
    }
    let installed =
        dirs::home_dir().and_then(|home| home.join(".local/bin/grin").canonicalize().ok());
    let running = std::env::current_exe()
        .and_then(|exe| exe.canonicalize())
        .ok();
    installed.is_some() && installed == running
}

/// Whether the paste extension's files are installed for this user.
pub fn extension_present() -> bool {
    dirs::data_dir().is_some_and(|dir| {
        dir.join("gnome-shell/extensions")
            .join(GNOME_EXTENSION_UUID)
            .is_dir()
    })
}

pub fn open_url(url: &str) {
    if let Err(e) = Command::new("xdg-open").arg(url).spawn() {
        eprintln!("xdg-open: {e}");
    }
}

pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}
