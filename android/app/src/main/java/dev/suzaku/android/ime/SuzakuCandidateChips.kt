package dev.suzaku.android.ime

import android.text.SpannableString
import android.text.Spanned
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
    val hint: Boolean = false,
)

/**
 * One strip per dock. Cache view bindings here, never an editor, a choice or a
 * connection. The service resolves a tap against its currently displayed page.
 */
internal class SuzakuCandidateChips(
    private val dock: SuzakuKeyboardDock,
    onClick: (View, Int) -> Unit,
) {
    val strip: LinearLayout = dock.findViewById(R.id.candidateStrip)
    private val resources get() = dock.resources
    private val nativeCandidateClickListener = View.OnClickListener { view ->
        val index = (view.tag as? CandidateChipBinding)?.index ?: return@OnClickListener
        onClick(view, index)
    }

    // Each pair is a choice followed by its separator, except the final choice.
    fun owns(view: View, index: Int) = index >= 0 && strip.getChildAt(2 * index) === view

    private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

    fun render(state: CandidateRenderState) {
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
                else -> null
            }
            bindCandidateChip(
                ensureCandidateChip(childIndex),
                CandidateChipBinding(
                    text = if (item.grouped) "$caption ×${item.slots.size}" else caption,
                    primary = index == 0,
                    selected = state.selectedIndex in item.slots,
                    index = index,
                    continuous = true,
                    alternatives = if (item.preview) item.slots.size else 0,
                    description = description,
                    numberEnd = if (!item.grouped && caption.endsWith(item.label)) caption.length - item.label.length else 0,
                ),
            )
            childIndex += 1
        }
        trimCandidateChildren(childIndex)
    }

    fun hint(label: Int) {
        bindCandidateChip(
            ensureCandidateChip(0),
            CandidateChipBinding(
                text = resources.getString(label),
                primary = false,
                selected = false,
                index = -1,
                continuous = false,
                hint = true,
            ),
        )
        trimCandidateChildren(1)
    }

    private fun ensureCandidateChip(index: Int): TextView {
        val current = strip.getChildAt(index)
        if (current is TextView) {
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
            marginStart = dp(2)
            marginEnd = dp(2)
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
        if (binding.alternatives > 0 || (previous?.alternatives ?: 0) > 0) {
            view.contentDescription = binding.description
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
        // Keep the words at the user's chosen scale. Only the slot number
        // and its trailing gap are secondary on a narrow candidate strip.
        if (previous?.numberEnd != binding.numberEnd || !TextUtils.equals(view.text, binding.text)) {
            view.text = if (tight && binding.numberEnd > 0) {
                SpannableString(binding.text).apply {
                    setSpan(RelativeSizeSpan(0.68f), 0, binding.numberEnd, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                }
            } else binding.text
        }
        val horizontal = dp(when {
            tight -> 3
            binding.primary -> 12
            binding.continuous -> 10
            else -> 14
        })
        // A word, a long sentence and the empty hint share one touch height.
        view.gravity = Gravity.CENTER
        // Use the pager's exact pixel rounding, including fractional densities.
        view.minHeight = resources.getDimensionPixelSize(R.dimen.candidate_touch_height)
        val vertical = dp(3)
        if (
            view.paddingLeft != horizontal ||
            view.paddingTop != vertical ||
            view.paddingRight != horizontal ||
            view.paddingBottom != vertical
        ) {
            view.setPadding(horizontal, vertical, horizontal, vertical)
        }
        if (previous?.primary != binding.primary || previous.continuous != binding.continuous ||
            previous.hint != binding.hint) {
            view.textSize = when {
                binding.hint -> 14f
                binding.primary -> 17f
                binding.continuous -> if (tight) 14f else 16f
                else -> 15f
            }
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
            previous.continuous != binding.continuous ||
            previous.hint != binding.hint
        ) {
            view.setTextColor(
                when {
                    binding.hint -> view.context.skinColor(R.attr.skinSecondary)
                    binding.selected || binding.primary -> view.context.skinColor(R.attr.skinStrong)
                    else -> view.context.skinColor(R.attr.skinInk)
                }
            )
            view.setBackgroundResource(
                when {
                    binding.hint -> R.drawable.ime_tool
                    binding.selected && !binding.primary -> R.drawable.candidate_chip_selected
                    binding.primary && binding.continuous -> R.drawable.ime_choice
                    binding.selected || binding.primary -> R.drawable.candidate_chip_primary
                    binding.continuous -> R.drawable.candidate_chip_flat
                    else -> R.drawable.candidate_chip_secondary
                }
            )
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
            view.setOnClickListener(nativeCandidateClickListener)
        } else {
            view.setOnClickListener(null)
            view.isClickable = false
        }
    }
}
