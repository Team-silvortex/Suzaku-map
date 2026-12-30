package dev.suzaku.android.ime

import android.content.Context
import android.text.TextPaint
import android.text.TextUtils
import android.util.AttributeSet
import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

/** A narrow draft beside the expand button can use a second line inside
 * the existing 48dp. For longer drafts always keep the active end in view.
 * Do not add line breaks to the spelling or hold on to a previous draft. */
class SuzakuSpellingPreview(context: Context, attrs: AttributeSet?) : TextView(context, attrs) {
    private val small = TextPaint()
    private var measuredFor = -1

    override fun onTextChanged(value: CharSequence?, start: Int, before: Int, count: Int) {
        super.onTextChanged(value, start, before, count)
        measuredFor = -1
        // A fixed-height TextView can reuse its old width without measuring
        // again, even as the draft grows past the single-line limit.
        if (isLaidOut) requestLayout()
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val room = MeasureSpec.getSize(widthMeasureSpec) - compoundPaddingLeft - compoundPaddingRight
        if (room > 0 && room != measuredFor && MeasureSpec.getMode(widthMeasureSpec) == MeasureSpec.EXACTLY) {
            measuredFor = room
            val lines = if (fitsOnTwoLines(room)) 2 else 1
            if (maxLines != lines) {
                maxLines = lines
                ellipsize = if (lines == 2) TextUtils.TruncateAt.END else TextUtils.TruncateAt.START
            }
        }
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
    }

    private fun fitsOnTwoLines(room: Int): Boolean {
        if (length() !in 5..48 || text.any { !it.isLetter() && it != '\'' }) return false
        small.set(paint)
        small.textSize = autoSizeMinTextSize.toFloat()
        val split = small.breakText(text, 0, length(), true, room.toFloat(), null)
        return split in 1 until length() && small.measureText(text, split, length()) <= room
    }
}

/** Renders one dock's preview and language key. Writing moves that same key to
 * its action row. A picker must restore exactly the row it replaced. */
internal class SuzakuComposeBar(
    dock: SuzakuKeyboardDock,
    haptics: Boolean,
    onPreview: (View) -> Unit,
    onSwitch: (View) -> Unit,
    onHold: (View) -> Unit,
) {
    enum class Action { NONE, CHAT, WRITE, RESUME, CHECK }

    private val preview: TextView = dock.findViewById(R.id.composePreview)
    private val language: Button = dock.findViewById(R.id.inputLanguage)
    private val captions get() = language.resources
    private var displayedPair: SuzakuLanguagePair? = null
    private var showingHint: Boolean? = null
    private class Picker(val row: View, val replaced: View)
    private var picker: Picker? = null
    val picking get() = picker != null

    init {
        language.fitControlLabel(16, maxDp = 20)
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

    fun render(text: String, action: Action, pair: SuzakuLanguagePair, allowLanguages: Boolean, hint: Boolean) {
        val saved = action == Action.RESUME || action == Action.CHECK
        val entry = (saved || action == Action.WRITE) && text.isEmpty()
        if (showingHint != hint) {
            showingHint = hint
            if (hint) preview.fitControlLabel(14, maxDp = 18)
            else preview.fitControlLabel(17, maxDp = 26)
        }
        val shortcut = when (action) {
            Action.CHECK -> R.string.writing_check
            Action.RESUME -> R.string.writing_saved
            else -> R.string.writing_title
        }
        setTextIfChanged(preview, if (entry) captions.getString(shortcut) else text)
        preview.isClickable = action != Action.NONE
        preview.isActivated = saved
        val alignment = if (entry) Gravity.CENTER else Gravity.CENTER_VERTICAL or Gravity.START
        if (preview.gravity != alignment) preview.gravity = alignment
        val title = when {
            action == Action.CHECK -> captions.getString(shortcut) + " · " + captions.getString(R.string.writing_check_hint)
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
            if (option == null) button.fitControlLabel(22, maxDp = 24)
            else button.fitControlLabel(16, maxDp = 20)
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
