package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class WritingDraftTest {
    private fun draft(original: String = "", local: Boolean = false, en: Boolean = false) = WritingDraft(
        7L, if (en) SuzakuLanguagePair() else SuzakuLanguagePair(SuzakuInputLanguage.CHINESE),
        false, original, !local,
    ) { language, reading, page ->
        if (reading == "ni" && language == "zh") arrayOf(reading, "0", page.toString(), "2", if (page == 0) "你" else "泥")
        else null
    }

    private fun page(draft: WritingDraft) = CandidateRenderState.present(
        draft.snapshot, draft.field, draft.language.code, secure = false,
        compositionEnabled = true, editorLabels = null,
    )

    @Test fun oneFieldKeepsLocalSelectionsAndOnlyConvertsTheUnfinishedSegment() {
        val draft = draft("ni")
        val page1 = page(draft)
        assertTrue(draft.candidate(checkNotNull(page1.turnPage(1))))
        val page2 = page(draft)
        assertFalse(draft.candidate(checkNotNull(page1.choose(0))))
        assertFalse(draft.candidate(checkNotNull(page2.copy(field = 8).choose(0))))
        assertTrue(draft.candidate(checkNotNull(page2.choose(0))))
        assertEquals("泥", draft.text)
        assertTrue(draft.seed!!.preservePrefix)
        draft.type("tu")
        val next = draft.seed!!
        assertEquals("tu", next.spelling)
        assertEquals("泥", next.workspace!!.before)
        assertNull(next.workspace!!.fullFor)
        assertFalse(next.preservePrefix)
        assertTrue(draft.adopt(next, "土"))
        assertEquals("泥土", draft.text)
        val literal = draft.seed!!
        assertEquals(draft.text, literal.spelling)
        assertEquals("", literal.workspace!!.before)
        assertFalse(draft.adopt(literal, "改写之前的内容"))
        assertTrue(draft.adopt(literal, "泥土的气息"))
        assertEquals("泥土的气息", draft.text)
        assertTrue(draft.undo())
        assertEquals("泥土", draft.text)
        assertFalse(draft.adopt(literal, "泥土的新分支"))
        assertTrue(draft.undo())
        assertEquals("泥tu", draft.text)
        assertTrue(draft.undo())
        assertEquals("泥", draft.text)
        assertTrue(draft.undo())
        assertFalse(draft.dirty)
        assertEquals("ni", draft.text)
    }

    @Test fun untrustedSeedsStayLocalUntilRemovedAndUndoRestoresTheBoundary() {
        val draft = draft("note", local = true, en = true)
        draft.type("hello")
        assertNull(draft.seed)
        draft.finishSegment(true)
        draft.type("hello")
        assertNull(draft.seed)
        while (draft.text.isNotEmpty()) draft.backspace()
        draft.type("safe")
        assertEquals("safe", draft.seed!!.spelling)
        draft.undo()
        draft.undo()
        assertEquals("notehello\nhello", draft.text)
        assertNull(draft.seed)
    }

    @Test fun longTextSendsOnlyACompleteTailAndCannotDiscardAnOlderPrefix() {
        val first = "first line"
        val draft = draft(first, en = true)
        draft.finishSegment(true)
        assertNull(draft.seed)
        draft.type("one")
        assertEquals("one", draft.seed!!.spelling)
        val tail = "word".repeat(63)
        draft.type("🦊".repeat(5) + tail)
        val slice = draft.seed!!
        assertEquals("🦊".repeat(4) + tail, slice.spelling)
        assertEquals(256, slice.spelling.codePointCount(0, slice.spelling.length))
        val current = draft.text
        assertFalse(draft.adopt(slice, "replaced"))
        assertTrue(draft.adopt(slice, slice.spelling + " more"))
        assertEquals("$current more", draft.text)
        assertTrue(draft.undo())
        assertEquals(current, draft.text)
        draft.type("@")
        draft.type(tail + tail)
        assertNull(draft.seed)
    }

    @Test fun editsUndoAndLanguageSwitchInvalidateEvenIdenticalRequests() {
        val draft = draft()
        draft.type("a")
        draft.type("b")
        val seed = draft.seed!!
        draft.backspace()
        draft.undo()
        assertEquals(seed.spelling, draft.seed!!.spelling)
        assertFalse(draft.adopt(seed, "阿"))
        val restored = draft.seed!!
        draft.switchLanguage(SuzakuInputLanguage.JAPANESE)
        assertFalse(draft.adopt(restored, "阿"))
        assertEquals("ja", draft.seed!!.language)
        draft.undo()
        assertFalse(draft.canUndo)
        assertFalse(draft.canInsert)
        assertNull(draft.seed)
    }

    @Test fun capacityIncludesTheHiddenPrefixAndUsesUnicodeScalars() {
        val draft = draft(en = true)
        draft.type("🌲".repeat(4094) + "a")
        val seed = draft.seed!!
        assertEquals(257, seed.capacity)
        assertFalse(draft.adopt(seed, seed.spelling + "bc"))
        assertFalse(draft.full)
        draft.selectScope(1L)
        val whole = checkNotNull(draft.seed)
        assertEquals(4095, whole.excerptSize)
        assertTrue(draft.adopt(whole, whole.spelling + "b"))
        assertTrue(draft.full)
        assertNull(draft.seed)
        assertFalse(draft.type("c"))
        assertTrue(draft.backspace())
        assertFalse(draft.full)
        assertNotNull(draft.seed)
    }

    @Test fun scopeIsLocalToTheDraftAndNeverMakesItsEarlierParagraphEditable() {
        val draft = draft(en = true)
        val paragraph = "🦊".repeat(300)
        draft.type(paragraph)
        draft.finishSegment(true)
        draft.type("more")
        val recent = draft.seed!!
        assertEquals("more", recent.spelling)
        assertEquals("🦊".repeat(251) + "\n", recent.workspace!!.before)
        assertEquals(256, recent.excerptSize)
        draft.selectScope(42L)
        val full = draft.seed!!
        assertEquals(42L, full.workspace!!.fullFor)
        assertEquals(paragraph + "\n", full.workspace!!.before)
        assertEquals(305, full.excerptSize)
        assertFalse(draft.adopt(recent, "more lost"))
        assertTrue(draft.adopt(full, "more here"))
        assertEquals(paragraph + "\nmore here", draft.text)
        draft.clear()
        assertNull(draft.fullFor)
        draft.undo()
        assertEquals(256, draft.seed!!.excerptSize)
        assertNull(draft.seed!!.workspace!!.fullFor)
        draft.rebind(10L)
        assertEquals(10L, draft.seed!!.field)
        assertFalse(draft.adopt(full, "more stale"))
    }

    @Test fun theSelectedBranchRetainsOnlyItsOwnContextAcrossTheUnicodeCut() {
        val draft = draft()
        val paragraph = "前".repeat(400)
        draft.type(paragraph)
        draft.finishSegment(false)
        draft.type("shijian")
        val request = draft.seed!!
        assertEquals("前".repeat(249), request.workspace!!.before)
        assertEquals("shijian", request.spelling)
        assertTrue(request.workspace!!.branch("事件", "事件").before.endsWith("前"))
        val choice = "时间" + "🦊".repeat(255) + "到了"
        val part = SmartRounds.contextTail(choice, choice.codePointCount(0, choice.length))
        assertEquals("", request.workspace!!.branch(choice, part).before)
        draft.selectScope(2L)
        val branch = draft.seed!!.workspace!!.branch(choice, part)
        assertEquals(paragraph + choice, branch.before + part)
        assertEquals(2L, branch.fullFor)
        assertFalse(branch.before.contains("shijian"))
        assertFalse(branch.before.contains("事件"))
        assertTrue(branch.allows(part))
        assertFalse(branch.branch("note@", "note@").allows("note@"))
    }

    @Test fun anUnverifiedImportAndADeletedIdentifierCannotLeakThroughFullContextOrUndo() {
        val draft = draft("previous", local = true, en = true)
        draft.selectScope(2L)
        draft.finishSegment(true)
        draft.type("notes")
        assertNull(draft.seed)
        draft.clear()
        draft.type("example@")
        draft.finishSegment(true)
        draft.type("safe")
        draft.selectScope(2L)
        assertNull(draft.seed)
        draft.clear()
        draft.type("new")
        assertEquals("", draft.seed!!.workspace!!.before)
        assertNull(draft.fullFor)
        draft.undo()
        draft.undo()
        assertNull(draft.seed)
    }
}
