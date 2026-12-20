//! Text input for `text:` actions and popup insertion: job accounting, the
//! XDG RemoteDesktop portal backends and temporary clipboard ownership.
//! Used by the mapper and by the shell's popups.

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) mod job;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub use job::MacroText;
mod timing;
pub use timing::TextTiming;

#[cfg(target_os = "linux")]
pub mod clipboard;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod clipboard_transaction;
#[cfg(target_os = "linux")]
pub mod methods;
#[cfg(target_os = "linux")]
pub mod portal;
#[cfg(target_os = "linux")]
pub(crate) mod portal_clipboard;

#[cfg(target_os = "windows")]
mod windows_clipboard;
#[cfg(target_os = "windows")]
pub use windows_clipboard::paste;

/// Character count from which clipboard-capable typing backends paste via
/// the clipboard instead of typing key-by-key.
#[cfg(any(target_os = "linux", target_os = "windows", test))]
pub(crate) const CLIPBOARD_PASTE_THRESHOLD_CHARS: usize = 32;

/// Whether a clipboard-capable typing backend should paste `text` through
/// the clipboard rather than typing it character by character.
#[cfg(any(target_os = "linux", target_os = "windows", test))]
pub(crate) fn prefer_clipboard_paste(text: &str) -> bool {
    text.contains('\n')
        || text.contains('\r')
        || text.chars().take(CLIPBOARD_PASTE_THRESHOLD_CHARS).count()
            >= CLIPBOARD_PASTE_THRESHOLD_CHARS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipboard_paste_threshold_checks_chars_and_newlines() {
        assert!(!prefer_clipboard_paste(""));
        assert!(!prefer_clipboard_paste(&"a".repeat(31)));
        assert!(!prefer_clipboard_paste(&"я".repeat(31)));
        assert!(!prefer_clipboard_paste(&"🙂".repeat(31)));

        assert!(prefer_clipboard_paste(&"a".repeat(32)));
        assert!(prefer_clipboard_paste(&"я".repeat(32)));
        assert!(prefer_clipboard_paste(&"🙂".repeat(32)));

        assert!(prefer_clipboard_paste("a\nb"));
        assert!(prefer_clipboard_paste("a\r\nb"));
        assert!(prefer_clipboard_paste("a\rb"));
    }
}
