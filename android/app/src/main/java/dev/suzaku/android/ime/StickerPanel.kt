package dev.suzaku.android.ime

import android.graphics.Canvas
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.LinearLayout.LayoutParams
import android.widget.TextView
import kotlin.math.roundToInt

/** Exists only while this editor's picker is open. A picture needs a preview
 * and a second, explicit gesture. Text is always a separate choice. */
internal class StickerPanel(
    private val root: LinearLayout,
    private val height: Int,
    private val active: () -> Boolean,
    private val acceptsImages: () -> Boolean,
    private val feedback: (View) -> Unit,
    private val text: (String) -> Unit,
    private val picture: (SuzakuSticker) -> Boolean,
    private val exit: () -> Unit,
) {
    private val context = root.context
    private var reviewing = false
    private fun px(dp: Int) = (dp * context.resources.displayMetrics.density).roundToInt()

    private fun layout(parent: LinearLayout, params: LayoutParams, vertical: Boolean = false) = LinearLayout(context).apply {
        orientation = if (vertical) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER
        isMotionEventSplittingEnabled = false
        parent.addView(this, params)
    }

    private fun row(parent: LinearLayout, size: Int) = layout(parent, LayoutParams(-1, px(size)))

    private fun add(parent: LinearLayout, view: View, action: () -> Unit) {
        view.isSaveEnabled = false
        view.filterTouchesWhenObscured = true
        view.setOnClickListener {
            if (active() && it.isShown && it.isEnabled && it.isAttachedToWindow) {
                feedback(it)
                action()
            }
        }
        val params = if (parent.orientation == LinearLayout.VERTICAL) {
            LayoutParams(-1, 0, 1f)
        } else LayoutParams(0, -1, 1f)
        params.setMargins(px(1), px(1), px(1), px(1))
        parent.addView(view, params)
    }

    private fun button(parent: LinearLayout, id: Int, name: String, primary: Boolean = false,
                       emoji: Boolean = false, action: () -> Unit) {
        val control = Button(context).apply {
            this.id = id
            isAllCaps = false
            text = name
            minWidth = 0
            minHeight = 0
            maxLines = 1
            setPadding(px(2), 0, px(2), 0)
            setTextColor(context.skinColor(if (primary) R.attr.skinOnAccent else R.attr.skinStrong))
            setBackgroundResource(if (primary) R.drawable.assistant_button else R.drawable.tool_button_bg)
            setAutoSizeTextTypeUniformWithConfiguration(if (emoji) 17 else 10, if (emoji) 27 else 15, 1,
                TypedValue.COMPLEX_UNIT_SP)
        }
        add(parent, control, action)
    }

    private fun art(item: SuzakuSticker) = object : View(context) {
        init { contentDescription = context.getString(item.label) }

        override fun onDraw(canvas: Canvas) {
            val size = minOf(width, this.height).toFloat()
            canvas.save()
            canvas.translate((width - size) / 2, (this.height - size) / 2)
            StickerArt.draw(canvas, item, size)
            canvas.restore()
        }
    }

    fun open(emoji: Boolean = false) {
        clear()
        // On short drawers keep all three emoji rows reachable without scrolling
        // a grid of tap targets. Split the actual pixel height, including rounding.
        val short = height < 164
        val body = if (short) row(root, height) else root
        val tabs = if (short) layout(body, LayoutParams(px(64), -1), vertical = true) else row(body, 42)
        val pack = if (short) R.string.skin_suzaku else R.string.sticker_pack
        button(tabs, R.id.stickerPack, context.getString(pack), !emoji) { open() }
        button(tabs, R.id.stickerEmoji, context.getString(R.string.sticker_emoji), emoji) { open(true) }
        val gridSize = if (short) LayoutParams(0, -1, 1f) else {
            LayoutParams(-1, minOf(px(height) - px(42), px(if (emoji) 174 else 168)))
        }
        val grid = layout(body, gridSize, vertical = true).apply { id = R.id.stickerGrid }
        fun gridRow() = layout(grid, LayoutParams(-1, 0, 1f))
        if (emoji) {
            for (group in EMOJI.chunked(6)) {
                val line = gridRow()
                for (glyph in group) button(line, View.NO_ID, glyph, emoji = true) { text(glyph) }
            }
        } else {
            for (group in SuzakuSticker.entries.chunked(4)) {
                val line = gridRow()
                for (item in group) add(line, art(item)) { review(item) }
            }
        }
    }

    private fun review(item: SuzakuSticker) {
        clear()
        reviewing = true
        val canInsert = acceptsImages()
        // In a 120–179 dp drawer the back button belongs above the artwork.
        // Give the warning and both choices the full height of the right column.
        val short = height < 180
        fun backRow(parent: LinearLayout) = row(parent, 42).apply {
            button(this, R.id.stickerBack, context.getString(R.string.sticker_back)) { open() }
        }
        if (!short) {
            backRow(root).addView(TextView(context).apply {
                setText(item.label)
                gravity = Gravity.CENTER
                setTextColor(context.skinColor(R.attr.skinInk))
                setAutoSizeTextTypeUniformWithConfiguration(10, 15, 1, TypedValue.COMPLEX_UNIT_SP)
            }, LayoutParams(0, -1, 1.25f))
        }
        val available = if (short) px(height) else minOf(px(height) - px(42), px(174))
        val content = layout(root, LayoutParams(-1, available))
        val preview = layout(content, LayoutParams(0, -1, 1f), vertical = true)
        if (short) backRow(preview)
        preview.addView(art(item).apply { id = R.id.stickerReview }, LayoutParams(-1, 0, 1f))
        val details = layout(content, LayoutParams(0, -1, 1.65f), vertical = true)
        val hint = TextView(context).apply {
            setText(if (canInsert) R.string.sticker_warn else R.string.sticker_text_only)
            setTextColor(context.skinColor(R.attr.skinSecondary))
            setAutoSizeTextTypeUniformWithConfiguration(10, 14, 1, TypedValue.COMPLEX_UNIT_SP)
            gravity = Gravity.CENTER
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        }
        details.addView(hint, LayoutParams(-1, 0, 1f))
        val size = if (short) (height / 3).coerceAtMost(44) else 44
        if (canInsert) {
            val imageAction = row(details, size)
            button(imageAction, R.id.stickerInsert, context.getString(R.string.sticker_send), true) {
                if (!acceptsImages() || !picture(item)) {
                    imageAction.visibility = View.GONE
                    hint.setText(R.string.sticker_failed)
                }
            }
        }
        button(row(details, size), R.id.stickerFallback, item.fallback, !canInsert) { text(item.fallback) }
        details.findViewById<View>(R.id.stickerFallback).contentDescription =
            context.getString(R.string.sticker_alt, item.fallback)
    }

    fun back() {
        if (reviewing) open() else exit()
    }

    fun clear() {
        reviewing = false
        root.cancelPendingInputEvents()
        root.removeAllViews()
        (root.parent?.parent as? android.widget.ScrollView)?.scrollTo(0, 0)
    }

    private companion object {
        val EMOJI = listOf(
            "😁", "😂", "🥹", "😅", "🤔", "😓",
            "❤️", "🥰", "😭", "😎", "😯", "🤗",
            "👍", "🙏", "👏", "🔥", "✨", "🎄",
        )
    }
}
