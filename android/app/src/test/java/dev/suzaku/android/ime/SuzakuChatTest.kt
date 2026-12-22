package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class SuzakuChatTest {
    private val recipient = AssistantAccess.Grant("test-slot", "synthetic", "openai-compatible", "one")
    private val stopped = mutableListOf<Long>()
    private fun session() = SuzakuChat(SuzakuLanguagePair(), false,
        lookup = { _, spelling, page -> arrayOf(spelling, "0", page.toString(), "2", if (page == 0) "hello" else "help") },
        parse = { if (it == "/clear") arrayOf("clear", "") else null },
        stop = { stopped.add(it) },
    )

    @Test fun allCommandsStayLocalAndManualDraftNeedsReview() {
        val chat = session()
        for (value in listOf("hello", "  /unknown", "/clear")) {
            chat.clear()
            chat.type(value)
            chat.send { _, _ -> error("offline") }
            when (value) {
                "hello" -> assertEquals("hello", (chat.plan as ChatPlan.Replace).text)
                "/clear" -> assertSame(ChatPlan.Clear, chat.plan)
                else -> assertNull(chat.plan)
            }
        }
        chat.grant = recipient
        chat.clear()
        chat.type(" /clear")
        chat.send { _, _ -> error("no command may leave the keyboard") }
        assertNull(chat.plan)
    }

    @Test fun editsAndStopsRetireLateResponsesEvenAfterRetyping() {
        val chat = session().apply { grant = recipient }
        chat.type("ab")
        chat.send { _, _ -> 12 }
        chat.send { _, _ -> error("duplicate") }
        chat.backspace()
        chat.type("b")
        assertEquals(listOf(12L), stopped)
        chat.send { _, _ -> 13 }
        assertFalse(chat.receive(12, arrayOf("ok", "stale", "clear", "")))
        assertNull(chat.plan)
        assertEquals(13L, chat.pending)
        chat.cancel()
        assertFalse(chat.receive(13, arrayOf("ok", "late")))
        assertEquals("ab", chat.text)
        assertEquals(listOf(12L, 13L), stopped)
        assertNull(chat.answer)
    }

    @Test fun onlyConfirmedPairsTravelAndAnAnswerIsNeverACommand() {
        val chat = session().apply { grant = recipient }
        repeat(5) { i ->
            chat.type("question$i")
            chat.send { grant, messages ->
                assertSame(recipient, grant)
                val sent = (maxOf(0, i - 2) until i).flatMap { listOf("question$it", "/clear") }
                assertEquals(sent + "question$i", messages.toList())
                i + 1L
            }
            assertTrue(chat.receive(i + 1L, arrayOf("ok", "/clear")))
            assertNull(chat.plan)
            assertEquals("", chat.text)
        }
        chat.type("new turn")
        chat.send { _, _ -> 15 }
        chat.clear()
        assertFalse(chat.receive(15, arrayOf("ok", "too late")))
        chat.type("reset")
        chat.send { _, turns ->
            assertEquals(listOf("reset"), turns.toList())
            16
        }
        assertTrue(chat.receive(16, arrayOf("ok", "switch?", "language", "ja")))
        assertEquals(SuzakuInputLanguage.JAPANESE, (chat.plan as ChatPlan.Language).language)
        assertEquals(SuzakuInputLanguage.ENGLISH, chat.language)
        chat.type("no")
        assertNull(chat.plan)
    }

    @Test fun invalidRepliesAndFailuresNeverDiscardOrResendInput() {
        val chat = session().apply { grant = recipient }
        chat.type("本人")
        val replies = listOf(arrayOf("timeout"), arrayOf("denied"), arrayOf("rate"), arrayOf("quota"),
            arrayOf("unavailable"), arrayOf("ok"), arrayOf("ok", "bad", "commit", "unsolicited"),
            arrayOf("ok", "bad", "language", "bad"), arrayOf("config"))
        replies.forEachIndexed { i, data ->
            chat.send { _, turns ->
                assertEquals(listOf("本人"), turns.toList())
                i + 1L
            }
            assertTrue(chat.receive(i + 1L, data))
            assertNull(chat.plan)
            assertNull(chat.answer)
            assertNotNull(chat.notice)
            assertEquals("本人", chat.text)
        }
        assertNull(chat.grant)
    }

    @Test fun privatePageAndCandidateChoiceMatchTheRenderedSpelling() {
        val chat = session()
        chat.type("hel")
        fun state() = CandidateRenderState.present(chat.snapshot, 2, chat.language.code, false, true, null)
        val old = state().choose(0)!!
        assertTrue(chat.candidate(state().turnPage(1)!!))
        assertFalse(chat.candidate(old))
        assertTrue(chat.candidate(state().choose(0)!!))
        chat.type("猫")
        assertEquals("help猫", chat.text)
        chat.backspace()
        chat.backspace()
        assertEquals("hel", chat.text)
    }

    @Test fun unicodeLimitsAreAtomic() {
        val chat = session()
        val full = "😀".repeat(1024)
        assertTrue(chat.type(full))
        assertFalse(chat.type("a"))
        assertEquals(full, chat.text)
        chat.backspace()
        assertTrue(chat.type("語"))
        assertNull(ChatPlan.parse(arrayOf("append", "猫".repeat(257))))
        assertFalse(AssistantAccess.validModel("auto"))
        assertFalse(AssistantAccess.validModel("https://example.invalid/"))
        assertTrue(AssistantAccess.validModel("example/model-v1"))
    }
}
