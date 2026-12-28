package dev.suzaku.android.ime

import android.app.Activity
import android.graphics.Rect
import android.os.Bundle
import android.text.InputType
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputConnectionWrapper
import android.view.inputmethod.InputContentInfo
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView

/** Private editors used only by the debug IME instrumentation. */
class ImeTestActivity : Activity() {
    private lateinit var viewport: FrameLayout
    val hasEditorViewport get() = viewport.height > viewport.paddingTop + viewport.paddingBottom &&
        viewport.width > viewport.paddingLeft + viewport.paddingRight
    var deferredLayouts = 0
        private set

    val first by lazy {
        editor(InputType.TYPE_CLASS_TEXT).apply { imeOptions = EditorInfo.IME_ACTION_DONE }
    }
    val second by lazy { editor(InputType.TYPE_CLASS_TEXT) }
    val password by lazy {
        editor(InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD)
    }
    val number by lazy { editor(InputType.TYPE_CLASS_NUMBER) }
    val pictures = java.util.concurrent.ConcurrentLinkedQueue<Pair<InputContentInfo, Int>>()

    // Hosts may decline a cursor anchor or acknowledge it without ever
    // sending one. Keep standard EditText behaviour for the actual edits.
    fun cursorField(request: (Int) -> Boolean) = wrappedField { base ->
        object : InputConnectionWrapper(base, false) {
            override fun requestCursorUpdates(cursorUpdateMode: Int) = request(cursorUpdateMode)
            override fun requestCursorUpdates(cursorUpdateMode: Int, cursorUpdateFilter: Int) =
                request(cursorUpdateMode)
        }
    }

    fun wrappedField(wrap: (InputConnection) -> InputConnection): EditText {
        val field = object : EditText(this) {
            override fun onCreateInputConnection(outAttrs: EditorInfo): InputConnection? {
                val base = super.onCreateInputConnection(outAttrs) ?: return null
                return wrap(base)
            }
        }
        field.id = View.generateViewId()
        field.inputType = InputType.TYPE_CLASS_TEXT
        field.isSaveEnabled = false
        (first.parent as LinearLayout).addView(field, 1)
        return field
    }

    fun imageField(accept: Boolean = true): EditText {
        val field = object : EditText(this) {
            override fun onCreateInputConnection(outAttrs: EditorInfo): InputConnection? {
                val base = super.onCreateInputConnection(outAttrs) ?: return null
                outAttrs.contentMimeTypes = arrayOf("image/*")
                return object : InputConnectionWrapper(base, false) {
                    override fun commitContent(inputContentInfo: InputContentInfo, flags: Int, opts: Bundle?): Boolean {
                        pictures.add(inputContentInfo to flags)
                        return accept
                    }
                }
            }
        }
        field.id = View.generateViewId()
        field.inputType = InputType.TYPE_CLASS_TEXT
        field.isSaveEnabled = false
        (first.parent as LinearLayout).addView(field, 1)
        return field
    }

    private fun editor(type: Int) = EditText(this).apply {
        id = View.generateViewId()
        isSaveEnabled = false
        importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO
        inputType = type
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Keep every field measurable while adjustResize still reports the
        // old portrait keyboard height on a short landscape display.
        val fields = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            addView(first)
            addView(second)
            addView(password)
            addView(number)
        }
        val form = ScrollView(this).apply {
            addView(fields)
            // A short landscape viewport may hold only the caret line. The
            // editor host owns scrolling its form as the IME is resized.
            addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
                if (bottom - top != oldBottom - oldTop) post {
                    val editor = fields.findFocus() as? EditText ?: return@post
                    if (editor.isAttachedToWindow) {
                        editor.requestRectangleOnScreen(Rect().also(editor::getFocusedRect), true)
                    }
                }
            }
        }
        // Keep system insets outside the scroll viewport. ScrollView uses
        // its entire height to decide whether the focused line is visible.
        viewport = object : FrameLayout(this) {
            override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
                // The first IME bind on Android 15 can briefly report an inset
                // covering the entire content area. Laying out a focused form
                // at height zero clears its focus. Keep its last layout until
                // usable insets arrive. No requestFocus or keyboard restart.
                if (!hasEditorViewport && form.hasFocus() && form.height > 0) {
                    deferredLayouts++
                    return
                }
                super.onLayout(changed, left, top, right, bottom)
            }
        }
        viewport.fitsSystemWindows = true
        viewport.addView(form)
        setContentView(viewport)
        first.requestFocus()
    }
}
