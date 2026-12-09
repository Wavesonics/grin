//! Clipboard and paste keystroke handling for the current session type.

use std::io::Write;
use std::process::{Command, Stdio};

pub fn is_wayland() -> bool {
    std::env::var("XDG_SESSION_TYPE").is_ok_and(|t| t == "wayland")
}

/// Put `text` on the clipboard.
///
/// On Wayland this goes through `wl-copy`: arboard's lazy data offer can lose a
/// race with the extension's paste.
pub fn copy_to_clipboard(text: &str) -> Result<(), String> {
    if is_wayland() {
        wl_copy(text)
    } else {
        arboard::Clipboard::new()
            .and_then(|mut clipboard| clipboard.set_text(text))
            .map_err(|e| format!("clipboard: {e}"))
    }
}

fn wl_copy(text: &str) -> Result<(), String> {
    let mut child = Command::new("wl-copy")
        .arg("-n")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("wl-copy: {e}"))?;

    // Dropping stdin at the end of the statement signals EOF; wl-copy then
    // forks into the background to serve the selection and the parent exits.
    child
        .stdin
        .take()
        .expect("stdin was piped")
        .write_all(text.as_bytes())
        .map_err(|e| format!("wl-copy: {e}"))?;

    match child.wait() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("wl-copy exited with {status}")),
        Err(e) => Err(format!("wl-copy: {e}")),
    }
}

/// Send Ctrl+V to the focused X11 window.
pub fn send_paste_keystroke() {
    if let Err(e) = Command::new("xdotool").args(["key", "ctrl+v"]).status() {
        eprintln!("xdotool: {e}");
    }
}
