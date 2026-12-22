package dev.suzaku.android.ime

import android.content.Context
import android.util.AtomicFile
import java.io.File
import java.text.DateFormat
import java.util.Date

/** No pairing state belongs to the keyboard, a Bundle, or an exported Intent. */
internal object OfflinePairing {
    init { System.loadLibrary("suzaku_map") }

    external fun begin(): String?
    external fun cancel(id: String)
    external fun review(id: String, response: String): String?
    external fun targetPolicy(endpoint: String): Int
    external fun expiry(invitation: String, endpoint: String): Long
    external fun code(frame: String): String
    external fun modules(frame: String): ByteArray?
    external fun scan(w: Int, h: Int, pixels: ByteArray): String?
    private external fun seal(invitation: String, endpoint: String, secret: ByteArray): String?
    private external fun accept(id: String, target: String): ByteArray?

    fun issue(store: ModelCredentialStore, entry: ModelCredentialStore.Entry, invite: String): String {
        var response: String? = null
        store.withOwnedTokenFor(entry) { response = seal(invite, entry.endpoint, it) }
        return checkNotNull(response)
    }

    fun save(store: ModelCredentialStore, previous: ModelCredentialStore.Entry?, id: String, url: String) {
        val bytes = checkNotNull(accept(id, url))
        store.save(url, bytes, previous, imported = true)
    }
}

/** A bounded record of generated codes only. No tokens, URLs, images or private keys. */
internal class PairingHistory(context: Context) {
    private val file = AtomicFile(File(context.applicationContext.noBackupFilesDir, "pairing-history.v1"))

    private fun records(): List<String> = try {
        file.openRead().use { input ->
            check(input.channel.size() <= 4096)
            input.bufferedReader().readLines().also { entries ->
                check(entries.size <= MAX && entries.all { FORMAT.matches(it) })
            }
        }
    } catch (error: java.io.FileNotFoundException) {
        if (file.baseFile.exists()) throw error
        emptyList()
    }

    fun record(pair: String, reply: String) = synchronized(lock) {
        val next = "${System.currentTimeMillis()}|$pair|$reply"
        require(FORMAT.matches(next))
        val rows = listOf(next) + records().take(MAX - 1)
        val out = file.startWrite()
        try {
            out.write(rows.joinToString("\n").toByteArray())
            out.fd.sync()
            file.finishWrite(out)
        } catch (failure: Exception) {
            file.failWrite(out)
            throw failure
        }
        check(records() == rows)
    }

    fun display(): String = synchronized(lock) {
        val format = DateFormat.getDateTimeInstance(DateFormat.SHORT, DateFormat.SHORT)
        records().joinToString("\n\n") {
            val (timestamp, pair, reply) = it.split('|')
            "${format.format(Date(timestamp.toLong()))}\n$pair → $reply"
        }
    }

    fun clear() = synchronized(lock) {
        file.delete()
        check(!file.baseFile.exists())
    }

    private companion object {
        val lock = Any()
        const val MAX = 50
        const val CODE = "[A-F0-9]{4} [A-F0-9]{4} [A-F0-9]{4}"
        val FORMAT = Regex("[0-9]{1,16}\\|$CODE\\|$CODE")
    }
}
