package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuClipboardPolicyTest {
    @Test
    fun pasteComparesTheWholeClipEvenWithATiedTimeAndPreview() {
        val prefix = "x".repeat(2047)
        val current = ClipboardStamp(37, false, prefix + "👋")
        assertTrue(current.matches(ClipboardStamp(37, false, StringBuilder(prefix + "👋"))))
        assertFalse(current.matches(ClipboardStamp(37, false, prefix + "👏")))
        assertFalse(current.matches(ClipboardStamp(38, false, prefix + "👋")))
        assertFalse(current.matches(ClipboardStamp(37, true, prefix + "👋")))
        assertFalse(current.matches(null))
        assertFalse(ClipboardStamp(0, false, "\uD801").matches(ClipboardStamp(0, false, "\uD802")))
        assertFalse(ClipboardStamp(0, false, "a b").matches(ClipboardStamp(0, false, "a\nb")))
        val suffix = "z".repeat(100)
        assertFalse(ClipboardStamp(0, false, prefix + "one" + suffix)
            .matches(ClipboardStamp(0, false, prefix + "two" + suffix)))
    }

    @Test
    fun secureEditorsBlockClipboardWithoutExposingPreview() {
        val snapshot = SuzakuClipboardPolicy.inspect(
            text = "secret",
            secureInput = true,
        )

        assertEquals(SuzakuClipboardAvailability.BLOCKED, snapshot.availability)
        assertFalse(snapshot.canPaste)
        assertNull(snapshot.preview)
    }

    @Test
    fun emptyClipboardCannotBePasted() {
        val snapshot = SuzakuClipboardPolicy.inspect(text = null, secureInput = false)

        assertEquals(SuzakuClipboardAvailability.EMPTY, snapshot.availability)
        assertFalse(snapshot.canPaste)
        assertNull(snapshot.preview)
    }

    @Test
    fun ordinaryTextGetsCompactPreviewAndRemainsPasteable() {
        val snapshot = SuzakuClipboardPolicy.inspect(
            text = "  hello\n\tSuzaku  ",
            secureInput = false,
        )

        assertEquals(SuzakuClipboardAvailability.READY, snapshot.availability)
        assertTrue(snapshot.canPaste)
        assertEquals("hello Suzaku", snapshot.preview)
    }

    @Test
    fun sensitiveClipboardCanBePastedButNeverPreviewed() {
        val snapshot = SuzakuClipboardPolicy.inspect(
            text = "one-time code 123456",
            secureInput = false,
            sensitiveContent = true,
        )

        assertEquals(SuzakuClipboardAvailability.SENSITIVE, snapshot.availability)
        assertTrue(snapshot.canPaste)
        assertNull(snapshot.preview)
    }

    @Test
    fun sensitiveClipboardCanBeInspectedWithoutMaterializingItsText() {
        val snapshot = SuzakuClipboardPolicy.inspect(
            text = null,
            secureInput = false,
            sensitiveContent = true,
            contentAvailable = true,
        )

        assertEquals(SuzakuClipboardAvailability.SENSITIVE, snapshot.availability)
        assertTrue(snapshot.canPaste)
        assertNull(snapshot.preview)
    }

    @Test
    fun previewTruncationDoesNotSplitUnicodeCodePoints() {
        val snapshot = SuzakuClipboardPolicy.inspect(
            text = "😀😀😀😀",
            secureInput = false,
            previewCodePointLimit = 3,
        )

        assertEquals("😀😀😀…", snapshot.preview)
    }

    @Test
    fun thePreviewShowsDifferentEndingsOfSimilarCopies() {
        val start = "😀".repeat(80)
        val one = SuzakuClipboardPolicy.inspect(start + "one", false)
        val two = SuzakuClipboardPolicy.inspect(start + "two", false)
        val first = "😀".repeat(60) + "…" + "😀".repeat(17)
        assertEquals(first + "one", one.preview)
        assertEquals(first + "two", two.preview)
    }

    @Test
    fun bothEndsOfAPreviewRespectJoinedEmojiAndFlags() {
        val snapshot = SuzakuClipboardPolicy.inspect(
            "aaaaa👩🏽‍💻middle🇯🇵z", secureInput = false, previewCodePointLimit = 8,
        )
        assertEquals("aaaaa…z", snapshot.preview)
    }

    @Test
    fun whitespaceOnlyClipboardStaysPasteableWithoutFakePreview() {
        val snapshot = SuzakuClipboardPolicy.inspect(
            text = " \n\t ",
            secureInput = false,
        )

        assertEquals(SuzakuClipboardAvailability.READY, snapshot.availability)
        assertTrue(snapshot.canPaste)
        assertNull(snapshot.preview)
    }
}
