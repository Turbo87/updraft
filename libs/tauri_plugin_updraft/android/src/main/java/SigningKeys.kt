package aero.updraft.mobile

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.security.KeyPairGenerator
import java.security.KeyStore
import java.security.PrivateKey
import java.security.Signature
import java.security.spec.ECGenParameterSpec
import java.util.concurrent.Executors

private const val PROVIDER = "AndroidKeyStore"

/**
 * The keys in the secure hardware of the phone that sign IGC files.
 *
 * Rust decides when a key is necessary and if it is valid. Each function can block for some seconds,
 * so it must run on a [KeystoreThread].
 */
internal object SigningKeys {
    private fun keyStore(): KeyStore = KeyStore.getInstance(PROVIDER).apply { load(null) }

    /**
     * Creates a P-384 key in the TEE, for signatures with SHA-384.
     *
     * Google certifies the key, the app, and the state of the phone together with [challenge]. This
     * can take about 20 s when the phone must get new certificates. A phone without them can use its
     * factory key and reports no error.
     */
    fun create(alias: String, challenge: String) {
        val spec = KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_SIGN)
            .setAlgorithmParameterSpec(ECGenParameterSpec("secp384r1"))
            .setDigests(KeyProperties.DIGEST_SHA384)
            .setAttestationChallenge(challenge.toByteArray())
            .build()
        KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, PROVIDER).run {
            initialize(spec)
            generateKeyPair()
        }
    }

    /**
     * Returns the certificates in DER form, from the one of the key to the root. Returns null if the
     * key does not exist.
     */
    fun certificates(alias: String): List<ByteArray>? {
        val keyStore = keyStore()
        // The keystore also has no chain after an internal error. Only `getKey()` shows the difference.
        keyStore.getKey(alias, null) ?: return null
        val chain = checkNotNull(keyStore.getCertificateChain(alias)) { "The key has no certificates" }
        return chain.map { it.encoded }
    }

    /** Returns the ECDSA signature in DER form, or null if the key does not exist. */
    fun sign(alias: String, message: String): ByteArray? {
        val key = keyStore().getKey(alias, null) ?: return null
        return Signature.getInstance("SHA384withECDSA").run {
            initSign(key as PrivateKey)
            update(message.toByteArray())
            sign()
        }
    }

    /** Returns the aliases of all keys of the app. After an internal error, some can be missing. */
    fun aliases(): List<String> = keyStore().aliases().toList()

    /** Deletes a key. A missing key is no error. */
    fun delete(alias: String) = keyStore().deleteEntry(alias)
}

/** Runs the work with the keystore on one thread, because Android calls the plugin on the main thread. */
internal class KeystoreThread {
    private val executor = Executors.newSingleThreadExecutor()

    /** Runs [task] after the tasks before it, and always passes its result or its failure to [done]. */
    fun <T> run(task: () -> T, done: (Result<T>) -> Unit) {
        executor.execute { done(runCatching(task)) }
    }
}

/** Returns the messages of the exception and of its causes, because the keystore hides the reason there. */
internal fun Throwable.describe(): String =
    generateSequence(this) { it.cause }.joinToString(": ")
