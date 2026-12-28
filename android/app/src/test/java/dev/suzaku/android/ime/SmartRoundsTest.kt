package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class SmartRoundsTest {
    @Test fun theTailAndBackspaceUseTheSameClusterBoundaries() {
        for (element in listOf("👩🏽‍💻", "🇯🇵", "1️⃣", "한", "e\u0301")) {
            val rest = "a".repeat(WritingContext.RECENT - 1)
            val text = "before" + element + rest
            val tail = SmartRounds.contextTail(text, text.codePointCount(0, text.length))
            assertEquals(rest, tail)
            assertEquals("before", dropLastTextElement(text.dropLast(tail.length)))
        }
    }

    private val original = SmartChoices(SmartDraft(7L, "zh", "mingtianxiawu"),
        listOf("明天下午我们去散步。", "明天下午有空吗？"))
    private val grant = AssistantAccess.Grant("slot", "sample", "openai-compatible", "epoch")
    private val sent = mutableListOf<SmartDraft>()
    private val cancelled = mutableListOf<Long>()
    private val callbacks = mutableListOf<(Long, Array<String>) -> Unit>()
    private var live = true

    private fun start(origin: SmartChoices = original) = SmartRounds(origin, grant, { recipient, seed, done ->
        assertSame(grant, recipient)
        sent.add(seed)
        callbacks.add(done)
        sent.size.toLong()
    }, { cancelled.add(it) }, { live })

    @Test fun eachTapSendsOnlyTheSelectedOptionAndBackRestoresTheExactBranchForFree() {
        val session = start()
        val selected = original.labels[1]
        session.more(original, 1)
        session.more(original, 0)
        assertEquals(selected, sent.single().spelling)
        callbacks[0](1L, arrayOf("ok", "换掉原句。", selected, "$selected！", "$selected 一起去吗？", "$selected 一起去吗？"))
        val second = session.page
        assertEquals(listOf("$selected 一起去吗？"), second.labels)
        assertEquals(selected.length, second.continuedFrom)
        assertSame(original.draft, second.draft)
        assertEquals(2, session.round)
        session.more(original, 0)
        assertEquals(1, sent.size)
        session.more(second, 0)
        callbacks.last()(2, arrayOf("ok", second.labels.single() + "我带杯咖啡。"))
        assertEquals(3, session.round)
        session.previous()
        assertSame(second, session.page)
        session.previous()
        assertSame(original, session.page)
        assertEquals(0, session.page.continuedFrom)
        assertEquals(1, session.initialSlot)
        assertEquals(2, sent.size)
        assertFalse(session.canGoBack)
    }

    @Test fun failuresCancellationsAndRetiredOwnersNeverSubstituteAnotherDraft() {
        val session = start()
        session.more(original, 1)
        session.stop()
        assertEquals(listOf(1L), cancelled)
        session.more(original, 0)
        callbacks.first()(1, arrayOf("ok", original.labels[1] + "Too late"))
        assertTrue(session.working)
        callbacks.last()(2, arrayOf("timeout"))
        assertEquals("timeout", session.problem)
        assertSame(original, session.page)
        session.more(original, 0)
        live = false
        callbacks.last()(3, arrayOf("ok", original.labels[0] + "Late"))
        assertFalse(session.accepts(original))
        assertSame(original, session.page)
        live = true
        session.more(original, 1)
        session.close()
        callbacks.last()(4, arrayOf("ok", original.labels[1] + "Closed"))
        session.more(original, 0)
        assertFalse(session.accepts(original))
        assertEquals(listOf(1L, 4L), cancelled)
        assertEquals(4, sent.size)
    }

    @Test fun longBranchesUseBoundedUnicodeContextAndBoundedHistoryWithoutLosingThePrefix() {
        val originalText = "好".repeat(71) + "🎄" + "来".repeat(255)
        val root = SmartChoices(original.draft, listOf(originalText))
        val session = start(root)
        repeat(16) { i ->
            val offset = session.page.labels.single().length
            session.more(session.page, 0)
            val seed = sent.last().spelling
            assertTrue(seed.codePointCount(0, seed.length) <= 256)
            if (i == 0) assertEquals("🎄" + "来".repeat(255), seed)
            callbacks.last()(i + 1L, arrayOf("ok", seed + "一起走吧。"))
            assertEquals(offset, session.page.continuedFrom)
        }
        assertEquals(originalText + "一起走吧。".repeat(16), session.page.labels.single())
        repeat(16) { session.previous() }
        assertEquals(5, session.round)
        assertFalse(session.canGoBack)
        session.close()
        assertSame(root, session.page)
    }

    @Test fun keepTheSelectedQuestionAndRejectEchoesEvenAfterAnotherSentence() {
        val selected = "明天下午有空吗？想和你聊聊。"
        val session = start(SmartChoices(original.draft, listOf(selected)))
        session.more(session.page, 0)
        callbacks.last()(1, arrayOf("ok", selected + " 明天下午有空吗？", selected + "如果不方便，也可以改天。"))
        assertEquals(listOf(selected + "如果不方便，也可以改天。"), session.page.labels)
        val second = session.page
        session.more(second, 0)
        callbacks.last()(2, arrayOf("ok", second.labels.single() + "明天下午有空吗？"))
        assertSame(second, session.page)
        assertEquals("empty", session.problem)
        assertTrue(session.canGoBack)
    }

    @Test fun keepAnAdoptablePageIfAnEndingWouldOverflowAndStillAllowAnExactFit() {
        val start = "行".repeat(4095)
        val session = start(SmartChoices(original.draft, listOf(start)))
        session.more(session.page, 0)
        callbacks.last()(1, arrayOf("ok", sent.last().spelling + "一起"))
        assertEquals("length", session.problem)
        assertSame(session.origin, session.page)
        session.more(session.page, 0)
        callbacks.last()(2, arrayOf("ok", sent.last().spelling + "𠮷"))
        assertNull(session.problem)
        assertEquals(start + "𠮷", session.page.labels.single())
        session.more(session.page, 0)
        assertEquals(2, sent.size)
        assertEquals("length", session.problem)
    }

    @Test fun privateOrOutOfBoundsBranchesDoNotMakeRequests() {
        for (text in listOf("user@example.invalid", "https://example.invalid", "好".repeat(4096))) {
            val session = start(SmartChoices(original.draft, listOf(text)))
            session.more(session.page, 0)
            assertNotNull(session.problem)
        }
        assertTrue(sent.isEmpty())
    }
}
