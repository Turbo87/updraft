package aero.updraft.mobile

import android.content.Context
import android.content.Intent
import java.io.File

/**
 * Returns the folder of the app on the primary shared storage, or null if this storage is not mounted.
 *
 * Android creates the folder, and deletes it when the pilot uninstalls the app.
 */
@Suppress("DEPRECATION") // The replacement `MediaStore` has no folder that belongs to one app.
internal fun publicFolder(context: Context): File? = context.externalMediaDirs.firstOrNull()

/** Ends the access that other apps got to a file in the [publicFolder] through a share. */
internal fun revokeFileAccess(context: Context, file: File) {
    val modes = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
    context.revokeUriPermission(shareUri(context, file), modes)
}
