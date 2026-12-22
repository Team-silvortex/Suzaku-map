package dev.suzaku.android.ime

import java.net.URI
import java.nio.ByteBuffer

/** This slot belongs to one exact HTTPS generation URL. Changing it needs a new token. */
internal object ModelCredential {
    private const val MAX_ENDPOINT = 2048
    private const val MAX_TOKEN = 8192
    const val MAX_CONTENT = 5 + MAX_ENDPOINT + MAX_TOKEN

    class Metadata(val endpoint: String, val imported: Boolean)

    fun validEndpoint(value: String): Boolean {
        if (value.length !in 1..MAX_ENDPOINT || !value.startsWith("https://") ||
            value.any { it.code !in 33..126 } || value.contains('%')
        ) return false
        val uri = runCatching { URI(value) }.getOrNull() ?: return false
        return !uri.host.isNullOrEmpty() && uri.rawUserInfo == null &&
            uri.rawQuery == null && uri.rawFragment == null &&
            uri.rawPath.length > 1 && uri.normalize() == uri &&
            !uri.rawAuthority.endsWith(':') && (uri.port == -1 || uri.port in 1..65535)
    }

    // Never turn the password editor's contents into an immutable String.
    fun copyToken(input: CharSequence): ByteArray? {
        if (input.length !in 1..MAX_TOKEN || input.any { it.code !in 33..126 }) return null
        return ByteArray(input.length) { input[it].code.toByte() }
    }

    private fun validToken(bytes: ByteArray) =
        bytes.size in 1..MAX_TOKEN && bytes.all { it.toInt() in 33..126 }

    fun encode(endpoint: String, token: ByteArray, imported: Boolean = false): ByteArray {
        require(validEndpoint(endpoint) && validToken(token))
        val url = endpoint.toByteArray(Charsets.US_ASCII)
        return ByteBuffer.allocate(5 + url.size + token.size)
            .put(if (imported) 1.toByte() else 0.toByte())
            .putInt(url.size).put(url).put(token).array()
    }

    /** The consumer must not retain the temporary bytes. No token is returned for a new target. */
    fun read(bytes: ByteArray, expected: String?, consume: (ByteArray) -> Unit): Metadata {
        try {
            require(bytes.size in 7..MAX_CONTENT)
            val buffer = ByteBuffer.wrap(bytes)
            val origin = buffer.get().toInt()
            require(origin in 0..1)
            val n = buffer.int
            require(n in 1..MAX_ENDPOINT && n < buffer.remaining())
            val endpoint = String(bytes, 5, n, Charsets.US_ASCII)
            require(validEndpoint(endpoint))
            val token = bytes.copyOfRange(5 + n, bytes.size)
            try {
                require(validToken(token))
                if (expected != null) {
                    require(expected == endpoint)
                    consume(token)
                }
            } finally {
                token.fill(0)
            }
            return Metadata(endpoint, origin == 1)
        } finally {
            bytes.fill(0)
        }
    }
}
