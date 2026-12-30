package dev.suzaku.android.ime

import android.text.Editable
import android.text.TextWatcher
import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.TextView

internal fun EditText.onInput(change: () -> Unit) = addTextChangedListener(object : TextWatcher {
    override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
    override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
    override fun afterTextChanged(s: Editable?) = change()
})

internal fun View.visible(show: Boolean) {
    visibility = if (show) View.VISIBLE else View.GONE
}

internal fun Button.markChoice(selected: Boolean) {
    isSelected = selected
    setBackgroundResource(if (selected) R.drawable.candidate_chip_primary else R.drawable.tool_button_bg)
}

internal fun setTextIfChanged(view: TextView, value: CharSequence) {
    if (view.text.toString() != value.toString()) {
        view.text = value
    }
}

internal fun setVisibilityIfChanged(view: View, visibility: Int) {
    if (view.visibility != visibility) {
        view.visibility = visibility
    }
}

internal fun setEnabledState(
    view: View,
    enabled: Boolean,
    disabledAlpha: Float? = null,
) {
    if (view.isEnabled != enabled) {
        view.isEnabled = enabled
    }
    disabledAlpha?.let { alpha ->
        val nextAlpha = if (enabled) 1f else alpha
        if (view.alpha != nextAlpha) {
            view.alpha = nextAlpha
        }
    }
}

internal fun styleDrawerAction(button: Button) {
    fun dp(value: Int) = (value * button.resources.displayMetrics.density).toInt()
    button.setBackgroundResource(R.drawable.gboard_action_button_bg)
    button.setTextColor(button.context.skinColor(R.attr.skinStrong))
    button.isAllCaps = false
    button.maxLines = 1
    button.fitControlLabel(14, maxDp = 17)
    button.minHeight = dp(38)
    button.minimumHeight = dp(38)
    button.setPadding(dp(4), 0, dp(4), 0)
}
