package aero.updraft.mobile

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import java.io.File

/**
 * Returns the folder of the app on the primary shared storage, or null if this storage is not mounted.
 *
 * Android creates the folder, and deletes it when the pilot uninstalls the app.
 */
@Suppress("DEPRECATION") // The replacement `MediaStore` has no folder that belongs to one app.
internal fun publicFolder(context: Context): File? = context.externalMediaDirs.firstOrNull()

/** Returns the documents in [root], which must be the [publicFolder]. */
internal fun publicDocuments(context: Context, root: File) =
    PublicDocuments(root) { revokeFileAccess(context, documentId(root, it), it) }

/**
 * Ends the access that other apps got to a file or folder in the [publicFolder] through a share or the file
 * picker. [id] is its document ID.
 *
 * The access to a folder around it stays.
 */
internal fun revokeFileAccess(context: Context, id: String, file: File) {
    revokeForwardedAccess(context, id, file)
    val authority = authority(context)
    context.revokeAccess(DocumentsContract.buildDocumentUri(authority, id))
    context.revokeAccess(DocumentsContract.buildTreeDocumentUri(authority, id))
}

/**
 * Ends the access that other apps got through a share, or from an app with access to a folder around the file.
 *
 * Android itself ends the other access to a renamed document, after it gave the caller access to the new ID.
 */
internal fun revokeForwardedAccess(context: Context, id: String, file: File) {
    context.revokeAccess(shareUri(context, file))
    for (folder in ancestors(id)) {
        val tree = DocumentsContract.buildTreeDocumentUri(authority(context), folder)
        context.revokeAccess(DocumentsContract.buildDocumentUriUsingTree(tree, id))
    }
}

private fun Context.revokeAccess(uri: Uri) = revokeUriPermission(
    uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
)

/** Returns the authority of the [PublicFilesProvider], as in the manifest. */
internal fun authority(context: Context) = "${context.packageName}.documents"
