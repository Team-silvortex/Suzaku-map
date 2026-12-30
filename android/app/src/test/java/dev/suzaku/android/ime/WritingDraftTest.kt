package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class WritingDraftTest {
    private fun draft(
        original: String = "", local: Boolean = false, en: Boolean = false, confirmed: String = "",
    ) = WritingDraft(
        7L, if (en) SuzakuLanguagePair() else SuzakuLanguagePair(SuzakuInputLanguage.CHINESE),
        false, original, !local, confirmed,
    ) { language, reading, page ->
        if (reading == "ni" && language == "zh") arrayOf(reading, "0", page.toString(), "2", if (page == 0) "你" else "泥")
        else null
    }

    private fun page(draft: WritingDraft) = CandidateRenderState.present(
        draft.snapshot, draft.field, draft.language.code, secure = false,
        compositionEnabled = true, editorLabels = null,
    )

    @Test fun anEditAndItsUndoRetireTheDisplayedDraftEvenWithoutAModelSeed() {
        val draft = draft("local", local = true, en = true)
        val before = draft.revision
        assertNull(draft.seed)
        assertTrue(draft.type("x"))
        val after = draft.revision
        assertTrue(after > before)
        assertTrue(draft.undo())
        assertEquals("local", draft.text)
        assertNull(draft.seed)
        assertTrue(draft.revision > after)
    }

    @Test fun checkingAnUnreportedWriteKeepsOnlyTheAuthorsWorkAndRetiresEveryRequest() {
        val draft = draft("ni")
        assertTrue(draft.type("hao"))
        assertFalse(draft.checkBeforeWritingAgain)
        draft.selectScope(20L)
        val old = checkNotNull(draft.seed)
        draft.awaitWriteReport()
        assertTrue(draft.checkBeforeWritingAgain)
        assertNull(draft.fullFor)
        assertEquals("nihao", draft.text)
        val recent = checkNotNull(draft.seed)
        assertNotSame(old, recent)
        draft.awaitWriteReport()
        assertNotSame(recent, draft.seed)
        assertTrue(draft.undo())
        assertEquals("ni", draft.text)
        assertNull(draft.fullFor)
    }

    @Test fun returningWithOnlyALanguageChoiceRetainsNoTextOrContext() {
        val quick = SuzakuLanguagePair()
        val draft = draft("hi", en = true)
        assertNull(WritingReturn.capture(draft, quick, null))
        draft.switchLanguage(SuzakuInputLanguage.CHINESE)
        draft.selectScope(42L)
        draft.type("a")
        draft.backspace()
        assertTrue(draft.canUndo)
        val pending = SmartKeyboard.Bookmark(2, 1, draft.seed!!, SmartCompletions.Preview(null, true))
        val saved = checkNotNull(WritingReturn.capture(draft, quick, pending))
        assertEquals(7L, saved.field)
        assertEquals(quick.select(SuzakuInputLanguage.CHINESE), saved.languages)
        assertNull(saved.draft)
        assertNull(saved.preview)
        val rotated = saved.rebound(8L)
        assertEquals(8L, rotated.field)
        assertEquals(saved.languages, rotated.languages)
        assertNull(rotated.draft)
        assertNull(rotated.preview)
    }

    @Test fun returningWithAnEmptyLocalDraftKeepsOnlyTheRecentLanguagePair() {
        val quick = SuzakuLanguagePair()
        val draft = draft("hi", local = true, en = true)
        draft.switchLanguage(SuzakuInputLanguage.JAPANESE)
        draft.clear()
        draft.switchLanguage(SuzakuInputLanguage.ENGLISH)
        val saved = checkNotNull(WritingReturn.capture(draft, quick, null))
        assertEquals(quick.current, saved.languages.current)
        assertEquals(SuzakuInputLanguage.JAPANESE, saved.languages.previous)
        assertNull(saved.draft)
        assertNull(saved.preview)
    }

    @Test fun returningWithAnAnswerRequiresItsExactSeedAndRebindingRetiresThePreview() {
        val draft = draft("hi", en = true)
        val quick = draft.languages
        val mark = SmartKeyboard.Bookmark(2, 1, draft.seed!!, SmartCompletions.Preview(listOf("hi there"), true))
        val saved = checkNotNull(WritingReturn.capture(draft, quick, mark))
        assertSame(draft, saved.draft)
        assertSame(mark, saved.preview)
        val rotated = saved.rebound(9L)
        assertSame(draft, rotated.draft)
        assertEquals(9L, draft.seed!!.field)
        assertNull(rotated.preview)
        assertNull(WritingReturn.capture(draft, quick, mark))
        draft.type("!")
        val edited = checkNotNull(WritingReturn.capture(draft, quick, mark))
        assertSame(draft, edited.draft)
        assertNull(edited.preview)
    }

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

    @Test fun onlyTheChosenPartSurvivesAWorkspaceConversionAndItsUndo() {
        val input = "明天ni"
        val draft = draft(input, confirmed = "明天")
        val before = checkNotNull(draft.seed)
        assertEquals("ni", before.spelling)
        assertEquals("明天", before.workspace!!.before)
        assertNull(before.delayMs())
        assertTrue(draft.adopt(before, "泥"))
        assertEquals("明天泥", draft.text)
        assertTrue(draft.undo())
        assertEquals(input, draft.text)
        assertFalse(draft.dirty)
        assertFalse(draft.adopt(before, "迟到"))
        assertTrue(draft.candidate(checkNotNull(page(draft).choose(0))))
        assertEquals("明天你", draft.text)
        assertEquals(input, draft(input).seed!!.spelling)
        assertEquals(input, draft(input, confirmed = "今天").seed!!.spelling)
    }

    @Test fun aChosenPartCannotGrantAccessToAnImportedLocalDraft() {
        val draft = draft("明天ni", local = true, confirmed = "明天")
        assertNull(draft.seed)
        assertTrue(draft.candidate(checkNotNull(page(draft).choose(0))))
        assertEquals("明天你", draft.text)
        assertNull(draft.seed)
        assertTrue(draft.undo())
        assertNull(draft.seed)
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

    @Test fun theFinalReadingConvertsAtTheScalarLimitWithoutSharingAnExtraCharacter() {
        val draft = draft()
        val hidden = "早".repeat(3839) + "🌲"
        val visible = "🦊" + "晚".repeat(253)
        assertTrue(draft.type(hidden + visible))
        assertTrue(draft.finishSegment(false))
        assertTrue(draft.type("ni"))
        assertEquals(0, draft.remaining)
        assertFalse(draft.type("x"))
        val near = checkNotNull(draft.seed)
        assertEquals(256, near.excerptSize)
        assertEquals(visible, near.workspace!!.before)
        assertEquals("ni", near.spelling)
        assertNull(near.delayMs())
        draft.selectScope(41L)
        val full = checkNotNull(draft.seed)
        assertEquals(4096, full.excerptSize)
        assertEquals(hidden + visible, full.workspace!!.before)
        assertNull(full.delayMs())
        assertFalse(draft.adopt(near, "你"))
        assertFalse(draft.adopt(full, "你们好"))
        assertEquals(hidden + visible + "ni", draft.text)
        draft.selectScope(null)
        val back = checkNotNull(draft.seed)
        assertEquals(visible, back.workspace!!.before)
        assertFalse(draft.adopt(full, "你"))
        assertTrue(draft.adopt(back, "你"))
        assertEquals(1, draft.remaining)
        assertEquals(hidden + visible + "你", draft.text)
        assertTrue(draft.undo())
        assertEquals(hidden + visible + "ni", draft.text)
        assertNull(draft.fullFor)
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
