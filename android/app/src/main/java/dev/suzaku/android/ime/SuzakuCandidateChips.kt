package dev.suzaku.android.ime

import android.text.SpannableString
import android.text.Spanned
import android.text.TextPaint
import android.text.TextUtils
import android.text.style.RelativeSizeSpan
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.TextView

private data class CandidateChipBinding(
    val text: String,
    val primary: Boolean,
    val selected: Boolean,
    val index: Int,
    val continuous: Boolean,
    val alternatives: Int = 0,
    val countOnly: Boolean = false,
    val description: String? = null,
    val numberEnd: Int = 0,
    val spellingPair: SpellingPair? = null,
    val readingGroup: Int = 0,
    val hybrid: Boolean = false,
)

// A following word can look identical to a shorter, complete choice.
// Mark only an actual cut through the label, never a cut through padding.
// Leave editor-provided completions, the first choice and selection alone.
internal fun ViewGroup.shortCandidateTail(edge: Int, target: Int): TextView? {
    if (width <= edge) return null
    for (index in 2 until childCount step 2) {
        val chip = getChildAt(index) as? TextView ?: return null
        if (chip.right <= edge) continue
        val binding = chip.tag as? CandidateChipBinding ?: return null
        return chip.takeIf {
            binding.continuous && !binding.selected && edge - it.left in 1 until target && !it.showsWholeLine()
        }
    }
    return null
}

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
    private var besideModel = false

    fun measureWords(width: Int) {
        if (width <= 0 || width == fittedWidth) return
        fittedWidth = width
        val first = strip.getChildAt(0) as? TextView ?: return
        val primary = first.tag as? CandidateChipBinding ?: return
        if (besideModel) {
            // The local viewport is narrower but scrollable. Fit a complete
            // word before showing fragments of its neighbours.
            val pair = mutableListOf<CandidateLabel>()
            for (child in 0 until strip.childCount step 2) {
                val word = strip.getChildAt(child) as TextView
                val binding = word.tag as? CandidateChipBinding ?: continue
                val label = CandidateLabel(word, word.text, if (child == 0) 17f else 16f, minimumSp = 14f)
                if (binding.alternatives > 0) {
                    // Fit the actual lane, including the wheel icon. Keep the
                    // count at the end even if the shared opening is very long.
                    val limit = minOf(width, dp(184))
                    val ellipsis = if (binding.alternatives > 1) TextUtils.TruncateAt.START else TextUtils.TruncateAt.END
                    label.limitWidth(limit, ellipsis)
                    label.fitPreview(measurePaint, limit, countOnly = binding.countOnly)
                } else {
                    if (label.width(measurePaint, 0f) > width) {
                        // A raw reading can fill the entire viewport. Make
                        // the cut explicit so this always opens review.
                        label.limitWidth(width, TextUtils.TruncateAt.MIDDLE)
                        label.resize(label.size(0f))
                    } else label.fitScrolledWord(measurePaint, width)
                    // A whole conversion may be longer than its selectable
                    // first word. Measure the pair before giving up that tap.
                    if (child <= 2 && (primary.readingGroup > 1 || word.text.length <= 4)) {
                        pair += CandidateLabel(word, word.text, if (child == 0) 17f else 16f, minimumSp = 13f)
                    }
                }
            }
            // At 200% a clipped second segment can look exactly like the
            // first one. Fit the pair only when both retain full touch areas.
            if (pair.size == 2) {
                val separator = strip.getChildAt(1).layoutParams as LinearLayout.LayoutParams
                val room = width - separator.width - separator.marginStart - separator.marginEnd
                if (pair.sumOf { it.width(measurePaint, 0f, MIN_CHOICE_SCALE) } <= room) {
                    fitCandidateGroup(room, pair, paint = measurePaint, allowCondensed = true)
                } else {
                    for (label in pair) if (label.view.textScaleX != 1f) label.view.textScaleX = 1f
                }
            }
            return
        }
        if (primary.readingGroup == 0 && primary.spellingPair == null &&
            (!dock.wordsFirst || resources.configuration.fontScale <= 1f)
        ) return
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
        if (primary.readingGroup == 1) {
            first.sizeCandidateLabel(17f)
            CandidateLabel(second, second.text, 14f).fitScrolledWord(measurePaint, width)
            return
        }
        if (primary.readingGroup >= 2) {
            val words = mutableListOf(
                CandidateLabel(first, first.text, 17f, minimumSp = 14f),
                CandidateLabel(second, second.text, 16f, minimumSp = 14f),
            )
            if (primary.readingGroup == 3 && third != null) {
                words += CandidateLabel(third.view, third.label, 16f, minimumSp = 14f)
            } else third?.fitScrolledWord(measurePaint, width)
            fitCandidateGroup(CandidateSizing.labelBudget(width, words.size, gap), words,
                paint = measurePaint, allowCondensed = words.size == 3)
            return
        }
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

    fun render(state: CandidateRenderState, items: List<CandidateItem>, hybrid: Boolean) {
        fittedWidth = -1
        besideModel = hybrid
        val spellingPair = if (hybrid) null else state.spellingPair()
        // A few extra letters let the user compare the two spellings. Keep
        // both ranks in the accessibility labels even on a compact keyboard.
        val groupSize = items.indexOfLast { it.step != null } + 1
        val wordsFirst = hybrid || groupSize > 0 || state.parts.confirmed.isNotEmpty() ||
            dock.wordsFirst || (spellingPair != null && dock.geometry.foldTools)
        var childIndex = 0
        items.forEachIndexed { index, item ->
            if (index > 0) {
                ensureCandidateSeparator(childIndex, index < groupSize)
                childIndex += 1
            }
            val prefix = item.label.trimEnd()
            val countOnly = item.grouped && (items.getOrNull(index - 1)?.label == prefix ||
                hybrid && index == 0 && HybridCandidates.continuesLead(state, item))
            val caption = when {
                countOnly -> resources.getString(R.string.fan_more)
                item.grouped -> "$prefix…"
                else -> resources.getString(R.string.candidate_label_format, index + 1, item.label)
            }
            val description = when {
                item.step != null -> resources.getString(R.string.candidate_segment, item.label, item.step.remaining)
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
                    selected = !hybrid && state.selectedIndex in item.slots,
                    index = index,
                    continuous = true,
                    hybrid = hybrid,
                    alternatives = if (item.preview) item.slots.size else 0,
                    countOnly = countOnly,
                    description = description,
                    spellingPair = if (index < 2) spellingPair else null,
                    readingGroup = if (index < groupSize) groupSize else 0,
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

    private fun ensureCandidateSeparator(index: Int, segment: Boolean) {
        val current = strip.getChildAt(index)
        val separator = if (current != null && current !is TextView) current else {
            if (current != null) strip.removeViewAt(index)
            buildCandidateSeparator().also { strip.addView(it, index) }
        }
        val margin = dp(if (segment) 0 else if (dock.wordsFirst) 1 else 2)
        val params = separator.layoutParams as LinearLayout.LayoutParams
        if (params.marginStart != margin) {
            params.marginStart = margin
            params.marginEnd = margin
            separator.layoutParams = params
        }
    }

    private fun trimCandidateChildren(desiredCount: Int) {
        while (strip.childCount > desiredCount) {
            strip.removeViewAt(strip.childCount - 1)
        }
    }

    private fun buildCandidateSeparator(): View = View(dock.context).apply {
        layoutParams = LinearLayout.LayoutParams(dp(1), dp(22)).apply {
            gravity = Gravity.CENTER_VERTICAL
        }
        setBackgroundColor(context.skinColor(R.attr.skinBorder))
        alpha = 0.55f
    }

    fun auxiliary(text: String, primary: Boolean): TextView = TextView(dock.context).also {
        bindCandidateChip(it, CandidateChipBinding(text, primary, selected = false, index = -1, continuous = false))
    }

    // A handwriting rank is not an independent selection. Keep touch
    // bounds fixed while the visual cue and accessibility selection move.
    fun markHandwritingChoice(chip: TextView, chosen: Boolean) {
        val binding = chip.tag as CandidateChipBinding
        if (binding.selected != chosen) bindCandidateChip(chip, binding.copy(selected = chosen))
        chip.isSelected = chosen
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
            previous?.hybrid == true && !binding.hybrid ||
            previous?.spellingPair != null && binding.spellingPair == null ||
            previous != null && previous.readingGroup != binding.readingGroup) {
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
            binding.hybrid -> if (tight) 1 else 3
            binding.readingGroup > 0 && tight -> 1
            tight && dock.wordsFirst -> 2
            tight -> 3
            binding.readingGroup > 0 -> 4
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
            previous.spellingPair != binding.spellingPair || previous.readingGroup != binding.readingGroup ||
            previous.hybrid != binding.hybrid || binding.hybrid && previous.text != binding.text) {
            if (view.textScaleX != 1f) view.textScaleX = 1f
            view.sizeCandidateLabel(when {
                binding.primary -> 17f
                binding.continuous -> if (tight) 14f else 16f
                else -> 15f
            })
        }
        val minWidth = when {
            binding.hybrid -> resources.getDimensionPixelSize(R.dimen.candidate_touch_height)
            binding.readingGroup > 0 -> resources.getDimensionPixelSize(R.dimen.candidate_touch_height)
            binding.primary -> dp(if (tight) 48 else 80)
            binding.continuous -> dp(44)
            else -> 0
        }
        if (view.minWidth != minWidth) {
            view.minWidth = minWidth
        }
        if (
            previous == null ||
            previous.hybrid != binding.hybrid ||
            previous.selected != binding.selected ||
            previous.primary != binding.primary ||
            previous.continuous != binding.continuous
        ) {
            view.setTextColor(
                when {
                    binding.selected || binding.primary && !binding.hybrid -> view.context.skinColor(R.attr.skinStrong)
                    else -> view.context.skinColor(R.attr.skinInk)
                }
            )
            view.setBackgroundResource(
                when {
                    binding.hybrid -> R.drawable.candidate_chip_flat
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
