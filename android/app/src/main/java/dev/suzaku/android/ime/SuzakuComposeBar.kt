package dev.suzaku.android.ime

import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

/** Renders one dock's preview and language key. Writing moves that same key to
 * its action row. A picker must restore exactly the row it replaced. */
internal class SuzakuComposeBar(
    dock: SuzakuKeyboardDock,
    haptics: Boolean,
    onPreview: (View) -> Unit,
    onSwitch: (View) -> Unit,
    onHold: (View) -> Unit,
) {
    enum class Action { NONE, CHAT, WRITE, RESUME }

    private val preview: TextView = dock.findViewById(R.id.composePreview)
    private val language: Button = dock.findViewById(R.id.inputLanguage)
    private val captions get() = language.resources
    private var displayedPair: SuzakuLanguagePair? = null
    private class Picker(val row: View, val replaced: View)
    private var picker: Picker? = null
    val picking get() = picker != null

    init {
        preview.setOnClickListener(onPreview)
        updateHaptics(haptics)
        language.requireContainedTap()
        language.setOnClickListener(onSwitch)
        language.setOnLongClickListener {
            onHold(it)
            true
        }
    }

    fun updateHaptics(enabled: Boolean) {
        language.isHapticFeedbackEnabled = enabled
    }

    fun render(text: String, action: Action, pair: SuzakuLanguagePair, allowLanguages: Boolean) {
        val saved = action == Action.RESUME
        val entry = (saved || action == Action.WRITE) && text.isEmpty()
        val shortcut = if (saved) R.string.writing_saved else R.string.writing_title
        setTextIfChanged(preview, if (entry) captions.getString(shortcut) else text)
        preview.isClickable = action != Action.NONE
        preview.isActivated = saved
        val alignment = if (entry) Gravity.CENTER else Gravity.CENTER_VERTICAL or Gravity.START
        if (preview.gravity != alignment) preview.gravity = alignment
        val title = when {
            saved -> captions.getString(R.string.writing_resume)
            entry -> captions.getString(R.string.writing_open)
            else -> null
        }
        if (title != preview.contentDescription) preview.contentDescription = title
        setVisibilityIfChanged(language, if (allowLanguages) View.VISIBLE else View.GONE)
        if (displayedPair != pair) {
            displayedPair = pair
            setTextIfChanged(language, pair.current.label)
            language.contentDescription = captions.getString(
                R.string.switch_language, pair.current.label, pair.previous.label,
            )
        }
    }

    // Replace one row in place. A popup can take focus from the composing editor.
    fun openPicker(selected: SuzakuInputLanguage, select: (View, SuzakuInputLanguage) -> Unit) {
        val bar = language.parent as? View ?: return
        val parent = bar.parent as? LinearLayout ?: return
        if (picking || !language.isShown) return
        val row = LayoutInflater.from(language.context).inflate(R.layout.keyboard_languages, parent, false)
        fun bind(id: Int, option: SuzakuInputLanguage?) {
            val button = row.findViewById<Button>(id)
            button.requireContainedTap()
            if (option == selected) {
                button.isSelected = true
                button.setBackgroundResource(R.drawable.assistant_button)
                button.setTextColor(button.context.skinColor(R.attr.skinOnAccent))
            }
            button.setOnClickListener { source ->
                if (picker?.row !== row || !source.isShown || !source.isAttachedToWindow) return@setOnClickListener
                if (option != null) select(source, option)
                if (picker?.row === row) closePicker()
            }
        }
        bind(R.id.languageEnglish, SuzakuInputLanguage.ENGLISH)
        bind(R.id.languageChinese, SuzakuInputLanguage.CHINESE)
        bind(R.id.languageJapanese, SuzakuInputLanguage.JAPANESE)
        bind(R.id.languageCancel, null)
        picker = Picker(row, bar)
        bar.visibility = View.GONE
        parent.addView(row, parent.indexOfChild(bar))
    }

    fun closePicker() {
        val old = picker ?: return
        picker = null
        old.row.cancelPendingInputEvents()
        (old.row.parent as? LinearLayout)?.removeView(old.row)
        old.replaced.visibility = View.VISIBLE
    }
}
