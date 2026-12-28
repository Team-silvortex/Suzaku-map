package dev.suzaku.android.ime

import android.text.SpannableString
import android.text.Spanned
import android.text.TextPaint
import android.text.TextUtils
import android.text.style.RelativeSizeSpan
import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import android.widget.TextView

private data class CandidateChipBinding(
    val text: String,
    val primary: Boolean,
    val selected: Boolean,
    val index: Int,
    val continuous: Boolean,
    val alternatives: Int = 0,
    val description: String? = null,
    val numberEnd: Int = 0,
    val spellingPair: SpellingPair? = null,
)

/**
 * One strip per dock. Cache view bindings here, never an editor, a choice or a
 * connection. The service resolves a tap against its currently displayed page.
 */
internal class SuzakuCandidateChips(
    private val dock: SuzakuKeyboardDock,
    onClick: (View, Int, Boolean) -> Unit,
) {
    val strip: LinearLayout = dock.findViewById(R.id.candidateStrip)
    private val resources get() = dock.resources
    private val contact = SuzakuCandidateTouch { it as? TextView }
    private val measurePaint = TextPaint()
    private var fittedWidth = -1

    fun measureWords(width: Int) {
        if (width <= 0 || width == fittedWidth) return
        fittedWidth = width
        val first = strip.getChildAt(0) as? TextView ?: return
        val primary = first.tag as? CandidateChipBinding ?: return
        if (primary.spellingPair == null && (!dock.wordsFirst || resources.configuration.fontScale <= 1f)) return
        val second = strip.getChildAt(2) as? TextView
        val other = second?.tag as? CandidateChipBinding
        // The strip alternates words and separators. Groups already have
        // their own review affordance and width, so only size plain words.
        fun plainAt(child: Int): CandidateLabel? {
            val label = strip.getChildAt(child) as? TextView ?: return null
            if ((label.tag as? CandidateChipBinding)?.alternatives != 0) return null
            return CandidateLabel(label, label.text, 14f)
        }
        for (child in 6 until strip.childCount step 2) plainAt(child)?.fitScrolledWord(measurePaint, width)
        val third = plainAt(4)
        if (second == null || primary.alternatives > 0 || other?.alternatives != 0) {
            first.sizeCandidateLabel(17f)
            second?.sizeCandidateLabel(14f)
            third?.fitScrolledWord(measurePaint, width)
            return
        }
        val separator = strip.getChildAt(1).layoutParams as LinearLayout.LayoutParams
        val gap = separator.width + separator.marginStart + separator.marginEnd
        if (primary.spellingPair != null) {
            val secondary = if (dock.geometry.foldTools) 14f else 16f
            third?.fitScrolledWord(measurePaint, width)
            fitSpellingPair(
                CandidateSizing.labelBudget(width, 2, gap), first, second, secondary,
                primary.spellingPair, measurePaint,
            )
            return
        }
        val pair = listOf(CandidateLabel(first, first.text, 17f), CandidateLabel(second, second.text, 14f))
        val preview = third?.let { tail ->
            val needed = tail.width(measurePaint, 1f)
            if (needed <= width) return@let null
            CandidateSizing.previewWidth(
                width, gap, resources.getDimensionPixelSize(R.dimen.candidate_touch_height), needed,
                pair.sumOf { it.width(measurePaint, 0.5f) }, pair.sumOf { it.width(measurePaint, 1f) },
            )
        }
        third?.fitScrolledWord(measurePaint, width, preview)
        fitCandidateGroup(CandidateSizing.labelBudget(width, 2, gap, preview), pair, paint = measurePaint)
    }

    private val nativeCandidateClickListener = View.OnClickListener { view ->
        val word = view as TextView
        val index = (word.tag as? CandidateChipBinding)?.index ?: return@OnClickListener
        // An accessibility click may arrive without any pointer history.
        // A late reveal must not clear a clip recorded during the gesture.
        onClick(word, index, contact.needsReview(word) || !word.showsWholeLine())
    }

    fun cancelPresses() = contact.clear()

    // Each pair is a choice followed by its separator, except the final choice.
    fun owns(view: View, index: Int) = index >= 0 && strip.getChildAt(2 * index) === view

    private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

    fun render(state: CandidateRenderState) {
        fittedWidth = -1
        val spellingPair = state.spellingPair()
        // A few extra letters let the user compare the two spellings. Keep
        // both ranks in the accessibility labels even on a compact keyboard.
        val wordsFirst = dock.wordsFirst || (spellingPair != null && dock.geometry.foldTools)
        var childIndex = 0
        state.items.forEachIndexed { index, item ->
            if (index > 0) {
                ensureCandidateSeparator(childIndex)
                childIndex += 1
            }
            val prefix = item.label.trimEnd()
            val caption = when {
                item.grouped && state.items.getOrNull(index - 1)?.label == prefix ->
                    resources.getString(R.string.fan_more)
                item.grouped -> "$prefix…"
                else -> resources.getString(R.string.candidate_label_format, index + 1, item.label)
            }
            val description = when {
                item.grouped -> resources.getString(R.string.fan_open, prefix, item.slots.size)
                item.preview -> resources.getString(R.string.fan_preview, prefix)
                wordsFirst -> caption
                else -> null
            }
            val visible = when {
                item.grouped -> "$caption ×${item.slots.size}"
                wordsFirst -> item.label
                else -> caption
            }
            bindCandidateChip(
                ensureCandidateChip(childIndex),
                CandidateChipBinding(
                    text = visible,
                    primary = index == 0,
                    selected = state.selectedIndex in item.slots,
                    index = index,
                    continuous = true,
                    alternatives = if (item.preview) item.slots.size else 0,
                    description = description,
                    spellingPair = if (index < 2) spellingPair else null,
                    numberEnd = if (!item.grouped && visible.endsWith(item.label)) visible.length - item.label.length else 0,
                ),
            )
            childIndex += 1
        }
        trimCandidateChildren(childIndex)
    }

    private fun ensureCandidateChip(index: Int): TextView {
        val current = strip.getChildAt(index)
        if (current is TextView && current.tag is CandidateChipBinding) {
            return current
        }
        if (current != null) {
            strip.removeViewAt(index)
        }
        return TextView(dock.context).also { strip.addView(it, index) }
    }

    private fun ensureCandidateSeparator(index: Int) {
        val current = strip.getChildAt(index)
        if (current != null && current !is TextView) {
            return
        }
        if (current != null) {
            strip.removeViewAt(index)
        }
        strip.addView(buildCandidateSeparator(), index)
    }

    private fun trimCandidateChildren(desiredCount: Int) {
        while (strip.childCount > desiredCount) {
            strip.removeViewAt(strip.childCount - 1)
        }
    }

    private fun buildCandidateSeparator(): View = View(dock.context).apply {
        layoutParams = LinearLayout.LayoutParams(dp(1), dp(22)).apply {
            marginStart = dp(if (dock.wordsFirst) 1 else 2)
            marginEnd = marginStart
            gravity = Gravity.CENTER_VERTICAL
        }
        setBackgroundColor(context.skinColor(R.attr.skinBorder))
        alpha = 0.55f
    }

    fun auxiliary(
        text: String,
        primary: Boolean,
        selected: Boolean,
        animateAppearance: Boolean = false,
    ): TextView {
        val chip = TextView(dock.context)
        bindCandidateChip(
            chip,
            CandidateChipBinding(text, primary, selected, index = -1, continuous = false),
        )
        // Host completions and handwriting chips always represent a choice.
        chip.requireContainedTap { _, _ -> true }
        if (animateAppearance) {
            chip.alpha = 0f
            chip.translationY = dp(4).toFloat()
            chip.post { chip.animate().alpha(1f).translationY(0f).setDuration(120L).start() }
        }
        return chip
    }

    private fun bindCandidateChip(view: TextView, binding: CandidateChipBinding) {
        val previous = view.tag as? CandidateChipBinding
        if (previous == binding) {
            return
        }
        view.animate().cancel()
        view.isSingleLine = true
        if (previous?.description != binding.description) view.contentDescription = binding.description
        if (binding.alternatives > 0 || (previous?.alternatives ?: 0) > 0 ||
            previous?.spellingPair != null && binding.spellingPair == null) {
            view.maxWidth = if (binding.alternatives > 0) dp(184) else Int.MAX_VALUE
            view.ellipsize = when {
                binding.alternatives > 1 -> TextUtils.TruncateAt.START
                binding.alternatives == 1 -> TextUtils.TruncateAt.END
                else -> null
            }
            if (previous?.alternatives != binding.alternatives) {
                val icon = if (binding.alternatives > 1) R.drawable.ic_ime_fan else 0
                view.setCompoundDrawablesRelativeWithIntrinsicBounds(icon, 0, 0, 0)
                view.compoundDrawablePadding = if (icon == 0) 0 else dp(4)
            }
        }
        val tight = binding.continuous && dock.geometry.foldTools
        // Only the slot number and its trailing gap are secondary on a
        // narrow candidate strip.
        if (previous?.numberEnd != binding.numberEnd || !TextUtils.equals(view.text, binding.text)) {
            view.text = if (tight && binding.numberEnd > 0) {
                SpannableString(binding.text).apply {
                    setSpan(RelativeSizeSpan(0.68f), 0, binding.numberEnd, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                }
            } else binding.text
        }
        val horizontal = dp(when {
            tight && dock.wordsFirst -> 2
            tight -> 3
            binding.primary -> 12
            binding.continuous -> 10
            else -> 14
        })
        // A word and a long sentence share one touch height.
        // Center the line inside the whole hit area. The inset background
        // already separates the pill from its neighbours.
        view.gravity = Gravity.CENTER
        view.includeFontPadding = false
        // Use the pager's exact pixel rounding, including fractional densities.
        view.minHeight = resources.getDimensionPixelSize(R.dimen.candidate_touch_height)
        if (previous?.primary != binding.primary || previous.continuous != binding.continuous ||
            previous.spellingPair != binding.spellingPair) {
            view.sizeCandidateLabel(when {
                binding.primary -> 17f
                binding.continuous -> if (tight) 14f else 16f
                else -> 15f
            })
        }
        val minWidth = when {
            binding.primary -> dp(if (tight) 48 else 80)
            binding.continuous -> dp(44)
            else -> 0
        }
        if (view.minWidth != minWidth) {
            view.minWidth = minWidth
        }
        if (
            previous == null ||
            previous.selected != binding.selected ||
            previous.primary != binding.primary ||
            previous.continuous != binding.continuous
        ) {
            view.setTextColor(
                when {
                    binding.selected || binding.primary -> view.context.skinColor(R.attr.skinStrong)
                    else -> view.context.skinColor(R.attr.skinInk)
                }
            )
            view.setBackgroundResource(
                when {
                    binding.selected && !binding.primary -> R.drawable.candidate_chip_selected
                    binding.primary && binding.continuous -> R.drawable.ime_choice
                    binding.selected || binding.primary -> R.drawable.candidate_chip_primary
                    binding.continuous -> R.drawable.candidate_chip_flat
                    else -> R.drawable.candidate_chip_secondary
                }
            )
        }
        // Applying the first word's InsetDrawable can overwrite the padding.
        // Reserve its 4 dp above and below for paint only, even on first bind.
        if (view.paddingLeft != horizontal || view.paddingRight != horizontal ||
            view.paddingTop != 0 || view.paddingBottom != 0) {
            view.setPadding(horizontal, 0, horizontal, 0)
        }
        val params = view.layoutParams as? LinearLayout.LayoutParams
        val marginEnd = if (binding.continuous) dp(0) else dp(8)
        if (params == null) {
            view.layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT,
            ).apply { this.marginEnd = marginEnd }
        } else if (params.marginEnd != marginEnd) {
            params.marginEnd = marginEnd
            view.layoutParams = params
        }
        view.alpha = 1f
        view.translationY = 0f
        view.tag = binding
        if (binding.index >= 0) {
            view.requireContainedTap(contact::observe)
            view.setOnClickListener(nativeCandidateClickListener)
        }
    }
}
