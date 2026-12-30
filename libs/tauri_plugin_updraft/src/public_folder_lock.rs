//! The lock that the Rust code shares with the entry of the app in the file picker.

use jni::objects::{GlobalRef, JObject};
use jni::{JNIEnv, JavaVM};
use std::sync::OnceLock;

/// The Kotlin object `PublicFolderLock`, whose Java monitor is the lock.
static LOCK: OnceLock<(JavaVM, GlobalRef)> = OnceLock::new();

/// Runs `change` while nothing else in the app creates or renames a file in the
/// [public folder](crate::UpdraftMobileExt).
///
/// This also works while the app has no window.
///
/// # Errors
///
/// Fails before `change` runs if the plugin is not loaded or if Java refuses the lock.
pub fn with_public_folder_lock<T>(change: impl FnOnce() -> T) -> crate::Result<T> {
    let (vm, lock) = LOCK.get().ok_or(crate::Error::NoPublicFolderLock)?;
    let env = vm.attach_current_thread()?;
    let _guard = env.lock_obj(lock)?;
    Ok(change())
}

/// Stores the lock. The Kotlin function `PublicFolderLock.shareWithRust()` calls this.
#[expect(unsafe_code, reason = "Java finds a native function by its name")]
#[unsafe(no_mangle)]
extern "system" fn Java_aero_updraft_mobile_PublicFolderLock_shareWithRust(
    env: JNIEnv<'_>,
    lock: JObject<'_>,
) {
    let shared = env
        .get_java_vm()
        .and_then(|vm| Ok((vm, env.new_global_ref(lock)?)));
    // Without the lock, no file moves to the public folder.
    if let Ok(shared) = shared {
        let _ = LOCK.set(shared);
    }
}
