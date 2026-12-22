package dev.suzaku.android.ime

import android.app.Activity
import android.os.Bundle
import android.text.InputType
import android.view.View
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView

/** Private editors used only by the debug IME instrumentation. */
class ImeTestActivity : Activity() {
    val first by lazy {
        editor(InputType.TYPE_CLASS_TEXT).apply { imeOptions = EditorInfo.IME_ACTION_DONE }
    }
    val second by lazy { editor(InputType.TYPE_CLASS_TEXT) }
    val password by lazy {
        editor(InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD)
    }
    val number by lazy { editor(InputType.TYPE_CLASS_NUMBER) }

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
        setContentView(ScrollView(this).apply { addView(fields) })
        first.requestFocus()
    }
}
