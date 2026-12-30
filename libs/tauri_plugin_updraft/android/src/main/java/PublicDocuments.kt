package aero.updraft.mobile

import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import java.io.UncheckedIOException
import java.nio.file.Files
import java.nio.file.LinkOption
import java.util.stream.Collectors

/** The document ID of the [publicFolder]. */
internal const val ROOT_DOCUMENT = "public"

/** The folders that the app needs in the [publicFolder]. Other apps cannot rename or delete them. */
private val APP_FOLDERS = listOf("flights", "debug")

/** Whether the document [id] is below the folder [ancestor]. This compares only the IDs. */
internal fun isDescendant(ancestor: String, id: String): Boolean {
    val folders = names(ancestor) ?: return false
    val names = names(id) ?: return false
    return names.size > folders.size && names.subList(0, folders.size) == folders
}

/** Returns the IDs of all folders around a document, such as `public` and `public/flights`. */
internal fun ancestors(id: String): List<String> =
    id.indices.filter { id[it] == '/' }.map { id.substring(0, it) }

/** Returns the ID of a file or folder in [root]. */
internal fun documentId(root: File, file: File): String = when (file) {
    root -> ROOT_DOCUMENT
    else -> "$ROOT_DOCUMENT/${file.relativeTo(root).path}"
}

/**
 * Whether an app can open a document with this mode.
 *
 * Android asks for the write access only when the mode contains `w`. Without this check, an app with read
 * access could empty a file with the mode `rt`.
 */
internal fun isOpenMode(mode: String): Boolean = mode in setOf("r", "w", "wt", "wa", "rw", "rwt")

/** Returns the path components of an ID, or null if the ID is not valid. */
private fun names(id: String): List<String>? {
    val names = id.split('/')
    return names.drop(1).takeIf { names.first() == ROOT_DOCUMENT && it.all(::isName) }
}

/** Whether a text is one path component. */
private fun isName(name: String): Boolean =
    name.isNotEmpty() && name != "." && name != ".." && name.none { it == '/' || it == '\u0000' }

/**
 * The files and folders in [root] that the system file picker shows.
 *
 * The ID of a document is [ROOT_DOCUMENT] and its path below [root], for example
 * `public/flights/2026-12-22-XUP-K7M2QX-01.igc`.
 *
 * The functions with an ID throw a [FileNotFoundException] when the ID is not valid, when the document does
 * not exist, and when the shared storage refuses the operation. Android passes only some exceptions to other
 * apps, and this is one of them.
 *
 * [onRemoved] gets each file and folder that no longer exists at its path, except the renamed document itself.
 * Other apps must lose their access to it, because a later file can have the same path.
 */
internal class PublicDocuments(private val root: File, private val onRemoved: (File) -> Unit) {
    /** Creates the [APP_FOLDERS], so that no other file can get their names. */
    fun createAppFolders() = APP_FOLDERS.forEach { File(root, it).mkdirs() }

    /** Returns the regular file or the folder with this ID. */
    fun file(id: String): File {
        val names = names(id) ?: throw FileNotFoundException("The document ID is not valid")
        return names.fold(root) { folder, name ->
            val file = File(folder, name)
            // The shared storage ignores upper and lower case, so the path alone also finds other names.
            val exists = folder.list().orEmpty().contains(name) && (isFile(file) || isFolder(file))
            if (!exists) throw FileNotFoundException("The document does not exist")
            file
        }
    }

    /** Returns the regular file with this ID. Throws a [FileNotFoundException] for a folder. */
    fun regularFile(id: String): File {
        val file = file(id)
        if (!isFile(file)) throw FileNotFoundException("The document is a folder")
        return file
    }

    /** Returns the regular files and the folders in a folder. */
    fun children(id: String): List<File> =
        folder(id).listFiles().orEmpty().filter { isFile(it) || isFolder(it) }

    /** Returns the ID of a file or folder in [root]. */
    fun id(file: File): String = documentId(root, file)

    /** Whether other apps can rename and delete a file or folder. */
    fun isRemovable(file: File): Boolean {
        val isAppFolder = file.parentFile == root && APP_FOLDERS.any { it.equals(file.name, true) }
        return file != root && !isAppFolder
    }

    /**
     * Creates an empty file or a folder, and returns its ID.
     *
     * Throws a [FileNotFoundException] when [name] is not one path component, or when it already exists.
     */
    fun create(parent: String, name: String, isFolder: Boolean): String {
        val file = newFile(folder(parent), name)
        val isCreated = change {
            synchronized(PublicFolderLock) { if (isFolder) file.mkdir() else file.createNewFile() }
        }
        if (!isCreated) throw FileNotFoundException("The document already exists")
        return id(file)
    }

    /**
     * Renames a file or folder, and returns its new ID.
     *
     * Throws a [FileNotFoundException] when [name] is not one path component, when it already exists, or when
     * the app needs the folder.
     */
    fun rename(id: String, name: String): String {
        val file = removable(id)
        val target = newFile(checkNotNull(file.parentFile), name)
        val removed = change { withDescendants(file) }.drop(1)
        val isRenamed = synchronized(PublicFolderLock) {
            // `Files.exists()` is also false when the shared storage gives no answer.
            if (!Files.notExists(target.toPath(), LinkOption.NOFOLLOW_LINKS)) {
                throw FileNotFoundException("The document already exists")
            }
            file.renameTo(target)
        }
        if (!isRenamed) throw FileNotFoundException("The document cannot be renamed")
        removed.forEach(onRemoved)
        return id(target)
    }

    /**
     * Deletes a file, or a folder with its content.
     *
     * Throws a [FileNotFoundException] when the app needs the folder. An error can leave a part of the content.
     */
    fun delete(id: String) {
        val file = removable(id)
        change {
            withDescendants(file).asReversed().forEach {
                Files.delete(it.toPath())
                onRemoved(it)
            }
        }
    }

    private fun folder(id: String): File {
        val folder = file(id)
        if (!isFolder(folder)) throw FileNotFoundException("The document is not a folder")
        return folder
    }

    private fun removable(id: String): File {
        val file = file(id)
        if (!isRemovable(file)) throw FileNotFoundException("The app needs this folder")
        return file
    }

    private fun newFile(folder: File, name: String): File {
        if (!isName(name)) throw FileNotFoundException("The name is not valid")
        return File(folder, name)
    }

    private fun isFile(file: File) = Files.isRegularFile(file.toPath(), LinkOption.NOFOLLOW_LINKS)

    private fun isFolder(file: File) = Files.isDirectory(file.toPath(), LinkOption.NOFOLLOW_LINKS)

    /** Returns [file] and everything in it, with each folder before its content. Follows no links. */
    private fun withDescendants(file: File): List<File> =
        Files.walk(file.toPath()).use { paths -> paths.map { it.toFile() }.collect(Collectors.toList()) }

    private fun <T> change(block: () -> T): T = try {
        block()
    } catch (error: IOException) {
        throw FileNotFoundException("The shared storage refused the change: $error")
    } catch (error: UncheckedIOException) {
        throw FileNotFoundException("The shared storage refused the change: $error")
    }
}
