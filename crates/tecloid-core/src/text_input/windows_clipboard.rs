//! One native paste with temporary ownership of the Windows clipboard.

use std::cell::{Cell, RefCell};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::{
    Foundation::{GetLastError, HANDLE, HWND, LPARAM, LRESULT, SetLastError, WIN32_ERROR, WPARAM},
    Graphics::Gdi::{CopyEnhMetaFileW, HENHMETAFILE},
    System::{
        Com::{STGMEDIUM, STGMEDIUM_0, TYMED_ENHMF, TYMED_GDI, TYMED_HGLOBAL, TYMED_MFPICT},
        DataExchange::{
            CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData,
            GetClipboardOwner, IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW,
            SetClipboardData,
        },
        LibraryLoader::GetModuleHandleW,
        Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock},
        Ole::{
            CF_BITMAP, CF_DSPBITMAP, CF_DSPENHMETAFILE, CF_DSPMETAFILEPICT, CF_DSPTEXT,
            CF_ENHMETAFILE, CF_METAFILEPICT, CF_PALETTE, CF_UNICODETEXT, CLIPBOARD_FORMAT,
            OleDuplicateData, ReleaseStgMedium,
        },
    },
    UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, HWND_MESSAGE, MSG,
        PM_REMOVE, PeekMessageW, RegisterClassW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_RENDERFORMAT,
        WNDCLASSW,
    },
};
use windows::core::{PCWSTR, w};

use super::clipboard_transaction::{
    DATA_CONTROL_GRACE, PasteFailure, PasteProgress, SavedSelection,
};

const CLIPBOARD_WINDOW: PCWSTR = w!("TecloidPaste");
const TRANSFER_TIMEOUT: Duration = Duration::from_secs(2);
const RETRY_INTERVAL: Duration = Duration::from_millis(5);
const MAX_FORMATS: usize = 128;
const MAX_SNAPSHOT_BYTES: usize = 64 * 1024 * 1024;

static PASTE: Mutex<()> = Mutex::new(());
static WINDOW_CLASS: OnceLock<Result<(), String>> = OnceLock::new();

thread_local! {
    static RENDER: RefCell<Option<ClipboardData>> = const { RefCell::new(None) };
    static RENDERED: Cell<bool> = const { Cell::new(false) };
}

struct ClipboardData {
    format: u32,
    handle: HANDLE,
    medium: u32,
}

impl ClipboardData {
    fn from_bytes(format: u32, bytes: &[u8]) -> Result<Self, String> {
        let handle = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len()) }.map_err(error)?;
        let data = Self {
            format,
            handle: HANDLE(handle.0),
            medium: TYMED_HGLOBAL.0 as u32,
        };
        let buffer = unsafe { GlobalLock(handle) }.cast::<u8>();
        if buffer.is_null() {
            return Err(error(windows::core::Error::from_thread()));
        }
        // The movable allocation is locked and has room for the entire value.
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer, bytes.len());
            let _ = GlobalUnlock(handle);
        }
        Ok(data)
    }

    fn publish(mut self) -> Result<(), String> {
        unsafe { SetClipboardData(self.format, Some(self.handle)) }.map_err(error)?;
        self.handle = HANDLE::default();
        Ok(())
    }
}

impl Drop for ClipboardData {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // The union members are handles. ReleaseStgMedium selects the release
            // operation (including both halves of METAFILEPICT) by tymed.
            let mut data = STGMEDIUM {
                tymed: self.medium,
                u: STGMEDIUM_0 {
                    hGlobal: windows::Win32::Foundation::HGLOBAL(self.handle.0),
                },
                ..Default::default()
            };
            unsafe { ReleaseStgMedium(&mut data) };
        }
    }
}

struct Open;

impl Open {
    fn try_open(owner: HWND) -> Result<Self, String> {
        unsafe { OpenClipboard(Some(owner)) }.map_err(error)?;
        Ok(Self)
    }

