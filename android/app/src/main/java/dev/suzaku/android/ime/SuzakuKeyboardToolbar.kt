package dev.suzaku.android.ime

import android.content.res.ColorStateList
import android.view.View
import android.widget.ImageButton

internal enum class KeyboardTool {
    PANEL, ASSISTANT, MORE, KEYBOARD, STICKERS, VOICE, HANDWRITE, CLIPBOARD, SETTINGS, HIDE, FOLD,
}

/** A toolbar belongs to one inflated dock. Ignore delayed clicks from a retired
 * dock even when the replacement has the same IDs and the same open drawer. */
internal class SuzakuKeyboardToolbar(
    dock: SuzakuKeyboardDock,
    current: () -> Boolean,
    onTool: (View, KeyboardTool) -> Unit,
    onHand: (View, SuzakuHand) -> Unit,
) {
    private val keyboard: View = dock.findViewById(R.id.toolKeyboard)
    private val stickers: View = dock.findViewById(R.id.toolStickers)
    private val voice: View = dock.findViewById(R.id.toolVoice)
    private val handwrite: View = dock.findViewById(R.id.toolHandwrite)
    private val clipboard: View = dock.findViewById(R.id.toolClipboard)
    private val settings: View = dock.findViewById(R.id.toolSettings)

    init {
        fun active(source: View) = source.isAttachedToWindow && source.isShown && source.isEnabled && current()

        fun bind(button: View, tool: KeyboardTool) {
            if (button is ImageButton) {
                button.setBackgroundResource(R.drawable.ime_tool)
                button.imageTintList = ColorStateList.valueOf(button.context.skinColor(R.attr.skinStrong))
            }
            button.requireContainedTap()
            button.setOnClickListener { if (active(it)) onTool(it, tool) }
        }

        val arrow = dock.findViewById<View>(R.id.toolCollapse)
        voice.filterTouchesWhenObscured = true
        bind(dock.findViewById(R.id.toolPanel), KeyboardTool.PANEL)
        bind(dock.findViewById(R.id.toolAssistant), KeyboardTool.ASSISTANT)
        bind(dock.findViewById(R.id.toolMore), KeyboardTool.MORE)
        bind(keyboard, KeyboardTool.KEYBOARD)
        bind(stickers, KeyboardTool.STICKERS)
        bind(voice, KeyboardTool.VOICE)
        bind(handwrite, KeyboardTool.HANDWRITE)
        bind(clipboard, KeyboardTool.CLIPBOARD)
        bind(settings, KeyboardTool.SETTINGS)
        bind(arrow, KeyboardTool.HIDE)
        arrow.setOnLongClickListener {
            if (!active(it)) return@setOnLongClickListener false
            onTool(it, KeyboardTool.FOLD)
            true
        }
        dock.onHandChange = { source, hand ->
            if (active(source)) onHand(source, hand)
        }
    }

    fun render(mode: DrawerMode, policy: SuzakuEditorPolicy, chatting: Boolean) {
        val multimodal = !policy.secureInput
        // The sticker button and the keyboard-return button share one touch target.
        val offerStickers = mode == DrawerMode.KEYBOARD && multimodal && policy.compositionEnabled
        setVisibilityIfChanged(stickers, if (offerStickers) View.VISIBLE else View.GONE)
        setVisibilityIfChanged(keyboard, if (offerStickers) View.GONE else View.VISIBLE)
        setEnabledState(voice, multimodal, disabledAlpha = 0.38f)
        setEnabledState(handwrite, multimodal, disabledAlpha = 0.38f)
        setEnabledState(clipboard, multimodal && !chatting, disabledAlpha = 0.38f)
        setEnabledState(settings, !chatting, disabledAlpha = 0.38f)
    }
}
