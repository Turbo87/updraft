use std::ffi::{CStr, OsString};
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Globalization::{CP_ACP, MB_ERR_INVALID_CHARS, MultiByteToWideChar};
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MessageBoxW};

/// Decodes a path in the ANSI code page, which is a setting of Windows or of the program.
///
/// # Errors
///
/// Returns an error when the path is empty, or when it has bytes that the code page does not define.
pub fn decode_path(path: &CStr) -> io::Result<PathBuf> {
    let bytes = path.to_bytes();
    // A character never has more UTF-16 units than bytes.
    let mut wide = vec![0; bytes.len()];
    let length = i32::try_from(bytes.len()).map_err(io::Error::other)?;
    // SAFETY: Both buffers have `length` elements, and they do not overlap.
    let length = unsafe {
        MultiByteToWideChar(
            CP_ACP,
            MB_ERR_INVALID_CHARS,
            bytes.as_ptr(),
            length,
            wide.as_mut_ptr(),
            length,
        )
    };
    if length == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(OsString::from_wide(&wide[..length as usize]).into())
}

/// Shows a message, and waits until the user closes it.
///
/// `window` is the window that the message belongs to, or null. The message is in the middle of the
/// screen, although the IGC specification expects it in the middle of the window.
pub fn show_message(window: HWND, text: &str) {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<_>>();
    let (text, title) = (wide(text), wide("Updraft"));
    // SAFETY: Both texts end with a NUL, and they exist until the function returns. Windows checks the
    // window.
    unsafe { MessageBoxW(window, text.as_ptr(), title.as_ptr(), MB_ICONWARNING) };
}