    fn snapshot(&self) -> Result<Vec<ClipboardData>, String> {
        let mut saved = Vec::new();
        let mut format = 0;
        let mut bytes_left = MAX_SNAPSHOT_BYTES;
        loop {
            unsafe { SetLastError(WIN32_ERROR(0)) };
            format = unsafe { EnumClipboardFormats(format) };
            if format == 0 {
                if unsafe { GetLastError() } != WIN32_ERROR(0) {
                    return Err(error(windows::core::Error::from_thread()));
                }
                return Ok(saved);
            }
            if saved.len() >= MAX_FORMATS {
                return Err("too many Windows clipboard formats to preserve".into());
            }
            let id = CLIPBOARD_FORMAT(u16::try_from(format).map_err(|_| unsupported(format))?);
            let (copy_as, medium) = match id {
                CF_BITMAP | CF_DSPBITMAP => (CF_BITMAP, TYMED_GDI),
                CF_PALETTE => (CF_PALETTE, TYMED_GDI),
                CF_METAFILEPICT | CF_DSPMETAFILEPICT => (CF_METAFILEPICT, TYMED_MFPICT),
                CF_ENHMETAFILE | CF_DSPENHMETAFILE => (CF_ENHMETAFILE, TYMED_ENHMF),
                CF_DSPTEXT | CLIPBOARD_FORMAT(1..=17 | 0xc000..=0xffff) => (id, TYMED_HGLOBAL),
                _ => return Err(unsupported(format)),
            };
            let source = unsafe { GetClipboardData(format) }.map_err(error)?;
            let handle = if medium == TYMED_ENHMF {
                let copy = unsafe { CopyEnhMetaFileW(HENHMETAFILE(source.0), PCWSTR::null()) };
                HANDLE(copy.0)
            } else {
                if medium == TYMED_HGLOBAL {
                    let len = unsafe { GlobalSize(windows::Win32::Foundation::HGLOBAL(source.0)) };
                    if len == 0 {
                        return Err(unsupported(format));
                    }
                    if len > bytes_left {
                        return Err("Windows clipboard is too large to preserve".into());
                    }
                    bytes_left -= len;
                }
                unsafe { OleDuplicateData(source, copy_as, GMEM_MOVEABLE) }
            };
            if handle.is_invalid() {
                return Err(unsupported(format));
            }
            saved.push(ClipboardData {
                format,
                handle,
                medium: medium.0 as u32,
            });
        }
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

struct ClipboardWindow(HWND);

impl ClipboardWindow {
    fn new() -> Result<Self, String> {
        let module = unsafe { GetModuleHandleW(None) }.map_err(error)?;
        WINDOW_CLASS
            .get_or_init(|| {
                let class = WNDCLASSW {
                    hInstance: module.into(),
                    lpfnWndProc: Some(window_proc),
                    lpszClassName: CLIPBOARD_WINDOW,
                    ..Default::default()
                };
                if unsafe { RegisterClassW(&class) } == 0 {
                    return Err(error(windows::core::Error::from_thread()));
                }
                Ok(())
            })
            .clone()?;
        unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                CLIPBOARD_WINDOW,
                w!(""),
                WINDOW_STYLE::default(),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(module.into()),
                None,
            )
        }
        .map(Self)
        .map_err(error)
    }

    fn owns_clipboard(&self) -> bool {
        unsafe { GetClipboardOwner() }.is_ok_and(|owner| owner == self.0)
    }

    fn restore(&self, saved: SavedSelection<Vec<ClipboardData>>) -> Result<(), String> {
        // The paste reader may have the clipboard open. Retain the snapshot
        // until we can reopen it or a newer copy replaces our offer.
        while self.owns_clipboard() {
            if let Ok(_open) = Open::try_open(self.0) {
                if self.owns_clipboard() {
                    return saved.restore(true, |formats| {
                        unsafe { EmptyClipboard() }.map_err(error)?;
                        let mut result = Ok(());
                        for data in formats {
                            if let Err(error) = data.publish() {
                                result = Err(error);
                            }
                        }
                        result
                    });
                }
                break;
            }
            pump_messages();
            std::thread::sleep(RETRY_INTERVAL);
        }
        Ok(())
    }
}

