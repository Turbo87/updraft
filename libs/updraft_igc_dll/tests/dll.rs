//! Loads the DLL as IGC Shell does, and calls its functions.
//!
//! The environment variable `UPDRAFT_IGC_DLL` has the path of the DLL. Cargo does not build the DLL for
//! these tests.

#![cfg(all(windows, target_arch = "x86"))]
#![expect(unsafe_code, reason = "the functions of a DLL are `unsafe`")]

use claims::{assert_le, assert_none, assert_ok};
use libloading::Library;
use std::ffi::{c_char, c_void};
use std::path::{Path, PathBuf};
use std::{fs, ptr};
use updraft_igc_signature::VERSION;
use windows_sys::Win32::Foundation::HWND;

/// A copy of the DLL in a folder of its own.
struct Dll {
    library: Library,
}

impl Dll {
    fn load(folder: &str) -> Self {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(folder);
        _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("IGC-XUP.DLL");
        fs::copy(dll_path(), &path).unwrap();
        // SAFETY: The DLL has no code that runs when it loads, except for the C runtime.
        let library = unsafe { Library::new(&path) }.unwrap();
        Self { library }
    }

    /// Returns a function of the DLL.
    ///
    /// # Safety
    ///
    /// `T` must be the type of this function in section D.3 of the IGC specification.
    unsafe fn function<T: Copy>(&self, name: &str) -> T {
        // SAFETY: The caller promises the correct type.
        *unsafe { self.library.get(name.as_bytes()) }.unwrap()
    }

    /// Returns the result and the text of `IdentifyDLL()` for a buffer of this size.
    fn identify(&self, size: usize) -> (u32, String) {
        // SAFETY: This is the type in section D.3.1.
        let identify: unsafe extern "C" fn(*mut c_char, u32) -> u32 =
            unsafe { self.function("IdentifyDLL") };
        let mut buffer = vec![b'x'; size];
        // SAFETY: The buffer has this size.
        let length = unsafe { identify(buffer.as_mut_ptr().cast(), size as u32) };
        let text = buffer.split(|byte| *byte == 0).next().unwrap();
        (length, String::from_utf8(text.to_vec()).unwrap())
    }

    fn initialize(&self, quiet_mode: i32) {
        // SAFETY: This is the type in section D.3.3.
        let initialize: extern "C" fn(HWND, i32) = unsafe { self.function("InitializeDLL") };
        initialize(ptr::null_mut(), quiet_mode);
    }
}

fn dll_path() -> PathBuf {
    let path = std::env::var_os("UPDRAFT_IGC_DLL");
    path.expect("`UPDRAFT_IGC_DLL` has the path of the DLL")
        .into()
}

#[test]
#[ignore = "needs the path of the DLL"]
fn identifies_itself() {
    let dll = Dll::load("identify");
    let text = format!("XUP|Updraft|Updraft|{VERSION}|IGC|IGC");
    // The specification permits 127 characters.
    assert_le!(text.len(), 127);
    assert_eq!(dll.identify(256), (text.len() as u32, text));
    assert_eq!(dll.identify(8), (7, "XUP|Upd".to_owned()));
    assert_eq!(dll.identify(1), (0, String::new()));

    // SAFETY: This is the type in section D.3.1.
    let identify: unsafe extern "C" fn(*mut c_char, u32) -> u32 =
        unsafe { dll.function("IdentifyDLL") };
    let mut byte = b'x' as c_char;
    // SAFETY: The function writes nothing for a buffer that is null or has no bytes.
    unsafe {
        assert_eq!(identify(&raw mut byte, 0), 0);
        assert_eq!(identify(ptr::null_mut(), 256), 0);
    }
    assert_eq!(byte, b'x' as c_char);
}

#[test]
#[ignore = "needs the path of the DLL"]
fn has_no_recorder_and_no_conversion() {
    let dll = Dll::load("recorder");
    let mut buffer = [b'x' as c_char; 4];
    let (value, size) = (buffer.as_mut_ptr(), 4);
    let text = c"COM1".as_ptr();
    // SAFETY: These are the types in section D.3. All pointers are valid.
    unsafe {
        // IGC Shell calls this function before `InitializeDLL()`.
        dll.function::<extern "C" fn()>("DisconnectFR")();
        let load_icon: extern "C" fn() -> *mut c_void = dll.function("LoadIconDLL");
        assert!(load_icon().is_null());
        dll.initialize(0);
        dll.function::<extern "C" fn(HWND)>("SetWindowDLL")(ptr::null_mut());

        for name in [
            "KeepAwakeIntervalDLL",
            "UseSerialOptionsDLL",
            "KeepAwakeFR",
            "UseConvertLog",
        ] {
            assert_eq!(dll.function::<extern "C" fn() -> i32>(name)(), 0, "{name}");
        }
        for name in ["SerialOptionsDLL", "IdentifyFR"] {
            let function: extern "C" fn(*mut c_char, u32) -> u32 = dll.function(name);
            assert_eq!(function(value, size), 0, "{name}");
        }
        for name in ["SerialConnectFR", "ConvertLog"] {
            let function: extern "C" fn(*const c_char, *const c_char) -> i32 = dll.function(name);
            assert_eq!(function(text, text), 0, "{name}");
        }
        let identify_log: extern "C" fn(u32, *mut c_char, u32) -> u32 =
            dll.function("IdentifyLogFR");
        assert_eq!(identify_log(0, value, size), 0);
        let download_log: extern "C" fn(u32, *const c_char) -> i32 = dll.function("DownloadLogFR");
        assert_eq!(download_log(0, text), 0);
    }
    assert_eq!(buffer, [b'x' as c_char; 4]);
}

/// A program can run on a PC without the redistributable files of Visual C++.
#[test]
#[ignore = "needs the path of the DLL"]
fn needs_no_separate_c_runtime() {
    let mut dll = assert_ok!(fs::read(dll_path()));
    dll.make_ascii_lowercase();
    for name in ["msvcr", "msvcp", "vcruntime", "ucrtbase", "api-ms-win-crt"] {
        let mut windows = dll.windows(name.len());
        assert_none!(windows.position(|bytes| bytes == name.as_bytes()), "{name}");
    }
}
