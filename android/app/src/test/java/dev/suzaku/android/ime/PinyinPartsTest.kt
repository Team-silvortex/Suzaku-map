package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class PinyinPartsTest {
    private val input = "Ming Tian  Xia'wu Qu"
    private val answer = "明天下午去"
    private val segments = PinyinParts.derive(input, answer, "") { _, _ ->
        arrayOf("明天", "Xia'wu Qu", "明天下午", "Qu")
    }

    @Test fun readingOffsetsBelongToOneConversionAndAreNeverModelSlots() {
        val page = SmartChoices(SmartDraft(1, "zh", input), listOf(answer, "明天就去", "明天下午取"))
        val buttons = SmartChoiceLayout.buttons(page, segments)
        assertEquals(listOf(answer, "明天", "明天下午", "明天就去", "明天下午取"), buttons.map { it.label })
        assertEquals(listOf(0, 1, 2), buttons.filter { it.step == null }.map { it.rank })
        assertEquals(listOf(0, 1, 2), page.item.slots)
        assertEquals("明天Xia'wu Qu", buttons[1].step?.spelling)
        assertEquals("明天下午Qu", buttons[2].step?.spelling)
        val next = PinyinParts.derive("明天Xia'wu Qu", answer, "明天") { reading, output ->
            assertEquals("Xia'wu Qu", reading)
            assertEquals("下午去", output)
            arrayOf("下午", "Qu")
        }
        assertEquals("明天下午Qu", next.steps.single().spelling)
        assertEquals("下午去", next.visible(answer))
        assertEquals("今天去", next.visible("今天去"))
    }

    @Test fun missingOrInconsistentOffsetsLeaveOnlyTheOriginalChoices() {
        for (bad in listOf(
            null, emptyArray(), arrayOf("明天"), arrayOf("明天", "qu"), arrayOf("明天", input),
            arrayOf("明天", ""), arrayOf("明天", "Qu", "明天下午", "Qu"), arrayOf("今天", "Qu"),
            arrayOf("明天", "Xia'wu Qu", "明", "Qu"), arrayOf(answer, "Qu"),
            arrayOf("明", "Tian  Xia'wu Qu", "明天", "Xia'wu Qu", "明天下午", "Qu"),
        )) {
            assertTrue(PinyinParts.derive(input, answer, "") { _, _ -> bad }.steps.isEmpty())
        }
        assertSame(PinyinParts.NONE, PinyinParts.derive(input, answer, "昨晚") { _, _ -> error("mismatched draft") })
        assertTrue(PinyinParts.derive("nihao", "你好", "") { _, _ -> error("short word") }.steps.isEmpty())
    }

    @Test fun undoIsBoundToTheCurrentFieldSourceAndUneditedSpelling() {
        val first = segments.steps.first()
        val selected = PinyinDraft.EMPTY.accept(3, input, first, null)
        val back = checkNotNull(selected.reversal(3, first.spelling, false))
        assertEquals(input, back.before)
        assertSame(PinyinDraft.EMPTY, back.prior)
        assertNull(selected.reversal(4, first.spelling, false))
        assertNull(selected.reversal(3, first.spelling, true))
        assertNull(selected.reversal(3, first.spelling + "n", false))
        val edited = selected.edited(first.spelling, first.spelling + "n")
        assertEquals("明天", edited.confirmed)
        assertNull(edited.edited(first.spelling + "n", first.spelling).reversal(3, first.spelling, false))
        assertSame(PinyinDraft.EMPTY, edited.edited(null, "明天"))
        assertSame(PinyinDraft.EMPTY, edited.edited(first.spelling, "明"))
    }

    @Test fun aVerifiedReturnRebindsEachStepWithoutRestoringAutomaticDispatch() {
        fun mark(text: String, confirmed: String) = SmartKeyboard.Bookmark(
            4, 2, SmartDraft(5, "zh", text, confirmed = confirmed),
            SmartCompletions.Preview(listOf(answer), false),
        )
        val first = segments.steps.first()
        val second = PinyinStep("下午", "明天下午", "Qu")
        val selected = PinyinDraft.EMPTY.accept(5, input, first, mark(input, ""))
            .accept(5, first.spelling, second, mark(first.spelling, "明天"))
        val returned = selected.forVerifiedReturn(7, second.spelling) { true }
        assertNull(returned.reversal(5, second.spelling, true))
        assertNull(returned.reversal(7, second.spelling, false))
        val last = checkNotNull(returned.reversal(7, second.spelling, true))
        val prior = checkNotNull(last.prior.reversal(7, last.before, true))
        assertEquals("明天", last.answer?.draft?.confirmed)
        assertEquals("", prior.answer?.draft?.confirmed)
        for (undo in listOf(last, prior)) {
            val cached = checkNotNull(undo.answer)
            assertEquals(7L, cached.draft.field)
            assertEquals(undo.before, cached.draft.spelling)
            assertTrue(cached.preview.manual)
            assertEquals(listOf(answer), cached.preview.labels)
        }
        val changed = selected.forVerifiedReturn(7, second.spelling) { false }
        assertEquals("明天下午", changed.confirmed)
        assertNull(changed.undo)
        assertNull(selected.forVerifiedReturn(7, second.spelling + "n") { true }.undo)
        assertSame(PinyinDraft.EMPTY, selected.forVerifiedReturn(7, "tomorrow") { true })
    }

    @Test fun aLocalLiteralPageCanAskForCompleteWordsButNeverTurnThemIntoModelResults() {
        val reading = "mingtianxiawuq"
        val parts = PinyinParts.derive(reading, null, "") { raw, full ->
            assertEquals(reading, raw)
            assertNull(full)
            arrayOf("明天", "xiawuq", "明天下午", "q")
        }
        assertEquals(listOf("明天xiawuq", "明天下午q"), parts.steps.map { it.spelling })
        for (word in listOf("a", "xq", "民🙏", "明天!")) {
            assertTrue(PinyinParts.derive(reading, null, "") { _, _ -> arrayOf(word, "q") }.steps.isEmpty())
        }
        val pure = SmartChoices(SmartDraft(4, "zh", reading), listOf("See you", "明天。"))
        assertEquals(pure.labels, pure.buttons.map { it.label })
        assertTrue(pure.buttons.all { it.step == null })
    }
}
