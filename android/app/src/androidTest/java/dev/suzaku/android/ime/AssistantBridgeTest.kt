package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

/** No socket, model credential or application text is required. */
class AssistantBridgeTest {
    @Test fun nativeProposalsUseOnlyTheMobileVocabulary() {
        val native = SuzakuNativeBridge
        val commands = listOf(
            "/input zh" to arrayOf("language", "zh"),
            "/page next" to arrayOf("next", ""),
            "/page previous" to arrayOf("previous", ""),
            "/append 明日" to arrayOf("append", "明日"),
            "/replace A🦊" to arrayOf("replace", "A🦊"),
            "/clear" to arrayOf("clear", ""),
        )
        for ((line, expected) in commands) {
            assertArrayEquals(expected, native.nativeAssistantCommand(line))
        }
        for (line in listOf("/send", "/commit", "/input de", "/replace ", "/settings", "/page 1")) {
            assertNull(native.nativeAssistantCommand(line))
        }
    }

    @Test fun cancelledAndAlreadyClaimedTicketsCannotReachTransport() {
        val native = SuzakuNativeBridge
        val first = 7_070_000L
        val second = first + 1
        // Deliberately invalid endpoint and protocol. No network path exists.
        fun send(id: Long) = native.nativeAssistantSend(
            id, "invalid", "fixture", "unknown", byteArrayOf(1), arrayOf("hello"),
        )
        try {
            assertFalse(native.nativeAssistantStart(0))
            assertTrue(native.nativeAssistantStart(first))
            assertFalse(native.nativeAssistantStart(second))
            native.nativeAssistantCancel(first)
            assertTrue(native.nativeAssistantStart(second))
            native.nativeAssistantCancel(first)
            assertArrayEquals(arrayOf("cancelled"), send(first))
            assertArrayEquals(arrayOf("config"), send(second))
            assertArrayEquals(arrayOf("cancelled"), send(second))
        } finally {
            native.nativeAssistantCancel(first)
            native.nativeAssistantCancel(second)
        }
    }
}
