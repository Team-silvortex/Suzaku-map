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

    @Test fun voiceIsDraftOnlyByDefaultAndExistingTextNeverAutoSends() {
        for (grant in listOf(null, recipient, recipient.copy(directVoice = true))) {
            val chat = session().apply { this.grant = grant }
            if (grant?.directVoice == true) chat.type("Write")
            val before = chat.text
            val turn = checkNotNull(chat.listen({}, {}))
            assertFalse(chat.hear(turn, VoiceUpdate(SuzakuVoicePhase.HEARING, "a frag")))
            assertEquals(before, chat.text)
            chat.send { _, _ -> error("never send a partial") }
            assertFalse(chat.hear(turn, VoiceUpdate(SuzakuVoicePhase.READY, "a greeting")))
            assertEquals(if (before.isNotEmpty()) "Write a greeting" else "a greeting", chat.text)
            assertNull(chat.dictation)
            assertNull(chat.plan)
        }
    }

    @Test fun directSpeechOnlyAcceptsOneFinalFromTheSameGrantAndConversation() {
        val chat = session().apply { grant = recipient.copy(directVoice = true) }
        repeat(4) { i ->
            val turn = checkNotNull(chat.listen({}, {}))
            assertFalse(chat.hear(turn, VoiceUpdate(SuzakuVoicePhase.PROCESSING)))
            assertTrue(chat.hear(turn, VoiceUpdate(SuzakuVoicePhase.READY, "question $i")))
            assertFalse(chat.hear(turn, VoiceUpdate(SuzakuVoicePhase.READY, "duplicate")))
            chat.send { who, turns ->
                assertEquals(chat.grant, who)
                val expected = ((i - 2).coerceAtLeast(0) until i).flatMap { listOf("question $it", "answer $it") }
                assertEquals(expected + "question $i", turns.toList())
                42L
            }
            assertNull(chat.listen({}, {}))
            assertTrue(chat.receive(42L, arrayOf("ok", "answer $i")))
            assertEquals("", chat.text)
        }
        chat.reviewText(checkNotNull(chat.answer))
        assertEquals("answer 3", (chat.plan as ChatPlan.Replace).text)
    }

    @Test fun oldSpeechNeverReappearsAfterAnEditCancelSwitchOrError() {
        val chat = session().apply { grant = recipient.copy(directVoice = true) }
        var cancelled = 0
        for (edit in listOf<() -> Unit>(
            { chat.type("x"); chat.backspace() }, { chat.switchLanguage(SuzakuInputLanguage.CHINESE) },
            { chat.stopDictation() }, { chat.clear() }, { chat.grant = recipient.copy(epoch = "new") },
        )) {
            val old = checkNotNull(chat.listen({}, { cancelled++ }))
            edit()
            assertFalse(chat.hear(old, VoiceUpdate(SuzakuVoicePhase.READY, "late")))
            assertEquals("", chat.text)
        }
        assertEquals(5, cancelled)
        chat.grant = recipient.copy(directVoice = true)
        for (value in listOf("/clear", " /input en", "too long".repeat(155), " ", "a\nb")) {
            val turn = checkNotNull(chat.listen({}, {}))
            assertFalse(chat.hear(turn, VoiceUpdate(SuzakuVoicePhase.READY, value)))
            assertEquals("", chat.text)
            assertNull(chat.plan)
        }
        val failed = checkNotNull(chat.listen({}, {}))
        assertFalse(chat.hear(failed, VoiceUpdate(SuzakuVoicePhase.ERROR)))
        val fresh = checkNotNull(chat.listen({}, {}))
        assertFalse(chat.hear(failed, VoiceUpdate(SuzakuVoicePhase.READY, "stale")))
        assertSame(fresh, chat.dictation)
    }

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

    @Test fun theReviewAndApplyChecksAgreeOnNoOpsAndMissingConfiguration() {
        val chat = session()
        assertFalse(chat.changesSettings(KeyboardChange.Hand(chat.preferences.hand)))
        val other = SuzakuHand.entries.first { it != chat.preferences.hand }
        assertTrue(chat.changesSettings(KeyboardChange.Hand(other)))
        val plan = ChatPlan.Tune(SmartLevel.DEEP)
        assertFalse(chat.changesSettings(plan))
        chat.typing = recipient
        chat.checking = true
        assertFalse(chat.changesSettings(plan))
        chat.checking = false
        assertTrue(chat.changesSettings(plan))
        val target = checkNotNull(chat.tuning(plan))
        chat.typing = recipient.copy(typing = target.typing, protocol = target.protocol)
        assertFalse(chat.changesSettings(plan))
    }

    @Test fun tuningOnlyPreviewsTheExistingTypingGrant() {
        val chat = session().apply { grant = recipient }
        val manual = recipient.copy(model = "different", slot = 1, protocol = "compatible-low",
            typing = TypingOptions(5000, 3, false))
        for (level in SmartLevel.entries) {
            chat.clear()
            chat.typing = null
            chat.type("please change the level")
            chat.send { _, turns -> assertEquals(listOf("please change the level"), turns.toList()); 9 }
            assertTrue(chat.receive(9, arrayOf("ok", "review", "tune", level.code)))
            val plan = chat.plan as ChatPlan.Tune
            assertEquals(level, plan.level)
            assertNull(chat.tuning(plan))
            chat.typing = manual
            val next = checkNotNull(chat.tuning(plan))
            assertEquals("different", next.model)
            assertEquals(ByokFormat.Family.COMPAT, next.format?.family)
            assertFalse(next.typing.automatic)
            assertEquals(level, next.level)
            chat.type("wait")
            assertNull(chat.plan)
            assertEquals(manual, chat.typing)
            assertEquals(recipient, chat.grant)
        }
    }

    @Test fun invalidRepliesAndFailuresNeverDiscardOrResendInput() {
        val chat = session().apply { grant = recipient }
        chat.type("本人")
        val replies = listOf(arrayOf("timeout"), arrayOf("denied"), arrayOf("rate"), arrayOf("quota"),
            arrayOf("unavailable"), arrayOf("ok"), arrayOf("ok", "bad", "commit", "unsolicited"),
            arrayOf("ok", "bad", "language", "bad"), arrayOf("ok", "bad", "tune", "auto"),
            arrayOf("ok", "bad", "tune", "quick", "slot"), arrayOf("config"))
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
