package dev.suzaku.android.ime

import android.app.KeyguardManager
import android.content.Context
import android.os.Build
import android.os.UserManager
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import java.io.File
import java.io.FileNotFoundException
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** An isolated credential-encrypted, backup-excluded service. Never access the
 * filesystem or Android Keystore on the IME or UI thread. Slot zero retains
 * the exact original filename, key, authenticated data and consent binding. */
internal class ModelCredentialStore(context: Context, val slot: Int = 0) {
    init {
        require(slot in slots)
    }
    // A fresh GCM IV identifies the record reviewed by the user, even if
    // another window has since written a different key for the same URL.
    data class Entry(
        val endpoint: String, val imported: Boolean, private val revision: List<Byte>, val slot: Int = 0,
    ) {
        // An opaque reference to this exact credential record, never its token.
        fun binding(): String {
            val digest = java.security.MessageDigest.getInstance("SHA-256")
            if (slot != 0) digest.update(slot.toByte())
            digest.update(revision.toByteArray())
            return android.util.Base64.encodeToString(digest.digest(endpoint.toByteArray()), android.util.Base64.NO_WRAP)
        }
    }

    private val app = context.applicationContext
    private val suffix = if (slot == 0) "" else ".$slot"
    private val alias = "suzaku.model.credential.v1$suffix"
    private val file get() = AtomicFile(File(app.noBackupFilesDir, "model-credential.v1$suffix"))
    private val aad = (app.packageName + "/model-credential/v1" + suffix).toByteArray()

    // Include unreadable records. Never offer a damaged service as free space.
    fun occupied(): Boolean = synchronized(lock) {
        requireUnlocked()
        val path = file.baseFile
        path.exists() || File(path.path + ".bak").exists()
    }

    private fun requireUnlocked() {
        check(!app.isDeviceProtectedStorage &&
            app.getSystemService(UserManager::class.java)?.isUserUnlocked == true &&
            app.getSystemService(KeyguardManager::class.java)?.isDeviceLocked == false)
    }

    private fun keystore() = KeyStore.getInstance(PROVIDER).apply { load(null) }

    private fun key(create: Boolean): SecretKey {
        val existing = keystore().getKey(alias, null)
        if (existing is SecretKey) return existing
        check(create && existing == null)
        val spec = KeyGenParameterSpec.Builder(
            alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
        ).setKeySize(256)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
        // API 31–34 can permanently lose an unlocked-device-required key after a
        // lock-screen change. Check the lock explicitly on every supported API.
        if (Build.VERSION.SDK_INT >= 35) spec.setUnlockedDeviceRequired(true)
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, PROVIDER).run {
            init(spec.build())
            generateKey()
        }
    }

    /** Null means absent. Locked, damaged and inaccessible records are errors. */
    fun entry(): Entry? = synchronized(lock) { read(null) {} }

    /** Consent and replacement use the same lock order (credential, then grant).
     * Never run remote calls inside this block. */
    fun withCurrent(expected: Entry, update: () -> Unit) = synchronized(lock) {
        check(entry() == expected)
        update()
    }

    /** The short-lived copy belongs to the sending worker. Never hold the
     * storage lock through a network operation or hand token bytes to the UI. */
    fun copyForRequest(expected: Entry): ByteArray = synchronized(lock) {
        check(entry() == expected)
        var copy: ByteArray? = null
        withTokenFor(expected.endpoint) { copy = it.copyOf() }
        checkNotNull(copy)
    }

    fun withTokenFor(endpoint: String, consume: (ByteArray) -> Unit) = synchronized(lock) {
        check(read(endpoint, consume) != null)
    }

    fun withOwnedTokenFor(expected: Entry, consume: (ByteArray) -> Unit) = synchronized(lock) {
        check(!expected.imported && entry() == expected)
        withTokenFor(expected.endpoint, consume)
    }

    private fun read(expected: String?, consume: (ByteArray) -> Unit): Entry? {
        requireUnlocked()
        val slot = file
        val stream = try {
            slot.openRead()
        } catch (error: FileNotFoundException) {
            if (slot.baseFile.exists()) throw error
            return null
        }
        val record = stream.use { input ->
            val size = input.channel.size()
            require(size in (IV_SIZE + TAG_SIZE + 1).toLong()..MAX_RECORD.toLong())
            ByteArray(size.toInt()).also {
                java.io.DataInputStream(input).readFully(it)
                check(input.read() == -1)
            }
        }
        val cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.DECRYPT_MODE, key(false), GCMParameterSpec(TAG_SIZE * 8, record, 0, IV_SIZE))
        cipher.updateAAD(aad)
        val metadata = ModelCredential.read(cipher.doFinal(record, IV_SIZE, record.size - IV_SIZE), expected) {
            requireUnlocked()
            consume(it)
        }
        return Entry(metadata.endpoint, metadata.imported, record.take(IV_SIZE), this.slot)
    }

    /** Refuse silent replacement, including a stale settings page after rotation. */
    fun save(endpoint: String, token: ByteArray, previous: Entry?, imported: Boolean = false) = synchronized(lock) {
        try {
            check(entry() == previous)
            val plain = ModelCredential.encode(endpoint, token, imported)
            val record = try {
                val cipher = Cipher.getInstance(TRANSFORMATION)
                cipher.init(Cipher.ENCRYPT_MODE, key(previous == null))
                cipher.updateAAD(aad)
                val iv = cipher.iv
                check(iv.size == IV_SIZE)
                iv + cipher.doFinal(plain)
            } finally {
                plain.fill(0)
            }
            requireUnlocked()
            AssistantAccess.revokeSlot(app, slot)
            val slot = file
            val stream = slot.startWrite()
            try {
                stream.write(record)
                stream.fd.sync()
                slot.finishWrite(stream)
            } catch (failure: Exception) {
                slot.failWrite(stream)
                throw failure
            }
            // AtomicFile may report a failed rename only to the system log.
            withTokenFor(endpoint) { check(it.contentEquals(token)) }
            check(entry()?.imported == imported)
        } finally {
            token.fill(0)
        }
    }

    fun clear(previous: Entry?) = synchronized(lock) {
        requireUnlocked()
        // A failed read may be cleared explicitly, but a replacement that
        // arrived since the confirmation must never be silently erased.
        if (previous == null) check(runCatching { entry() }.getOrNull() == null)
        else check(entry() == previous)
        AssistantAccess.revokeSlot(app, slot)
        val store = keystore()
        if (store.containsAlias(alias)) store.deleteEntry(alias)
        check(!store.containsAlias(alias))
        val slot = file
        slot.delete()
        check(!slot.baseFile.exists())
    }

    companion object {
        val slots = if (BuildConfig.ASSISTANT_ONLINE) 0..7 else 0..0
        private val lock = Any()
        private const val PROVIDER = "AndroidKeyStore"
        private const val TRANSFORMATION = "AES/GCM/NoPadding"
        private const val IV_SIZE = 12
        private const val TAG_SIZE = 16
        private const val MAX_RECORD = IV_SIZE + TAG_SIZE + ModelCredential.MAX_CONTENT
    }
}
