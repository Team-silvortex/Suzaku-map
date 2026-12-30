package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class InlineDraftTest {
    private val lookup = { _: String, spelling: String, page: Int ->
        arrayOf(spelling, "0", page.toString(), "2", if (page == 0) "你" else "泥")
    }
    private fun chat() = SuzakuChat(SuzakuLanguagePair(), false, lookup, { null }, { error("unexpected request") })
    private fun write() = WritingDraft(7L, SuzakuLanguagePair(), false, "", false, lookup = lookup)

    private fun InlineDraft.tap(action: SuzakuSoftKeyAction, text: String = "", multiline: Boolean = false) {
        val key = SuzakuSoftKey(text, action, text)
        assertEquals(InlineDraft.AfterKey.REDRAW, press(key, multiline))
    }

    @Test fun layoutEditsAndSwitchesAreLocalToEachSurface() {
        val drafts = listOf<InlineDraft>(chat(), write())
        for (draft in drafts) {
            draft.tap(SuzakuSoftKeyAction.SHIFT)
            val letter = draft.keyboard.rows().flatten().first { it.value == "A" }
            assertEquals(InlineDraft.AfterKey.REDRAW, draft.press(letter, false))
            assertEquals(SuzakuShiftState.OFF, draft.keyboard.shift)
            draft.tap(SuzakuSoftKeyAction.SPACE)
            draft.tap(SuzakuSoftKeyAction.COMMIT_LITERAL, "🧑‍💻")
            assertEquals("A 🧑‍💻", draft.text)
            draft.tap(SuzakuSoftKeyAction.BACKSPACE)
            assertEquals("A ", draft.text)
            val switch = SuzakuSoftKey("", SuzakuSoftKeyAction.SWITCH_INPUT_METHOD)
            assertEquals(InlineDraft.AfterKey.SWITCH_INPUT_METHOD, draft.press(switch, true))
            assertEquals("A ", draft.text)
            draft.tap(SuzakuSoftKeyAction.SHOW_NUMBERS)
            assertEquals(SuzakuKeyboardLayout.NUMBERS, draft.keyboard.layout)
        }
    }

    @Test fun enterFinalizesTheReadingAndOnlyMultilineWritingAddsANewline() {
        for (multiline in listOf(false, true)) {
            for (draft in listOf<InlineDraft>(chat(), write())) {
                draft.tap(SuzakuSoftKeyAction.INSERT, "hello")
                assertEquals("hello", draft.snapshot.displayText)
                draft.tap(SuzakuSoftKeyAction.ENTER, multiline = multiline)
                assertEquals("", draft.snapshot.displayText)
                assertEquals(if (multiline && draft is WritingDraft) "hello\n" else "hello", draft.text)
                if (draft is SuzakuChat) {
                    assertEquals(0L, draft.pending)
                    assertNull(draft.plan)
                }
            }
        }
    }

    @Test fun aRejectedEditOrEmptyBackspaceStillBelongsToTheDraft() {
        for (draft in listOf<InlineDraft>(chat(), write())) {
            draft.tap(SuzakuSoftKeyAction.BACKSPACE)
            val value = "x".repeat(if (draft is WritingDraft) 4096 else 1024)
            assertTrue(draft.type(value))
            draft.tap(SuzakuSoftKeyAction.INSERT, "a")
            assertEquals(value, draft.text)
            when (draft) {
                is WritingDraft -> assertTrue(draft.overflow)
                is SuzakuChat -> assertEquals(R.string.assistant_limit, draft.notice)
            }
        }
    }

    @Test fun aMissingOrInconsistentNextPageKeepsTheVisibleChoiceUsableOnBothSurfaces() {
        val failures = listOf(
            null,
            arrayOf("ni", "0", "1"),
            arrayOf("hao", "0", "1", "2", "好"),
            arrayOf("ni", "0", "0", "2", "泥"),
            arrayOf("ni", "0", "1", "3", "泥"),
        )
        for (reply in failures) {
            val read = { language: String, spelling: String, page: Int ->
                if (page == 0) lookup(language, spelling, page) else reply
            }
            val pair = SuzakuLanguagePair(SuzakuInputLanguage.CHINESE)
            val drafts = listOf<InlineDraft>(
                SuzakuChat(pair, false, read, { null }, {}),
                WritingDraft(7, pair, false, "", false, lookup = read),
            )
            for (draft in drafts) {
                assertTrue(draft.type("ni"))
                val original = draft.snapshot
                val page = CandidateRenderState.present(original, 7, draft.language.code, false, true, null)
                assertFalse(draft.candidate(checkNotNull(page.turnPage(1))))
                assertSame(original, draft.snapshot)
                assertEquals("ni", draft.text)
                assertTrue(draft.candidate(checkNotNull(page.choose(0))))
                assertEquals("你", draft.text)
            }
        }
    }

    @Test fun aNewReadingWithoutResultsMustRetireThePreviousPage() {
        val read = { language: String, spelling: String, page: Int ->
            if (spelling == "ni") lookup(language, spelling, page) else null
        }
        val pair = SuzakuLanguagePair(SuzakuInputLanguage.CHINESE)
        for (draft in listOf<InlineDraft>(SuzakuChat(pair, false, read, { null }, {}),
            WritingDraft(7, pair, false, "", false, lookup = read))) {
            draft.type("ni")
            val original = CandidateRenderState.present(draft.snapshot, 7, draft.language.code, false, true, null)
            draft.type("x")
            assertTrue(draft.snapshot.candidateLabels.isEmpty())
            assertFalse(draft.candidate(checkNotNull(original.choose(0))))
            assertEquals("nix", draft.text)
        }
    }

    @Test fun aLanguageChangeRetiresTheOldPageEvenWhenItsLabelsMatch() {
        for (draft in listOf<InlineDraft>(chat(), write())) {
            fun page() = CandidateRenderState.present(draft.snapshot, 7, draft.language.code, false, true, null)
            draft.tap(SuzakuSoftKeyAction.INSERT, "ni")
            val old = page()
            draft.switchLanguage(SuzakuInputLanguage.CHINESE)
            assertEquals(old.labels, page().labels)
            assertFalse(draft.candidate(checkNotNull(old.choose(0))))
            assertTrue(draft.candidate(checkNotNull(page().turnPage(1))))
            assertTrue(draft.candidate(checkNotNull(page().choose(0))))
            assertEquals("泥", draft.text)
        }
    }
}
