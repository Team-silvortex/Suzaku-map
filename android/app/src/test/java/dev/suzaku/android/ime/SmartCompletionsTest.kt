package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class SmartCompletionsTest {
    private val grant = AssistantAccess.Grant("test", "synthetic", "openai-compatible", "first")
    private val queue = mutableListOf<() -> Unit>()
    private val replies = mutableListOf<(Long, Array<String>) -> Unit>()
    private val retired = mutableListOf<Long>()
    private var owns = true
    private var now = 0L
    private val ready = arrayOf("ok", "we can agree.", "we can continue.")
    private val smart = SmartCompletions(
        schedule = { _, action -> queue.add(action); { queue.remove(action) } },
        send = { _, _, reply -> replies.add(reply); replies.size.toLong() },
        cancel = { retired.add(it) },
        owns = { owns },
        changed = {},
        now = { now },
    )

    private fun edit(text: String = "we can", auto: Boolean = true) =
        smart.edit(SmartDraft(1, "en", text), auto)

    @Test fun providerRankSurvivesFilteringAndTheWheelUsesTheRequestedOriginalSlot() {
        smart.configure(grant)
        assertEquals(SmartLevel.BALANCED, smart.level)
        val draft = SmartDraft(2, "zh", "shijian")
        for (ranked in listOf(listOf("时间", "事件", "实践"), listOf("事件", "实践", "时间"))) {
            smart.edit(draft, automatic = true)
            queue.removeAt(0).invoke()
            val row = arrayOf("ok", draft.spelling, ranked[0], ranked[0], "", ranked[1], ranked[2])
            replies.last()(replies.size.toLong(), row)
            val page = checkNotNull(smart.choices)
            assertEquals(ranked, page.labels)
            assertEquals(ranked.first(), page.preview())
            for (i in ranked.indices) {
                val rounds = checkNotNull(smart.rounds(page, i))
                assertEquals(ranked[i], rounds.page.labels[rounds.initialSlot])
                rounds.close()
            }
            assertNull(smart.rounds(page, -1))
            assertNull(smart.rounds(page, ranked.size))
            smart.clear()
            assertNull(smart.rounds(page, 1))
        }
        assertEquals(2, replies.size)
        smart.configure(null)
        assertNull(smart.level)
    }

    @Test fun aSmallRemainingBudgetKeepsProviderOrderAndExplainsWhyNothingFits() {
        smart.configure(grant)
        val draft = SmartDraft(2, "en", "we can", capacity = 8)
        fun offer(vararg choices: String) {
            smart.edit(draft, automatic = false)
            smart.trigger()
            replies.last()(replies.size.toLong(), arrayOf("ok", *choices))
        }
        offer("we can continue", "we can agree", "not a completion")
        assertNull(smart.choices)
        assertEquals("length", smart.problem)
        assertFalse(smart.needsAttention)
        offer("not a completion", "we can", "we can\n", "we can" + "a".repeat(416))
        assertNull(smart.choices)
        assertEquals("empty", smart.problem)
        assertFalse(smart.needsAttention)
        offer("we can continue", "we can🦊!", "we can agree", "we can.")
        assertNull(smart.problem)
        assertEquals(listOf("we can🦊!", "we can."), smart.choices!!.labels)
        assertTrue(queue.isEmpty())
        assertEquals(3, replies.size)
    }

    @Test fun pausesCoalesceAndOnlyANewEditStartsAnotherAutomaticCall() {
        edit()
        assertTrue(queue.isEmpty())
        smart.configure(grant)
        assertTrue(queue.isEmpty())
        edit("we")
        assertTrue(queue.isEmpty())
        edit("we ca")
        val late = queue.single()
        edit()
        late()
        assertEquals(0, replies.size)
        queue.removeAt(0).invoke()
        assertTrue(smart.loading)
        edit("we ca", false)
        assertEquals(listOf(1L), retired)
        assertTrue(queue.isEmpty())
        edit()
        queue.removeAt(0).invoke()
        replies[0](1, ready)
        assertNull(smart.choices)
        replies[1](2, ready)
        val result = checkNotNull(smart.choices)
        assertTrue(smart.accepts(result))
        assertEquals(listOf(0, 1), result.item.slots)
        assertEquals("we can ", result.item.label)
        assertEquals(listOf("agree.", "continue."), SuzakuContinuations.cues(result.item, result.labels))
        smart.configure(grant.copy(epoch = "new"))
        assertFalse(smart.accepts(result))
        smart.trigger()
        assertEquals(2, replies.size)
    }

    @Test fun retuningPreservesOnlyTheOriginalGrantAndNeverRestartsGeneration() {
        val deep = grant.copy(epoch = "second", typing = TypingOptions(12_000, 3, true))
        val change = TypingRetune(grant, deep)
        smart.configure(grant)
        edit()
        val timer = queue.single()
        assertTrue(smart.retune(change))
        timer()
        assertTrue(queue.isEmpty() && replies.isEmpty() && smart.canSend)
        smart.trigger()
        val quick = deep.copy(epoch = "third", typing = TypingOptions(3_000, 2, true))
        assertTrue(smart.retune(TypingRetune(deep, quick)))
        replies.single()(1, ready)
        assertNull(smart.choices)
        assertTrue(smart.canSend)
        assertFalse(smart.retune(change))
        for (forged in listOf(deep.copy(epoch = quick.epoch), deep.copy(slot = 1),
            deep.copy(binding = "other"), deep.copy(model = "other"), deep.copy(protocol = "chat-completions-high"),
            deep.copy(typing = deep.typing.copy(automatic = false)))) {
            assertFalse(smart.retune(TypingRetune(quick, forged)))
        }
        assertTrue(smart.canSend)
        smart.togglePause()
        edit("we can stop")
        assertTrue(smart.retune(TypingRetune(quick, deep.copy(epoch = "fourth"))))
        assertTrue(smart.paused && smart.manualOnly)
        smart.togglePause()
        edit("we can stop now")
        assertTrue(queue.isEmpty() && replies.size == 1)
        smart.configure(null)
        assertFalse(smart.retune(change))
        assertFalse(smart.canSend)
    }

    @Test fun pauseCancelGrantAndCaretRetireAllOlderCallbacks() {
        smart.configure(grant)
        edit()
        smart.trigger()
        smart.togglePause()
        replies.first()(1, ready)
        assertNull(smart.choices)
        edit()
        assertTrue(queue.isEmpty())
        smart.trigger() // Resume without sending the paused text.
        assertFalse(smart.paused)
        assertEquals(1, replies.size)
        smart.trigger()
        smart.trigger() // Cancel while loading.
        assertFalse(smart.loading)
        replies.last()(2, ready)
        assertNull(smart.choices)
        smart.trigger()
        owns = false
        replies.last()(3, ready)
        assertNull(smart.choices)
        owns = true
        edit()
        val delayed = queue.single()
        smart.configure(null)
        delayed()
        smart.trigger()
        assertEquals(3, replies.size)
        assertEquals(listOf(1L, 2L), retired)
    }

    @Test fun workerReturnClearsOnlyTheBlockedRetryForTheLiveDraft() {
        var sent = 0
        val rail = SmartCompletions(
            schedule = { _, _ -> error("must stay manual") },
            send = { _, _, _ -> sent++; 0L },
            cancel = { error("no request started") },
            owns = { owns },
            changed = {},
        )
        rail.configure(grant)
        rail.resume(SmartDraft(1, "zh", "nihao"), SmartCompletions.Preview(null, true))
        rail.trigger()
        assertEquals("busy", rail.problem)
        owns = false
        rail.workerReturned()
        assertEquals("busy", rail.problem)
        owns = true
        rail.workerReturned()
        assertNull(rail.problem)
        assertTrue(rail.manualOnly)
        assertNull(rail.choices)
        assertEquals(1, sent)
        rail.clear()
        rail.workerReturned()
        assertFalse(rail.canSend)
        assertEquals(1, sent)
    }

    @Test fun typingAfterResumeDoesNotSilentlySendThePausedPartOfTheSpelling() {
        smart.configure(grant)
        smart.togglePause()
        edit("word")
        smart.togglePause()
        edit("word ")
        assertTrue(smart.manualOnly && queue.isEmpty() && replies.isEmpty())
        smart.trigger()
        assertEquals(1, replies.size)
        smart.clear()
        edit()
        assertFalse(smart.manualOnly)
        assertEquals(1, queue.size)
    }

    @Test fun activatingOverAnIneligibleSpellingStillNeedsATapWhenItBecomesEligible() {
        smart.configure(grant)
        smart.resume(SmartDraft(1, "en", "1234"), SmartCompletions.Preview(null, true))
        smart.trigger()
        assertFalse(smart.canSend)
        edit("1234 test")
        assertTrue(smart.canSend && smart.manualOnly && queue.isEmpty() && replies.isEmpty())
        smart.trigger()
        assertEquals(1, replies.size)
        smart.clear()
        edit("fresh")
        assertEquals(1, queue.size)
    }

    @Test fun switchingSourceWithoutEditingStillRequiresOneExplicitRequestForThatSpelling() {
        smart.configure(grant)
        edit()
        val job = queue.single()
        smart.togglePause()
        smart.togglePause()
        job()
        edit("we can go")
        assertTrue(smart.manualOnly && queue.isEmpty() && replies.isEmpty())
        smart.trigger()
        assertEquals(1, replies.size)
        smart.togglePause()
        replies.single()(1, arrayOf("ok", "we can go now"))
        assertNull(smart.choices)
        smart.togglePause()
        assertTrue(smart.manualOnly && queue.isEmpty())
        smart.clear()
        edit("fresh draft")
        assertEquals(1, queue.size)
    }

    @Test fun invalidResultsAndFailuresNeverCauseBackgroundRetries() {
        smart.configure(grant)
        edit()
        smart.trigger()
        replies.first()(1, arrayOf("denied"))
        assertEquals("denied", smart.problem)
        assertTrue(smart.needsAttention)
        edit()
        assertTrue(queue.isEmpty())
        smart.trigger()
        replies.last()(2, arrayOf("ok", "we can", "not our prefix", "we can do\nthis"))
        assertNull(smart.choices)
        assertEquals("empty", smart.problem)
        assertTrue(queue.isEmpty())
        smart.trigger()
        replies.last()(3, ready)
        val choice = checkNotNull(smart.choices)
        owns = false
        assertFalse(smart.accepts(choice))
        smart.clear()
        assertNull(smart.choices)
    }

    @Test fun transientFailuresRecoverOnAnotherEditWithoutReplayingTheOriginalDraft() {
        smart.configure(grant)
        edit()
        smart.trigger()
        replies.first()(1, arrayOf("timeout"))
        now += 5_999
        edit("we can go")
        assertEquals("timeout", smart.problem)
        assertTrue(queue.isEmpty())
        now++
        assertTrue(queue.isEmpty())
        edit("we can go ")
        queue.removeAt(0).invoke()
        replies.last()(2, arrayOf("rate"))
        now += 29_999
        edit()
        assertTrue(queue.isEmpty())
        now++
        edit()
        assertEquals(1, queue.size)
        assertEquals(2, replies.size)
    }

    @Test fun scalarLimitAndSensitiveOrShortDrafts() {
        fun text(s: String) = SmartDraft(1, "zh", s)
        assertTrue(text("a" + "𠮷".repeat(255)).allowed())
        for (invalid in listOf(" ", "A".repeat(257), "a\nb", "a@b.com", "https://test", "123456",
            "sk-test-only", "Bearer placeholder")) assertFalse(text(invalid).allowed())
        assertNull(text("a").delayMs())
        assertNull(SmartDraft(1, "en", "abc").delayMs())
        assertTrue(text("task-oriented").allowed())
        assertTrue(text("你好").delayMs() != null)
        assertTrue(text("hello ").delayMs()!! < text("hello").delayMs()!!)
        val single = listOf("好久不见")
        assertFalse(SuzakuContinuations.alternatives(single).grouped)
        val alternatives = listOf("今天一起走", "明天可以吗")
        val item = SuzakuContinuations.alternatives(alternatives)
        assertEquals("", item.label)
        assertEquals(alternatives, SuzakuContinuations.cues(item, alternatives))
    }

    @Test fun quickShortReadingsShareOneCancelableDelayAndRequireAnAutomaticGrant() {
        for (language in listOf("zh", "ja")) {
            fun reading(s: String) = SmartDraft(1, language, s)
            for (value in listOf("ni", "Wo", "HAI", "abc")) assertEquals(1_000L, reading(value).delayMs())
            for (value in listOf("n", "n1", "n ", "a.b")) assertNull(reading(value).delayMs())
            assertNull(SmartDraft(1, language, "hai", preservePrefix = true).delayMs())
            assertNull(SmartDraft(1, language, "hai", workspace = WritingContext.excerpt("hai", "hai", null)).delayMs())
            assertEquals(720L, reading("nihao").delayMs())
            smart.configure(grant)
            smart.edit(reading("ni"), true)
            val cancelled = queue.single()
            smart.edit(reading("nih"), true)
            cancelled()
            assertTrue(replies.isEmpty())
            assertEquals(1, queue.size)
            smart.edit(reading("ni"), false)
            assertTrue(queue.isEmpty())
            smart.configure(grant.copy(typing = grant.typing.copy(automatic = false)))
            smart.edit(reading("ni"), true)
            assertTrue(queue.isEmpty())
        }
    }

    @Test fun byokAcceptsAnExplicitProfileAndOnlyExpandsKnownBases() {
        val endpoint = "https://example.invalid/custom/v1/chat/completions"
        assertEquals(endpoint, ByokProfile.endpoint(endpoint))
        assertEquals(endpoint, ByokProfile.endpoint(" https://example.invalid/custom/v1/ "))
        assertEquals("https://example.invalid/generate", ByokProfile.endpoint("https://example.invalid/generate"))
        for (invalid in listOf("http://example.invalid/v1", "https://example.invalid/v1?other=yes",
            "https://user@example.invalid/chat", "https://example.invalid/path/../v1"))
            assertNull(ByokProfile.endpoint(invalid))
        for (id in ByokExamples.models) assertTrue(ByokExamples.example(id).valid)
        for (invalid in listOf("sk-example", "https://example.invalid/", "auto", "model?key=foo"))
            assertFalse(ByokExamples.example(invalid).valid)
    }

    @Test fun presetsRespectTheSelectedModelWireAndTriggerAcrossServices() {
        val manual = TypingOptions(5_000, 1, automatic = false)
        for (wire in ByokFormat.entries) {
            val initial = ByokProfile("third-party/available-model", wire.id, manual)
            for (level in SmartLevel.entries) {
                val next = initial.tune(level)
                assertTrue(next.valid)
                assertEquals(initial.model, next.model)
                val expected = when (wire.family) {
                    ByokFormat.Family.FIXED -> wire
                    ByokFormat.Family.CHAT -> level.format
                    ByokFormat.Family.COMPAT -> when (level) {
                        SmartLevel.QUICK -> ByokFormat.COMPAT_NONE
                        SmartLevel.BALANCED -> ByokFormat.COMPAT_LOW
                        SmartLevel.DEEP -> ByokFormat.COMPAT_HIGH
                    }
                }
                assertEquals(expected, next.format)
                assertEquals(level, next.level)
                assertEquals(next, next.tune(level))
                assertEquals(TypingOptions(level.waitMs, level.choices, automatic = false), next.typing)
                assertEquals(TypingOptions(), next.forChat().typing)
                assertEquals(next.protocol, next.forChat().protocol)
            }
        }
        assertEquals("openai-compatible", ByokProfile("anything").protocol)
        assertFalse(ByokProfile("anything", "unsupported").valid)
        assertFalse(ByokProfile("anything", typing = TypingOptions(5001, 2)).valid)
    }

    @Test fun examplesAreEditingShortcutsOnlyForExactDestinations() {
        for (template in listOf(ByokTemplate.OPENAI, ByokTemplate.DEEPSEEK)) {
            val url = checkNotNull(template.endpoint)
            assertEquals(template, ByokTemplate.forEndpoint(url))
            assertTrue(ModelCredential.validEndpoint(url))
            assertTrue(template.initial.valid)
            assertEquals(template.models.first(), template.initial.model)
            assertEquals(SmartLevel.BALANCED, template.initial.level)
            assertEquals(ByokTemplate.CUSTOM, ByokTemplate.forEndpoint("$url/other"))
            assertEquals(ByokTemplate.CUSTOM, ByokTemplate.forEndpoint(url.replace(".com/", ".com.invalid/")))
            assertEquals(ByokTemplate.CUSTOM, ByokTemplate.forEndpoint("https://example.invalid/v1/chat/completions"))
        }
        assertTrue(ByokTemplate.CUSTOM.initial.model.isEmpty())
    }

    @Test fun starterChatEffortIsIndependentOfTypingAndOnlyProposedInTheSimpleForm() {
        val example = ByokTemplate.OPENAI
        val typing = example.initial
        assertEquals("gpt-6.1-terra", typing.model)
        assertTrue(typing.model in example.models)
        assertEquals(typing.model, example.proposeChat(typing, false).model)
        assertEquals(ByokFormat.LOW, typing.format)
        assertEquals(TypingOptions(5000, 3), typing.typing)
        assertEquals(ByokFormat.MEDIUM, example.proposeChat(typing, false).format)
        assertEquals(typing, example.proposeChat(typing, true))
        for (custom in listOf(typing.copy(model = "custom"), ByokExamples.example("gpt-6.1-sol"),
            typing.tune(SmartLevel.DEEP),
            typing.copy(protocol = ByokFormat.PROVIDER.id), typing.tune(SmartLevel.QUICK))) {
            assertEquals(custom.forChat(), example.proposeChat(custom, false))
        }
        assertEquals(typing, ByokTemplate.CUSTOM.proposeChat(typing, false))
        val older = grant.copy(model = "gpt-6.1-sol", protocol = "chat-completions-medium")
        assertEquals(ByokFormat.MEDIUM, ByokProfile.from(older).format)
        assertEquals(older.model, ByokProfile.from(older).tune(SmartLevel.BALANCED).model)
    }

    @Test fun legacyGrantsKeepTheirOriginalLimitsAndPartialProfilesFailClosed() {
        assertEquals(TypingOptions(5_000, 3, true), TypingOptions.from(mapOf("model" to "old")))
        val stored = mapOf("typing_version" to 1, "choices" to 2, "wait_ms" to 12_000L, "automatic" to false)
        assertEquals(TypingOptions(12_000, 2, false), TypingOptions.from(stored))
        for (key in stored.keys) assertNull(TypingOptions.from(stored - key))
        for (wrong in listOf("typing_version" to 2, "choices" to 4, "wait_ms" to 1L, "automatic" to 1)) {
            assertNull(TypingOptions.from(stored + wrong))
        }
    }

    @Test fun manualGrantsCannotAutoSendAndRetiringSettingsDiscardsPendingWork() {
        smart.configure(grant)
        edit()
        val old = queue.single()
        smart.configure(grant.copy(typing = TypingOptions(12_000, 1, false)))
        old()
        edit()
        assertTrue(smart.tapOnly)
        assertTrue(queue.isEmpty() && replies.isEmpty())
        smart.trigger()
        replies.single()(1, ready)
        val response = checkNotNull(smart.choices)
        assertEquals(listOf("we can agree."), response.labels)
        assertFalse(response.item.grouped)
        smart.configure(grant)
        assertFalse(smart.accepts(response))
        assertTrue(queue.isEmpty())
    }
}
