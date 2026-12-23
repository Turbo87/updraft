//! Loads the DLL as IGC Shell does, and calls its functions.
//!
//! The environment variable `UPDRAFT_IGC_DLL` has the path of the DLL. Cargo does not build the DLL for
//! these tests.

#![cfg(all(windows, target_arch = "x86"))]
#![expect(unsafe_code, reason = "the functions of a DLL are `unsafe`")]

use claims::{assert_le, assert_none, assert_ok, assert_some};
use libloading::Library;
use std::ffi::{CString, c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use std::{fs, ptr, thread};
use updraft_igc_signature::VERSION;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Globalization::GetACP;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetDlgItemTextW, PostMessageW, WM_CLOSE,
};
use windows_sys::w;

const SIGNED_FILE: &str = "../../testdata/signed_igc/online.igc";
/// The reason why the DLL rejects the signed file. The rules for the lines, the signature, and the
/// certificates come before this one.
const OTHER_APP: &str =
    r#"Not valid: the app "aero.updraft.spike.offlinekeys" is not an official Updraft app"#;

/// The ID of the text in a message box.
const MESSAGE_TEXT_ID: i32 = 0xffff;

/// A copy of the DLL in a folder of its own.
struct Dll {
    library: Library,
    folder: PathBuf,
    /// The tests find a message by its title, so only one test can run at a time.
    _lock: MutexGuard<'static, ()>,
}

impl Dll {
    fn load(folder: &str) -> Self {
        static LOCK: Mutex<()> = Mutex::new(());
        let lock = LOCK.lock().unwrap_or_else(PoisonError::into_inner);

        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(folder);
        _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("IGC-XUP.DLL");
        fs::copy(dll_path(), &path).unwrap();
        // SAFETY: The DLL has no code that runs when it loads, except for the C runtime.
        let library = unsafe { Library::new(&path) }.unwrap();
        Self {
            library,
            folder,
            _lock: lock,
        }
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

    /// Returns the result of `ValidateLog()`, and the text of its message.
    fn validate(&self, file: &[u8]) -> (i32, Option<String>) {
        // SAFETY: This is the type in section D.3.16.
        let validate: unsafe extern "C" fn(*const c_char) -> i32 =
            unsafe { self.function("ValidateLog") };
        let file = CString::new(file).unwrap();
        thread::scope(|scope| {
            // SAFETY: The text ends with a NUL.
            let call = scope.spawn(|| unsafe { validate(file.as_ptr()) });
            let mut message = None;
            while !call.is_finished() {
                message = close_message().or(message);
                thread::sleep(Duration::from_millis(10));
            }
            (call.join().unwrap(), message)
        })
    }
}

fn dll_path() -> PathBuf {
    let path = std::env::var_os("UPDRAFT_IGC_DLL");
    path.expect("`UPDRAFT_IGC_DLL` has the path of the DLL")
        .into()
}

/// Closes the message of the DLL when it is open, and returns its text.
fn close_message() -> Option<String> {
    let mut text = [0; 1024];
    // SAFETY: The class of all message boxes and the title are texts with a final NUL. The buffer has
    // the given size. A window that is null or closed is only an error.
    let length = unsafe {
        let window = FindWindowW(w!("#32770"), w!("Updraft"));
        let size = text.len() as i32;
        let length = GetDlgItemTextW(window, MESSAGE_TEXT_ID, text.as_mut_ptr(), size);
        if length > 0 {
            PostMessageW(window, WM_CLOSE, 0, 0);
        }
        length as usize
    };
    (length > 0).then(|| String::from_utf16(&text[..length]).unwrap())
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

#[test]
#[ignore = "needs the path of the DLL"]
fn shows_the_reason_only_without_the_quiet_mode() {
    let dll = Dll::load("messages");
    let file = SIGNED_FILE.as_bytes();
    // Some programs never call `InitializeDLL()`.
    assert_eq!(dll.validate(file), (0, None));

    dll.initialize(0);
    assert_eq!(dll.validate(file), (0, Some(OTHER_APP.to_owned())));

    // Each value except for 0 means the quiet mode.
    for quiet_mode in [1, -1] {
        dll.initialize(quiet_mode);
        assert_eq!(dll.validate(file), (0, None));
    }
}

#[test]
#[ignore = "needs the path of the DLL"]
fn reads_a_file_name_in_the_ansi_code_page() {
    let dll = Dll::load("file_name");
    let file = dll.folder.join("Flug-ä.igc");
    fs::copy(SIGNED_FILE, &file).unwrap();

    // SAFETY: The function has no conditions.
    assert_eq!(unsafe { GetACP() }, 1252, "the test needs this code page");
    let (before, after) = file.to_str().unwrap().split_once('ä').unwrap();
    let name = [before.as_bytes(), b"\xe4", after.as_bytes()].concat();
    dll.initialize(0);
    assert_eq!(dll.validate(&name), (0, Some(OTHER_APP.to_owned())));
}

#[test]
#[ignore = "needs the path of the DLL"]
fn uses_the_list_of_revoked_keys_in_its_own_folder() {
    let dll = Dll::load("revoked_keys");
    let list = dll.folder.join("IGC-XUP-revoked-keys.json");
    dll.initialize(0);
    let validate = || assert_some!(dll.validate(SIGNED_FILE.as_bytes()).1);

    fs::copy("../updraft_igc_signature/tests/revoked-keys.json", &list).unwrap();
    let revoked = "Not valid: certificate 4: Google has revoked the certificate";
    assert_eq!(validate(), revoked);

    fs::write(&list, "x").unwrap();
    let message = validate();
    assert!(
        message.starts_with("Not valid: failed to read "),
        "{message}"
    );
    assert!(message.contains("IGC-XUP-revoked-keys.json"), "{message}");

    fs::remove_file(&list).unwrap();
    assert_eq!(validate(), OTHER_APP);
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
