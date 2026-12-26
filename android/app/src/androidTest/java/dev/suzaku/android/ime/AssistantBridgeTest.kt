package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

/** No socket, model credential or application text is required. */
class AssistantBridgeTest {
    @Test fun localWritingDraftKeepsThePrefixWhenChoosingAndUndoingInitials() {
        for ((prefix, spelling, expected) in listOf(
            Triple("那就，", "mtzj", listOf("明天再见", "明天再交")),
            Triple("好的，", "bkq", listOf("不客气", "别客气")),
        )) {
            val draft = WritingDraft(
                7L, SuzakuLanguagePair(SuzakuInputLanguage.CHINESE),
                numberRow = false, original = prefix, canShareOriginal = false,
            )
            for (letter in spelling) assertTrue(draft.type(letter.toString()))
            val labels = draft.snapshot.candidateLabels
            assertEquals(expected.map { prefix + it }, labels.take(2))
            assertTrue(prefix + spelling in labels)
            assertNull(draft.seed)
            val page = CandidateRenderState.present(
                draft.snapshot, draft.field, draft.language.code, secure = false,
                compositionEnabled = true, editorLabels = null,
            )
            assertTrue(draft.candidate(checkNotNull(page.choose(1))))
            assertEquals(prefix + expected[1], draft.text)
            assertNull(draft.seed)
            assertTrue(draft.undo())
            assertEquals(prefix + spelling, draft.text)
            assertEquals(labels, draft.snapshot.candidateLabels)
            assertNull(draft.seed)
        }
    }

    @Test fun everyKeyboardSettingRoundTripsThroughTheShippedRustParser() {
        val cases = buildList<KeyboardChange> {
            SuzakuHand.entries.forEach { add(KeyboardChange.Hand(it)) }
            for (option in KeyboardChange.Option.entries) {
                add(KeyboardChange.Switch(option, true))
                add(KeyboardChange.Switch(option, false))
            }
            add(KeyboardChange.Theme(null))
            for (light in SuzakuSkin.entries) {
                add(KeyboardChange.Theme(light))
                for (dark in SuzakuSkin.entries) add(KeyboardChange.DayNight(light, dark))
            }
        }
        assertEquals(30, cases.map { it.command() }.distinct().size)
        for (change in cases) {
            val line = change.command()
            val result = requireNotNull(SuzakuNativeBridge.nativeAssistantCommand(line)) { line }
            assertEquals(line, (ChatPlan.parse(result) as? KeyboardChange)?.command())
        }
        for (line in listOf("/hand auto", "/numbers 1", "/haptics Off", "/autocap yes",
            "/theme default", "/themes suzaku", "/themes system baihu",
            "/themes baihu xuanwu qinglong", "/theme suzaku\n/numbers on")) {
            assertNull(line, SuzakuNativeBridge.nativeAssistantCommand(line))
        }
    }

    @Test fun keyboardPredictionsAreSingleUseAndDoNotShareTheChatTicket() {
        val native = SuzakuNativeBridge
        val id = 7_071_000L
        fun send(n: Long) = native.nativeSmartSend(
            n, "invalid", "fixture", "unknown", byteArrayOf(1), "en", "hello", "", false,
        )
        try {
            assertFalse(native.nativeSmartStart(0, 5_000, 3))
            assertFalse(native.nativeSmartStart(id, 12_001, 3))
            assertFalse(native.nativeSmartStart(id, 5_000, 4))
            assertFalse(native.nativeSmartStart(id, 3_000, 0))
            assertTrue(native.nativeAssistantStart(id))
            assertTrue(native.nativeSmartStart(id, 12_000, 1))
            assertFalse(native.nativeSmartStart(id + 1, 3_000, 2))
            native.nativeSmartCancel(id)
            assertFalse(native.nativeAssistantStart(id + 1))
            assertTrue(native.nativeSmartStart(id + 1, 3_000, 2))
            assertArrayEquals(arrayOf("cancelled"), send(id))
            assertArrayEquals(arrayOf("config"), send(id + 1))
            assertArrayEquals(arrayOf("cancelled"), send(id + 1))
        } finally {
            native.nativeSmartCancel(id)
            native.nativeSmartCancel(id + 1)
            native.nativeAssistantCancel(id)
            native.nativeAssistantCancel(id + 1)
        }
    }

    @Test fun nativeProposalsUseOnlyTheMobileVocabulary() {
        val native = SuzakuNativeBridge
        val commands = listOf(
            "/input zh" to arrayOf("language", "zh"),
            "/page next" to arrayOf("next", ""),
            "/page previous" to arrayOf("previous", ""),
            "/append 明日" to arrayOf("append", "明日"),
            "/replace A🦊" to arrayOf("replace", "A🦊"),
            "/clear" to arrayOf("clear", ""),
            "/tune quick" to arrayOf("tune", "quick"),
            "/tune balanced" to arrayOf("tune", "balanced"),
            "/tune deep" to arrayOf("tune", "deep"),
        )
        for ((line, expected) in commands) {
            assertArrayEquals(expected, native.nativeAssistantCommand(line))
        }
        for (line in listOf("/send", "/commit", "/input de", "/replace ", "/settings", "/page 1",
            "/tune auto", "/tune deep 2", "/tune deep\n/clear")) {
            assertNull(native.nativeAssistantCommand(line))
        }
    }

    @Test fun cancelledAndAlreadyClaimedTicketsCannotReachTransport() {
        val native = SuzakuNativeBridge
        val first = 7_070_000L
        val second = first + 1
        // Deliberately invalid endpoint and protocol. No network path exists.
        fun send(id: Long) = native.nativeAssistantSend(
            id, "invalid", "fixture", "unknown", byteArrayOf(1), arrayOf("hello"), false,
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
