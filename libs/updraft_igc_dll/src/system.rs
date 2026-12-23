use std::ffi::{CStr, OsString};
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Globalization::{CP_ACP, MB_ERR_INVALID_CHARS, MultiByteToWideChar};
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    GetModuleFileNameW, GetModuleHandleExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MessageBoxW};

/// The number of UTF-16 units of the longest path in Windows, with the final NUL.
const MAX_PATH_LENGTH: u32 = 32_768;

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

/// Returns the path of the DLL, and not the path of the program that loaded it.
///
/// # Errors
///
/// Returns an error when Windows does not supply the complete path.
pub fn dll_path() -> io::Result<PathBuf> {
    let flags =
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    let address = dll_path as *const () as *const u16;
    let mut module = ptr::null_mut();
    // SAFETY: With these flags, Windows only compares the address with the loaded modules. `module` is
    // valid for a write.
    let is_found = unsafe { GetModuleHandleExW(flags, address, &mut module) };
    // Windows returns the path of the program for a module that is null.
    if is_found == 0 || module.is_null() {
        return Err(io::Error::last_os_error());
    }
    let mut path = vec![0; MAX_PATH_LENGTH as usize];
    // SAFETY: `path` has `MAX_PATH_LENGTH` elements.
    let length = unsafe { GetModuleFileNameW(module, path.as_mut_ptr(), MAX_PATH_LENGTH) };
    // A path that does not fit is cut to the length of the buffer.
    if length == 0 || length >= MAX_PATH_LENGTH {
        return Err(io::Error::last_os_error());
    }
    Ok(OsString::from_wide(&path[..length as usize]).into())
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
