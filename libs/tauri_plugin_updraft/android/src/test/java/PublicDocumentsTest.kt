package aero.updraft.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import java.io.FileNotFoundException
import java.nio.file.Files

private const val FLIGHT = "public/flights/flight.igc"

class PublicDocumentsTest {
    @get:Rule
    val temporary = TemporaryFolder()

    private val removed = mutableListOf<String>()
    private lateinit var root: File
    private lateinit var documents: PublicDocuments

    @Before
    fun createDocuments() {
        root = temporary.newFolder("app")
        temporary.newFile("secret")
        documents = PublicDocuments(root) { removed += it.relativeTo(root).path }
        documents.createAppFolders()
        File(root, "flights/flight.igc").writeText("flight")
    }

    /** Returns everything in the root, with `/` after each folder. */
    private fun content(): List<String> = root.walkTopDown().drop(1)
        .map { it.relativeTo(root).path + if (it.isDirectory) "/" else "" }
        .sorted().toList()

    private fun assertRefused(operation: () -> Unit) {
        val before = content()
        assertThrows(FileNotFoundException::class.java) { operation() }
        assertEquals(before, content())
        assertEquals("flight", File(root, "flights/flight.igc").readText())
    }

    @Test
    fun `finds files and folders by their exact names`() {
        assertEquals(root, documents.file("public"))
        assertEquals(File(root, "flights/flight.igc"), documents.regularFile(FLIGHT))
        assertEquals(listOf(File(root, "flights/flight.igc")), documents.children("public/flights"))
        for (id in listOf("public", "public/flights", FLIGHT)) {
            assertEquals(id, documents.id(documents.file(id)))
        }
    }

    @Test
    fun `rejects all other IDs`() {
        val ids = listOf(
            "", "/", "flights", "Public", "public/", "/public", "public//flights", "public/./flights",
            "public/..", "public/../secret", "public/flights/../../secret", "public/flights/..",
            "public/FLIGHTS", "public/flights/FLIGHT.igc", "public/flights/missing.igc",
            "public/flights/flight.igc/", "public/flights/flight.igc/x", "public/flights/flight.igc\u0000",
            root.path, "public${root.path}"
        )
        for (id in ids) {
            assertRefused { documents.file(id) }
            assertRefused { documents.regularFile(id) }
            assertRefused { documents.children(id) }
            assertRefused { documents.create(id, "new", false) }
            assertRefused { documents.rename(id, "new") }
            assertRefused { documents.delete(id) }
        }
        assertRefused { documents.regularFile("public/flights") }
        assertRefused { documents.children(FLIGHT) }
        assertRefused { documents.create(FLIGHT, "new", false) }
    }

    @Test
    fun `rejects another case on a storage that ignores it`() {
        val storage = temporary.newFolder("storage")
        File(storage, "FLIGHTS").mkdir()
        // The storage finds the folder with both names, but it lists only one.
        val root = object : File(storage.path) {
            override fun list() = arrayOf("flights")
        }

        val documents = PublicDocuments(root) {}

        assertThrows(FileNotFoundException::class.java) { documents.file("public/FLIGHTS") }
    }

    @Test
    fun `opens a file only with modes that need the write access for a change`() {
        for (mode in listOf("r", "w", "wt", "wa", "rw", "rwt")) assertTrue(mode, isOpenMode(mode))
        for (mode in listOf("", "rt", "ra", "rx", "t", "W")) assertFalse(mode, isOpenMode(mode))
    }

    @Test
    fun `finds all folders around a document`() {
        assertEquals(listOf("public", "public/flights"), ancestors(FLIGHT))
        assertTrue(ancestors("public").isEmpty())
    }

    @Test
    fun `does not follow links`() {
        val secret = File(temporary.root, "secret").toPath()
        Files.createSymbolicLink(File(root, "file").toPath(), secret)
        Files.createSymbolicLink(File(root, "folder").toPath(), temporary.root.toPath())

        assertRefused { documents.file("public/file") }
        assertRefused { documents.file("public/folder/secret") }
        assertEquals(listOf("debug", "flights"), documents.children("public").map { it.name }.sorted())
    }

    @Test
    fun `compares complete path components of a folder`() {
        assertTrue(isDescendant("public", "public/flights"))
        assertTrue(isDescendant("public", FLIGHT))
        assertTrue(isDescendant("public/flights", FLIGHT))
        assertFalse(isDescendant("public/flights", "public/flights"))
        assertFalse(isDescendant("public/flights", "public"))
        assertFalse(isDescendant("public/flights", "public/flights-2/flight.igc"))
        assertFalse(isDescendant("public/flights", "public/flights/../debug"))
        assertFalse(isDescendant("public/FLIGHTS", FLIGHT))
        assertFalse(isDescendant("", FLIGHT))
    }

    @Test
    fun `creates files and folders`() {
        assertEquals("public/shared", documents.create("public", "shared", isFolder = true))
        assertEquals("public/shared/a.cup", documents.create("public/shared", "a.cup", isFolder = false))

        val expected = listOf("debug/", "flights/", "flights/flight.igc", "shared/", "shared/a.cup")
        assertEquals(expected, content())
    }

    @Test
    fun `never replaces a file or folder`() {
        documents.create("public/flights", "other.igc", isFolder = false)
        assertRefused { documents.create("public/flights", "flight.igc", isFolder = false) }
        assertRefused { documents.create("public/flights", "flight.igc", isFolder = true) }
        assertRefused { documents.rename("public/flights/other.igc", "flight.igc") }
        assertTrue(removed.isEmpty())
    }

    @Test
    fun `rejects names that are not one path component`() {
        for (name in listOf("", ".", "..", "/", "a/b", "../secret", "/secret", "a\u0000b", "a".repeat(300))) {
            assertRefused { documents.create("public", name, isFolder = false) }
            assertRefused { documents.create("public", name, isFolder = true) }
            assertRefused { documents.rename(FLIGHT, name) }
        }
    }

    @Test
    fun `keeps the folders of the app`() {
        for (id in listOf("public", "public/flights", "public/debug")) {
            assertRefused { documents.delete(id) }
            assertRefused { documents.rename(id, "new") }
        }
        assertFalse(documents.isRemovable(File(root, "FLIGHTS")))
        assertTrue(documents.isRemovable(File(root, "flights/debug")))
    }

    @Test
    fun `rename ends the access to the old names`() {
        documents.create("public", "old", isFolder = true)
        documents.create("public/old", "a.cup", isFolder = false)

        assertEquals("public/new", documents.rename("public/old", "new"))

        assertEquals(listOf("debug/", "flights/", "flights/flight.igc", "new/", "new/a.cup"), content())
        // Android ends the access to `old` itself.
        assertEquals(listOf("old/a.cup"), removed)
    }

    @Test
    fun `delete ends the access to everything in a folder and does not follow links`() {
        documents.create("public", "old", isFolder = true)
        documents.create("public/old", "a.cup", isFolder = false)
        Files.createSymbolicLink(File(root, "old/link").toPath(), temporary.root.toPath())

        documents.delete("public/old")
        documents.delete(FLIGHT)

        assertEquals(listOf("debug/", "flights/"), content())
        assertEquals("old", removed[2])
        assertEquals(setOf("old", "old/a.cup", "old/link", "flights/flight.igc"), removed.toSet())
        assertTrue(File(temporary.root, "secret").exists())
    }
}
