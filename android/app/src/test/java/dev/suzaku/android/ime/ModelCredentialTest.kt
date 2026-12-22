package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class ModelCredentialTest {
    private val url = "https://model.example:3443/v1/chat/completions"

    @Test fun oneHttpsRecipientWithoutInlineCredentials() {
        assertTrue(ModelCredential.validEndpoint(url))
        listOf("", "https://example.com", "https://host:70000/model",
            "https://host:0/model", "https://user@host/model", "file:///tmp/a",
            "http://host/path", "$url#fragment", "$url?token=x", "$url\n",
            "https://host/a/../generate", "https://host/%2e%2e/path"
        ).forEach { assertFalse(ModelCredential.validEndpoint(it)) }
    }

    @Test fun tokenIsBoundAndTemporaryCopiesAreWiped() {
        val expected = ModelCredential.copyToken("fixture-only")!!
        val packed = ModelCredential.encode(url, expected)
        var borrowed: ByteArray? = null
        val info = ModelCredential.read(packed, url) { borrowed = it; assertArrayEquals(expected, it) }
        assertEquals(url, info.endpoint)
        assertFalse(info.imported)
        assertTrue(ModelCredential.read(ModelCredential.encode(url, expected, true), null) {}.imported)
        assertTrue(packed.all { it == 0.toByte() })
        assertTrue(borrowed!!.all { it == 0.toByte() })
        val second = ModelCredential.encode(url, expected)
        assertTrue(runCatching {
            ModelCredential.read(second, "$url/new") { fail() }
        }.isFailure)
        assertTrue(second.all { it == 0.toByte() })
    }

    @Test fun invalidTokensAndTruncatedDataFailClosed() {
        listOf("", "   ", "a b", "a\u0000b", "\n", "a\r", "令牌", "a".repeat(8193)).forEach {
            assertNull(ModelCredential.copyToken(it))
        }
        assertEquals(8192, ModelCredential.copyToken("a".repeat(8192))?.size)
        listOf(ByteArray(0), ByteArray(63) { 127 }, ByteArray(300) { -1 }).forEach { bytes ->
            val result = runCatching { ModelCredential.read(bytes, url) { fail() } }
            assertTrue(result.isFailure)
            assertTrue(bytes.all { it == 0.toByte() })
        }
    }
}
