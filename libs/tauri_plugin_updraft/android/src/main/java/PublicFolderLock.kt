package aero.updraft.mobile

/**
 * Protects the creation and the rename of public files.
 *
 * Before Android 16, the shared storage has no rename that refuses to replace a file. The app therefore
 * checks the new name first, and nothing else in the app must create a file with this name in the meantime.
 *
 * The file picker can use the [PublicFilesProvider] without the Rust code. The lock thus belongs to Kotlin.
 */
internal object PublicFolderLock {
    /** Gives this object to the Rust code, which then uses it as the same lock. */
    external fun shareWithRust()
}
