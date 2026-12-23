//! The functions of section D.3 of the IGC specification, in the same order.
//!
//! The DLL only verifies files. The functions for a recorder and for the conversion of files do
//! nothing, and they return the value for "no" or "not available".

use crate::check::check;
use crate::system::{decode_path, dll_path, show_message};
#[cfg(test)]
use crate::test_app::TEST_APPS as ACCEPTED_APPS;
use anyhow::{Context, Result, bail};
use std::ffi::{CStr, c_char, c_void};
use std::panic::catch_unwind;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
#[cfg(not(test))]
use updraft_igc_signature::ACCEPTED_APPS;
use updraft_igc_signature::VERSION;
use windows_sys::Win32::Foundation::{FALSE, HWND, TRUE};
use windows_sys::Win32::UI::WindowsAndMessaging::HICON;
use windows_sys::core::BOOL;

/// The file next to the DLL that replaces the built-in list of revoked keys.
const REVOKED_KEYS_FILE: &str = "IGC-XUP-revoked-keys.json";

/// The window of the program, which can be null.
static WINDOW: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

/// Whether a user can close a message.
///
/// Some programs never call [`InitializeDLL()`]. A message would block them when they run without a
/// user, for example on a server.
static IS_INTERACTIVE: AtomicBool = AtomicBool::new(false);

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

/// Stores the window for messages, and whether the DLL can show messages.
#[unsafe(no_mangle)]
pub extern "C" fn InitializeDLL(window: HWND, quiet_mode: BOOL) {
    SetWindowDLL(window);
    IS_INTERACTIVE.store(quiet_mode == FALSE, Ordering::Relaxed);
}

#[unsafe(no_mangle)]
pub extern "C" fn SetWindowDLL(window: HWND) {
    WINDOW.store(window, Ordering::Relaxed);
}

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

/// Returns [`TRUE`] when the file is a valid signed IGC file of Updraft, and [`FALSE`] in all other
/// cases.
///
/// A message shows the reason for [`FALSE`] when the program called [`InitializeDLL()`] without the
/// quiet mode. The function returns after the user closes this message.
///
/// There is no limit for the size of the file. A file that does not fit into the memory is not valid.
/// When the memory runs out later in the check, the program ends.
///
/// # Safety
///
/// `file_name` must be null or point to a text that ends with a NUL.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ValidateLog(file_name: *const c_char) -> BOOL {
    // A panic would end the program.
    let result = catch_unwind(|| {
        // SAFETY: The caller promises the same.
        unsafe { validate(file_name) }
    });
    let result = result.unwrap_or_else(|_| bail!("internal error"));
    let Err(reason) = result else {
        return TRUE;
    };
    if IS_INTERACTIVE.load(Ordering::Relaxed) {
        let window = WINDOW.load(Ordering::Relaxed);
        show_message(window, &format!("Not valid: {reason:#}"));
    }
    FALSE
}

/// # Safety
///
/// `file_name` must be null or point to a text that ends with a NUL.
unsafe fn validate(file_name: *const c_char) -> Result<()> {
    if file_name.is_null() {
        bail!("no file name");
    }
    // SAFETY: The pointer is not null, and the caller promises the final NUL.
    let file_name = unsafe { CStr::from_ptr(file_name) };
    let file = decode_path(file_name).context("failed to read the file name")?;
    let dll = dll_path().context("failed to find the folder of the DLL")?;
    check(&file, &dll.with_file_name(REVOKED_KEYS_FILE), ACCEPTED_APPS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    /// Calls [`ValidateLog()`] with a file of the test app, which only this test build accepts.
    fn validate_log(file: &str) -> BOOL {
        let file = CString::new(file).unwrap();
        // SAFETY: The text ends with a NUL.
        unsafe { ValidateLog(file.as_ptr()) }
    }

    #[test]
    fn accepts_a_signed_file() {
        // Some programs accept only the value 1.
        assert_eq!(validate_log("../../testdata/signed_igc/online.igc"), 1);
    }

    #[test]
    fn rejects_all_other_files() {
        for file in ["Cargo.toml", "missing.igc", "src", ""] {
            assert_eq!(validate_log(file), 0, "{file}");
        }
        // SAFETY: The function accepts null.
        assert_eq!(unsafe { ValidateLog(ptr::null()) }, 0);
    }
}
