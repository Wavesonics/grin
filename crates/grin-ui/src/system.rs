//! Clipboard and paste keystroke handling for the current session type.

use std::process::Command;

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
