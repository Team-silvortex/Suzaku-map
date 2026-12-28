package dev.suzaku.android.ime

import android.graphics.Canvas
import android.graphics.text.LineBreaker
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
            if (id == R.id.stickerInsert || id == R.id.stickerFallback) requireContainedTap()
            isAllCaps = false
            text = name
            minWidth = 0
            minHeight = 0
            maxLines = if (id == R.id.stickerBack || id == R.id.stickerInsert || id == R.id.stickerFallback) 2 else 1
            includeFontPadding = false
            setPadding(px(2), 0, px(2), 0)
            setTextColor(context.skinColor(if (primary) R.attr.skinOnAccent else R.attr.skinStrong))
            setBackgroundResource(if (primary) R.drawable.assistant_button else R.drawable.tool_button_bg)
            // Emoji are icons in a fixed grid. Keep their ink inside the
            // cell even at large system text scales.
            if (emoji) setAutoSizeTextTypeUniformWithConfiguration(14, 25, 1, TypedValue.COMPLEX_UNIT_DIP)
            else fitControlLabel(15)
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

    // The grid and its review use exactly the same two regions. A second
    // tap on the same bird can never land on an insertion action. In a
    // shallow drawer keep all three emoji rows beside the controls.
    private fun sections(): Pair<LinearLayout, LinearLayout> {
        if (height < 174) {
            val body = row(root, height)
            return layout(body, LayoutParams(px(72), -1), vertical = true) to
                layout(body, LayoutParams(0, -1, 1f), vertical = true)
        }
        return row(root, 50) to layout(root, LayoutParams(-1, minOf(px(height) - px(50), px(174))),
            vertical = true)
    }

    fun open(emoji: Boolean = false) {
        clear()
        val (tabs, grid) = sections()
        val pack = if (tabs.orientation == LinearLayout.VERTICAL) R.string.skin_suzaku else R.string.sticker_pack
        button(tabs, R.id.stickerPack, context.getString(pack), !emoji) { open() }
        button(tabs, R.id.stickerEmoji, context.getString(R.string.sticker_emoji), emoji) { open(true) }
        grid.id = R.id.stickerGrid
        fun gridRow() = layout(grid, LayoutParams(-1, 0, 1f))
        if (emoji) {
            for (group in EMOJI.chunked(6)) {
                val line = gridRow()
                for (glyph in group) {
                    // Smiling through tears was added after Android 10.
                    val shown = if (glyph == "🥹" && !android.graphics.Paint().hasGlyph(glyph)) "🥺" else glyph
                    button(line, View.NO_ID, shown, emoji = true) { text(shown) }
                }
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
        val (actions, slot) = sections()
        val content = layout(slot, LayoutParams(-1, 0, 1.6f))
        content.addView(art(item).apply { id = R.id.stickerReview }, LayoutParams(0, -1, 1f))
        val hint = TextView(context).apply {
            setText(if (canInsert) R.string.sticker_warn else R.string.sticker_text_only)
            setTextColor(context.skinColor(R.attr.skinSecondary))
            fitControlLabel(14)
            gravity = Gravity.CENTER
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        }
        content.addView(hint, LayoutParams(0, -1, 2.1f))
        slot.addView(TextView(context).apply {
            text = item.fallback
            maxLines = 2
            breakStrategy = LineBreaker.BREAK_STRATEGY_BALANCED
            setTextColor(context.skinColor(R.attr.skinInk))
            fitControlLabel(16)
            gravity = Gravity.CENTER
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LayoutParams(-1, 0, 1f))

        button(actions, R.id.stickerBack, context.getString(R.string.sticker_back)) { open() }
        button(actions, R.id.stickerFallback, context.getString(R.string.sticker_use_text), !canInsert) {
            text(item.fallback)
        }
        actions.findViewById<View>(R.id.stickerFallback).contentDescription =
            context.getString(R.string.sticker_alt, item.fallback)
        if (canInsert) {
            button(actions, R.id.stickerInsert, context.getString(R.string.sticker_send), true) {
                if (!acceptsImages() || !picture(item)) {
                    // A retry at this position must never insert text.
                    actions.findViewById<View>(R.id.stickerInsert).visibility = View.INVISIBLE
                    hint.setText(R.string.sticker_failed)
                }
            }
        }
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
