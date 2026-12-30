package aero.updraft.mobile

import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.DocumentsContract.Root
import android.provider.DocumentsProvider
import android.webkit.MimeTypeMap
import java.io.File
import java.io.FileNotFoundException

private val ROOT_COLUMNS = arrayOf(
    Root.COLUMN_ROOT_ID,
    Root.COLUMN_DOCUMENT_ID,
    Root.COLUMN_TITLE,
    Root.COLUMN_ICON,
    Root.COLUMN_FLAGS
)

private val DOCUMENT_COLUMNS = arrayOf(
    Document.COLUMN_DOCUMENT_ID,
    Document.COLUMN_DISPLAY_NAME,
    Document.COLUMN_MIME_TYPE,
    Document.COLUMN_SIZE,
    Document.COLUMN_LAST_MODIFIED,
    Document.COLUMN_FLAGS
)

/**
 * Shows the [publicFolder] in the system file picker, also while the rest of the app does not run.
 *
 * Android calls the provider only for the file picker and for documents that the user picked in it. A picked
 * folder includes its present and later content. [PublicDocuments] checks all IDs and names.
 *
 * The provider does not support the copy and move operations. Old Android versions do not check that their
 * target is in the picked folder.
 */
class PublicFilesProvider : DocumentsProvider() {
    override fun onCreate(): Boolean = true

    override fun queryRoots(projection: Array<String>?): Cursor {
        val roots = MatrixCursor(projection ?: ROOT_COLUMNS)
        val context = checkNotNull(context)
        if (publicFolder(context) == null) return roots
        val application = context.applicationInfo
        roots.newRow()
            .add(Root.COLUMN_ROOT_ID, ROOT_DOCUMENT)
            .add(Root.COLUMN_DOCUMENT_ID, ROOT_DOCUMENT)
            .add(Root.COLUMN_TITLE, application.loadLabel(context.packageManager))
            .add(Root.COLUMN_ICON, application.icon)
            .add(
                Root.COLUMN_FLAGS,
                Root.FLAG_LOCAL_ONLY or Root.FLAG_SUPPORTS_CREATE or Root.FLAG_SUPPORTS_IS_CHILD
            )
        return roots
    }

    override fun queryDocument(documentId: String, projection: Array<String>?): Cursor {
        val documents = documents()
        val cursor = MatrixCursor(projection ?: DOCUMENT_COLUMNS)
        cursor.addDocument(documents, documents.file(documentId))
        return cursor
    }

    override fun queryChildDocuments(
        parentDocumentId: String,
        projection: Array<String>?,
        sortOrder: String?
    ): Cursor {
        val documents = documents()
        val cursor = MatrixCursor(projection ?: DOCUMENT_COLUMNS)
        documents.children(parentDocumentId).forEach { cursor.addDocument(documents, it) }
        cursor.setNotificationUri(checkNotNull(context).contentResolver, childrenUri(parentDocumentId))
        return cursor
    }

    override fun isChildDocument(parentDocumentId: String, documentId: String): Boolean =
        isDescendant(parentDocumentId, documentId)

    override fun openDocument(
        documentId: String,
        mode: String,
        signal: CancellationSignal?
    ): ParcelFileDescriptor {
        if (!isOpenMode(mode)) throw FileNotFoundException("The mode is not valid")
        val file = documents().regularFile(documentId)
        // Only `createDocument()` creates files.
        val flags = ParcelFileDescriptor.parseMode(mode) and ParcelFileDescriptor.MODE_CREATE.inv()
        return ParcelFileDescriptor.open(file, flags)
    }

    override fun createDocument(
        parentDocumentId: String,
        mimeType: String,
        displayName: String
    ): String {
        val isFolder = mimeType == Document.MIME_TYPE_DIR
        val id = documents().create(parentDocumentId, displayName, isFolder)
        notifyChange(parentDocumentId)
        return id
    }

    override fun renameDocument(documentId: String, displayName: String): String {
        val documents = documents()
        val file = documents.file(documentId)
        val id = documents.rename(documentId, displayName)
        revokeForwardedAccess(checkNotNull(context), documentId, file)
        notifyChange(documentId.substringBeforeLast('/'))
        return id
    }

    override fun deleteDocument(documentId: String) {
        documents().delete(documentId)
        notifyChange(documentId.substringBeforeLast('/'))
    }

    private fun documents(): PublicDocuments {
        val context = checkNotNull(context)
        val root = publicFolder(context)
            ?: throw FileNotFoundException("The shared storage is not mounted")
        return publicDocuments(context, root).apply { createAppFolders() }
    }

    private fun MatrixCursor.addDocument(documents: PublicDocuments, file: File) {
        val isFolder = file.isDirectory
        var flags = if (isFolder) Document.FLAG_DIR_SUPPORTS_CREATE else Document.FLAG_SUPPORTS_WRITE
        if (documents.isRemovable(file)) {
            flags = flags or Document.FLAG_SUPPORTS_DELETE or Document.FLAG_SUPPORTS_RENAME
        }
        newRow()
            .add(Document.COLUMN_DOCUMENT_ID, documents.id(file))
            .add(Document.COLUMN_DISPLAY_NAME, file.name)
            .add(Document.COLUMN_MIME_TYPE, if (isFolder) Document.MIME_TYPE_DIR else mimeType(file))
            .add(Document.COLUMN_SIZE, if (isFolder) null else file.length())
            .add(Document.COLUMN_LAST_MODIFIED, file.lastModified())
            .add(Document.COLUMN_FLAGS, flags)
    }

    private fun mimeType(file: File): String =
        MimeTypeMap.getSingleton().getMimeTypeFromExtension(file.extension.lowercase())
            ?: "application/octet-stream"

    /** Tells the file picker to list a folder again. */
    private fun notifyChange(folderId: String) {
        checkNotNull(context).contentResolver.notifyChange(childrenUri(folderId), null)
    }

    private fun childrenUri(folderId: String): Uri =
        DocumentsContract.buildChildDocumentsUri(authority(checkNotNull(context)), folderId)
}
