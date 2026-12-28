package dev.suzaku.android.ime

import android.view.LayoutInflater
import android.view.View
import android.widget.FrameLayout
import android.widget.LinearLayout

internal enum class DrawerMode { KEYBOARD, STICKERS, VOICE, HANDWRITE, CLIPBOARD }

/** One dock's optional tools. Only showing a tool constructs it. Reset,
 * dismissal and late callbacks can inspect a loaded tool without opening it. */
internal class SuzakuDrawerViews(
    val root: View,
    bindHandwriting: (SuzakuDrawerViews, SuzakuHandwritingPanel) -> Unit,
    bindClipboard: (SuzakuDrawerViews, SuzakuClipboardPanel) -> Unit,
    createDictation: (SuzakuDrawerViews, View) -> SuzakuDictationPanel,
) {
    private val content: FrameLayout = root.findViewById(R.id.auxiliaryContent)
    private var displayed: View? = null

    private fun inflate(layout: Int): View =
        LayoutInflater.from(root.context).inflate(layout, content, false).also { content.addView(it) }

    // All calls here run on the IME thread. The sticker grid itself is
    // session-specific and is rebuilt for each editor by the service.
    val stickerDrawer by lazy(LazyThreadSafetyMode.NONE) {
        inflate(R.layout.ime_sticker_drawer) as LinearLayout
    }
    private val handwritingPanel = lazy(LazyThreadSafetyMode.NONE) {
        SuzakuHandwritingPanel(inflate(R.layout.ime_handwriting_drawer)).also { bindHandwriting(this, it) }
    }
    private val clipboardPanel = lazy(LazyThreadSafetyMode.NONE) {
        SuzakuClipboardPanel(inflate(R.layout.ime_clipboard_drawer)).also { bindClipboard(this, it) }
    }
    private val dictationPanel = lazy(LazyThreadSafetyMode.NONE) {
        // Keep the actions at the same height from Listen through review.
        val drawer = inflate(R.layout.ime_voice_drawer)
        drawer.layoutParams.height = root.layoutParams.height
        createDictation(this, drawer)
    }
    private fun <T> Lazy<T>.loaded() = if (isInitialized()) value else null

    val handwriting get() = handwritingPanel.loaded()
    val clipboard get() = clipboardPanel.loaded()
    val dictation get() = dictationPanel.loaded()

    fun show(mode: DrawerMode) {
        val next = when (mode) {
            DrawerMode.KEYBOARD -> null
            DrawerMode.STICKERS -> stickerDrawer
            DrawerMode.HANDWRITE -> handwritingPanel.value.drawer
            DrawerMode.CLIPBOARD -> clipboardPanel.value.drawer
            DrawerMode.VOICE -> dictationPanel.value.drawer
        }
        if (displayed === next) return
        displayed?.visible(false)
        displayed = next
        root.visible(next != null)
        if (next != null) {
            root.scrollTo(0, 0)
            next.visible(true)
        }
    }
}
