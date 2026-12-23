//! The functions of section D.3 of the IGC specification, in the same order.
//!
//! The functions for a recorder and for the conversion of files do nothing, and they return the value
//! for "no" or "not available".

use std::ffi::c_char;
use std::ptr;
use updraft_igc_signature::VERSION;
use windows_sys::Win32::Foundation::{FALSE, HWND};
use windows_sys::Win32::UI::WindowsAndMessaging::HICON;
use windows_sys::core::BOOL;

/// Writes the names and the version of the DLL to `value`, and returns the number of bytes without
/// the final NUL.
///
/// The text has six fields with a `|` between them. The last two are the file types that the DLL can
/// convert and verify. The DLL converts no files, but IGC Shell skips an empty field and would then
/// not find the last one.
///
/// # Safety
///
/// `value` must be null or valid for writes of `size` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn IdentifyDLL(value: *mut c_char, size: u32) -> u32 {
    let text = format!("XUP|Updraft|Updraft|{VERSION}|IGC|IGC");
    if value.is_null() || size == 0 {
        return 0;
    }
    let length = text.len().min(size as usize - 1);
    // SAFETY: `value` is valid for `length` bytes and the final NUL, because `length` is less than
    // `size`.
    unsafe {
        ptr::copy_nonoverlapping(text.as_ptr().cast(), value, length);
        value.add(length).write(0);
    }
    length as u32
}

/// Returns null, because the DLL has no icon.
#[unsafe(no_mangle)]
pub extern "C" fn LoadIconDLL() -> HICON {
    ptr::null_mut()
}

/// Does nothing, because the DLL has no messages.
#[unsafe(no_mangle)]
pub extern "C" fn InitializeDLL(_window: HWND, _quiet_mode: BOOL) {}

/// Does nothing, because the DLL has no messages.
#[unsafe(no_mangle)]
pub extern "C" fn SetWindowDLL(_window: HWND) {}

#[unsafe(no_mangle)]
pub extern "C" fn KeepAwakeIntervalDLL() -> u32 {
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn UseSerialOptionsDLL() -> BOOL {
    FALSE
}

#[unsafe(no_mangle)]
pub extern "C" fn SerialOptionsDLL(_options: *mut c_char, _size: u32) -> u32 {
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn SerialConnectFR(_device: *const c_char, _options: *const c_char) -> BOOL {
    FALSE
}

#[unsafe(no_mangle)]
pub extern "C" fn KeepAwakeFR() -> BOOL {
    FALSE
}

#[unsafe(no_mangle)]
pub extern "C" fn IdentifyFR(_value: *mut c_char, _size: u32) -> u32 {
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn IdentifyLogFR(_index: u32, _value: *mut c_char, _size: u32) -> u32 {
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn DownloadLogFR(_index: u32, _file_name: *const c_char) -> BOOL {
    FALSE
}

#[unsafe(no_mangle)]
pub extern "C" fn DisconnectFR() {}

#[unsafe(no_mangle)]
pub extern "C" fn UseConvertLog() -> BOOL {
    FALSE
}

#[unsafe(no_mangle)]
pub extern "C" fn ConvertLog(_file_name: *const c_char, _igc_file_name: *const c_char) -> BOOL {
    FALSE
}

/// Returns [`FALSE`], because the DLL does not verify files yet.
#[unsafe(no_mangle)]
pub extern "C" fn ValidateLog(_file_name: *const c_char) -> BOOL {
    FALSE
}