impl Drop for ClipboardWindow {
    fn drop(&mut self) {
        RENDER.take();
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_RENDERFORMAT && wparam.0 == usize::from(CF_UNICODETEXT.0) {
        if let Some(data) = RENDER.take() {
            match data.publish() {
                Ok(()) => RENDERED.set(true),
                Err(error) => log::warn!("[clipboard] {error}"),
            }
        }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

fn pump_messages() {
    let mut msg = MSG::default();
    while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
        unsafe { DispatchMessageW(&msg) };
    }
}

fn error(error: windows::core::Error) -> String {
    format!("Windows clipboard: {error}")
}

fn unsupported(format: u32) -> String {
    format!("Windows clipboard format {format:#x} cannot be preserved")
}

/// Paste plain Unicode text once and restore the preceding clipboard contents.
pub fn paste(text: &str, valid: impl Fn() -> bool) -> Result<(), String> {
    if text.is_empty() {
        return Ok(());
    }
    if text.contains('\0') {
        return Err("NUL cannot be pasted into native text fields".into());
    }
    let _transaction = PASTE.lock().unwrap_or_else(|e| e.into_inner());
    let text = text
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "\r\n");
    let bytes: Vec<u8> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let text = ClipboardData::from_bytes(u32::from(CF_UNICODETEXT.0), &bytes)?;
    let format =
        unsafe { RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")) };
    if format == 0 {
        return Err(error(windows::core::Error::from_thread()));
    }
    let exclusion = ClipboardData::from_bytes(format, &[0])?;
    let owner = ClipboardWindow::new()?;
    let deadline = Instant::now() + TRANSFER_TIMEOUT;
    let open = loop {
        if !valid() {
            return Err("paste cancelled: the destination changed".into());
        }
        match Open::try_open(owner.0) {
            Ok(open) => break open,
            Err(error) if Instant::now() >= deadline => return Err(error),
            Err(_) => std::thread::sleep(RETRY_INTERVAL),
        }
    };
    // Read all offered formats under the same open used to replace them.
    let saved = SavedSelection::new(open.snapshot()?);
    if !valid() {
        return Err("paste cancelled: the destination changed".into());
    }
    unsafe { EmptyClipboard() }.map_err(error)?;
    RENDERED.set(false);
    RENDER.set(Some(text));
    let prepared = exclusion.publish().and_then(|()| {
        // Delayed rendering returns NULL on success. Check the advertised format.
        let format = u32::from(CF_UNICODETEXT.0);
        let _ = unsafe { SetClipboardData(format, None) };
        unsafe { IsClipboardFormatAvailable(format) }.map_err(error)
    });
    drop(open);

    let result = prepared.and_then(|()| {
        if !valid() || !owner.owns_clipboard() {
            return Err("paste cancelled: the destination or clipboard changed".into());
        }
        let mut progress = PasteProgress::default();
        progress.arm();
        crate::mapper::windows::paste_shortcut()?;
        let now = Instant::now();
        progress.finish(true, now);
        let deadline = now + TRANSFER_TIMEOUT;
        loop {
            pump_messages();
            progress.transferred(RENDERED.get());
            if let Some(outcome) = progress.outcome(Instant::now(), deadline, DATA_CONTROL_GRACE, 0)
            {
                return outcome.map_err(|failure| match failure {
                    PasteFailure::Timeout => "the focused app did not read the clipboard".into(),
                    PasteFailure::Cancelled => "paste cancelled".into(),
                });
            }
            if !owner.owns_clipboard() {
                return Err("clipboard ownership changed during paste".into());
            }
            std::thread::sleep(RETRY_INTERVAL);
        }
    });
    let restored = owner.restore(saved);
    restored.and(result)
}
