package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuEditorCallbacksTest {
    private data class Connection(val name: String)

    @Test
    fun onlyRefusedActionsInTheSameFieldFallBackToText() {
        val field = Connection("input")
        val editor = SuzakuEditorCallbacks { field }
        var writes = 0
        assertTrue(editor.dispatch({ true }, { error("accepted action was repeated") }))
        assertTrue(editor.dispatch({ false }, {
            assertSame(field, it)
            writes++
        }))
        assertEquals(1, writes)
    }

    @Test
    fun synchronousRestartWithReusedConnectionInvalidatesTheFallback() {
        val field = Connection("input")
        val editor = SuzakuEditorCallbacks { field }
        val before = editor.generation
        assertFalse(editor.dispatch({
            editor.invalidate()
            false
        }, { error("newline leaked across restart") }))
        assertFalse(editor.owns(before, field))
        assertTrue(editor.owns(editor.generation, field))
    }

    @Test
    fun equalLookingConnectionsCannotShareCallbacks() {
        var current = Connection("input")
        val editor = SuzakuEditorCallbacks { current }
        assertFalse(editor.dispatch({
            current = it.copy()
            false
        }, { error("completion leaked to another connection") }))
    }

    @Test
    fun changedFieldDuringDeliveryKeepsItsOwnCompletionList() {
        var current: Connection? = Connection("input")
        val editor = SuzakuEditorCallbacks { current }
        assertFalse(editor.dispatch({ false }, { current = null }))
        assertFalse(editor.dispatch({ error("missing editor") }, { error("missing editor") }))
        current = Connection("new field")
        assertFalse(editor.dispatch({
            editor.invalidate()
            true
        }, { error("accepted action was repeated") }))
    }
}
