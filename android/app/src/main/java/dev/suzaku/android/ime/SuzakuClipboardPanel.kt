package dev.suzaku.android.ime

import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.TextView

/** Only a bounded preview and an exact-match stamp live as long as this
 * drawer. Reading the system clipboard and delivering text stay in the IME. */
internal class SuzakuClipboardPanel(val drawer: View) {
    private val clipboardPreview: TextView = drawer.findViewById(R.id.clipboardPreview)
    private val clipboardStatus: TextView = drawer.findViewById(R.id.clipboardStatus)
    private val clipboardPasteButton: SuzakuActionButton = drawer.findViewById(R.id.clipboardPasteButton)
    private val clipboardRefreshButton: Button = drawer.findViewById(R.id.clipboardRefreshButton)
    private val captions get() = drawer.resources
    private var snapshot = SuzakuClipboardPolicy.inspect(null, secureInput = false)
    var stamp: ClipboardStamp? = null
        private set
    val canPaste get() = snapshot.canPaste

    fun bind(heightDp: Int, onRefresh: () -> Unit, onPaste: () -> Unit) {
        fun dp(value: Int) = (value * captions.displayMetrics.density).toInt()
        drawer.layoutParams.height = dp(heightDp)
        clipboardPreview.apply {
            // Short landscape drawers can fit one full line. Preserve both
            // ends instead of clipping the top of a second, unreadable line.
            if (dp(heightDp - 58) < lineHeight * 3) {
                setSingleLine()
                includeFontPadding = false
                setPadding(paddingLeft, 0, paddingRight, 0)
                gravity = Gravity.CENTER_VERTICAL or Gravity.START
                ellipsize = android.text.TextUtils.TruncateAt.MIDDLE
            } else {
                movementMethod = android.text.method.ScrollingMovementMethod()
                isFocusable = false
            }
        }
        clipboardStatus.fitControlLabel(12, maxDp = 15)
        styleDrawerAction(clipboardRefreshButton)
        styleDrawerAction(clipboardPasteButton)
        clipboardRefreshButton.requireContainedTap()
        clipboardRefreshButton.setOnClickListener { onRefresh() }
        clipboardPasteButton.requireContainedTap()
        clipboardPasteButton.setOnClickListener { onPaste() }
    }

    fun show(next: SuzakuClipboardSnapshot, nextStamp: ClipboardStamp?, changed: Boolean = false) {
        stamp = nextStamp
        snapshot = next
        clipboardPasteButton.changeAction()
        render(if (changed) R.string.clipboard_changed else R.string.clipboard_privacy_note)
    }

    fun clear(secure: Boolean) {
        show(SuzakuClipboardPolicy.inspect(null, secure), null)
    }

    fun showResult(pasted: Boolean) {
        render(if (pasted) R.string.clipboard_pasted else R.string.clipboard_paste_failed)
    }

    private fun render(status: Int) {
        clipboardPreview.text = when (snapshot.availability) {
            SuzakuClipboardAvailability.BLOCKED -> captions.getString(R.string.clipboard_secure)
            SuzakuClipboardAvailability.EMPTY -> captions.getString(R.string.clipboard_empty)
            SuzakuClipboardAvailability.SENSITIVE -> captions.getString(R.string.clipboard_sensitive)
            SuzakuClipboardAvailability.READY -> snapshot.preview
                ?: captions.getString(R.string.clipboard_whitespace)
        }
        clipboardPreview.scrollTo(0, 0)
        clipboardStatus.setText(status)
        setEnabledState(clipboardPasteButton, snapshot.canPaste, disabledAlpha = 0.45f)
    }
}
