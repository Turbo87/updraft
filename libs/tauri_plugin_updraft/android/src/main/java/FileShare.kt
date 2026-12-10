package aero.updraft.mobile

import android.content.ClipData
import android.content.Context
import android.content.Intent
import androidx.core.content.FileProvider
import java.io.File

/**
 * Opens the share sheet for a copy of [source].
 *
 * FileProvider can't serve files from the app data directory, where Rust
 * stores its files. The copy is in the cache directory, which the app's
 * FileProvider configuration serves. A new share replaces the earlier copies,
 * so the copies use the space of at most one file.
 */
internal fun shareFile(context: Context, source: File, mimeType: String) {
    val directory = File(context.cacheDir, "shared")
    directory.deleteRecursively()
    directory.mkdirs()
    val copy = source.copyTo(File(directory, source.name))
    val uri = FileProvider.getUriForFile(context, "${context.packageName}.fileprovider", copy)
    val send = Intent(Intent.ACTION_SEND).apply {
        type = mimeType
        putExtra(Intent.EXTRA_STREAM, uri)
        clipData = ClipData.newRawUri(source.name, uri)
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    val chooser = Intent.createChooser(send, null).apply {
        addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    context.startActivity(chooser)
}
