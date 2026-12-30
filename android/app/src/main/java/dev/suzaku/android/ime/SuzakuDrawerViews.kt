package dev.suzaku.android.ime

import android.content.Context
import android.util.AttributeSet
import android.view.LayoutInflater
import android.view.View
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView

internal enum class DrawerMode { KEYBOARD, STICKERS, VOICE, HANDWRITE, CLIPBOARD }

/** The outer scroller normally measures a tool at its intrinsic height.
 * For dictation only the transcript scrolls. Constrain the tool before
 * measurement so a long partial result cannot push Stop off screen. */
internal class SuzakuDrawerViewport(context: Context, attrs: AttributeSet) : ScrollView(context, attrs) {
    var pinnedDrawer: View? = null

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        pinnedDrawer?.let { tool ->
            val desired = maxOf(minimumHeight, tool.minimumHeight)
            tool.layoutParams.height = resolveSize(desired, heightMeasureSpec)
        }
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
    }
}

/** One dock's optional tools. Only showing a tool constructs it. Reset,
 * dismissal and late callbacks can inspect a loaded tool without opening it. */
internal class SuzakuDrawerViews(
    val root: SuzakuDrawerViewport,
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
        createDictation(this, inflate(R.layout.ime_voice_drawer))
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
        root.pinnedDrawer = next.takeIf { mode == DrawerMode.VOICE }
        root.visible(next != null)
        if (next != null) {
            root.scrollTo(0, 0)
            next.visible(true)
        }
    }
}
