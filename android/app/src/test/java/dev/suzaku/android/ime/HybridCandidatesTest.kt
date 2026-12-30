package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class HybridCandidatesTest {
    private val page = CandidateRenderState(
        CandidateRenderMode.NATIVE, 7, "zh", listOf("你好", "拟好", "你号"), "nihao",
        selectedIndex = 0, page = 0, pages = 2,
    )
    private val model = SmartChoices(SmartDraft(7, "zh", "nihao"), listOf("拟好", "你好"))

    @Test fun extensionShowsNewWordsOrTheLastWordBeingCompletedButKeepsTheWholeAnswer() {
        fun preview(seed: String, answer: String): String {
            val source = SmartChoices(SmartDraft(7, "en", seed), listOf(answer))
            return HybridCandidates.preview(source).also {
                assertEquals(answer, source.labels.single())
                assertEquals(answer, ExpandedChoice.smart(source).single().label)
            }
        }
        assertEquals("the file tomorrow", preview("could you send", "could you send the file tomorrow"))
        assertEquals("send the file", preview("could you se", "could you send the file"))
        assertEquals("tomorrow", preview("we can meet ", "we can meet tomorrow"))
        assertEquals("meeting tomorrow", preview("mee", "meeting tomorrow"))
        assertEquals("拟好", HybridCandidates.preview(model))
    }

    @Test fun firstGridRowOffersTwoLocalAlternativesBeforeTheRestOfTheCloudRanks() {
        val choices = SmartChoices(model.draft, listOf("你好", "你豪", "你好啊"))
        val first = HybridCandidates.expanded(ExpandedChoice.local(page), choices)
        assertEquals(listOf("你好", "拟好", "你号", "你豪", "你好啊"), first.map { it.label })
        assertSame(page, first[1].source)
        assertEquals(1, first[1].slot)
        assertSame(choices, first[3].source)
        assertEquals(1, first[3].slot)
        val raw = page.copy(labels = listOf(page.spelling))
        val grid = HybridCandidates.expanded(ExpandedChoice.local(raw), choices)
        assertEquals(choices.labels + page.spelling, grid.map { it.label })
    }

    @Test fun onlyTheDisplayedModelLeadIsRemovedFromTheLocalStrip() {
        assertSame(page.items, HybridCandidates.beside(page, null))
        val row = HybridCandidates.beside(page, model)
        assertEquals(listOf("你好", "你号"), row.map { it.label })
        assertEquals(listOf(0, 2), row.flatMap { it.slots })
        assertEquals("你号", page.choose(row[1].slots.single())?.text)
        assertEquals(listOf("你好", "拟好", "你号"), page.labels)
    }

    @Test fun onlyADirectContinuationOfTheFoldedWordCanLoseItsRepeatedCaption() {
        fun checkStem(stem: String, expected: Boolean) {
            val word = "我读到这一页了"
            val labels = listOf(word, stem + "我先做个记号。", stem + "明天再看。")
            val local = page.copy(labels = labels, spelling = "wodudaozheyiyele")
            val lead = SmartChoices(SmartDraft(local.field, "zh", local.spelling), listOf(word))
            assertFalse(HybridCandidates.continuesLead(local, local.items.first()))
            val group = HybridCandidates.beside(local, lead).single()
            assertEquals(stem, group.label)
            assertEquals(expected, HybridCandidates.continuesLead(local, group))
            assertEquals(labels.drop(1), group.slots.map { local.choose(it)?.text })
        }
        checkStem("我读到这一页了，", true)
        checkStem("我读到这一页了, ", true)
        checkStem("我读到这一页了", true)
        checkStem("我读到这一页了？", false)
        checkStem("我读到这一页了以后，", false)
        checkStem("我写到这一页了，", false)
    }

    @Test fun aSwitchedLanguageCanMatchTheLiteralPrefixButCannotOfferPinyinSteps() {
        val draft = SmartDraft(7, "ja", "明天iku", confirmed = "明天")
        val answer = SmartChoices(draft, listOf("明天行く"))
        for (labels in listOf(emptyList(), listOf("明天行く"))) {
            val state = CandidateRenderState.present(SuzakuImeRenderSnapshot(draft.spelling, 0, labels),
                7, "ja", secure = false, compositionEnabled = true, editorLabels = null, confirmed = "明天")
            assertTrue(HybridCandidates.matches(state, answer))
            assertSame(PinyinParts.NONE, state.parts)
            assertFalse(HybridCandidates.matches(state.copy(confirmed = null), answer))
            assertFalse(HybridCandidates.matches(state.copy(confirmed = "明"), answer))
        }
    }

    @Test fun matchingWordsInAnotherFieldLanguageOrRevisionCannotChangeTheStrip() {
        for (other in listOf(page.copy(field = 8), page.copy(language = "ja"), page.copy(spelling = "nihoa"),
                page.copy(confirmed = "你"), page.copy(mode = CandidateRenderMode.EDITOR_COMPLETIONS))) {
            assertFalse(HybridCandidates.matches(other, model))
            assertSame(other.items, HybridCandidates.beside(other, model))
        }
        val continuation = SmartChoices(SmartDraft(7, "zh", "nihao", preservePrefix = true), listOf("拟好"))
        assertEquals(page.items, HybridCandidates.beside(page, continuation))
    }

    @Test fun gridUnifiesIdenticalWritesButRetainsEditsAndOriginalSecondPageSlots() {
        val second = page.copy(page = 1, labels = listOf("你好", "你好吗"))
        val step = PinyinStep("你好", "你好", "ma")
        val segment = ExpandedChoice(page, "你好", -1, false, step)
        val local = ExpandedChoice.local(page) + listOf(segment, segment) + ExpandedChoice.local(second)
        val all = HybridCandidates.expanded(local, model)
        assertEquals(listOf("拟好", "你好", "你号", "你好", "你好吗"), all.map { it.label })
        assertSame(model, all[0].source)
        assertSame(page, all[2].source)
        assertSame(step, all[3].step)
        assertSame(second, all.last().source)
        assertEquals(1, all.last().slot)
        assertSame(local, HybridCandidates.expanded(local, null))
    }
}
