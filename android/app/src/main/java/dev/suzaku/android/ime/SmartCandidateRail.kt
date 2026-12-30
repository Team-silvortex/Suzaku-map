package dev.suzaku.android.ime

import android.content.Context
import android.graphics.Canvas
import android.text.Layout
import android.util.AttributeSet
import android.view.Gravity
import android.view.View
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.math.ceil

/** Presentation only. The owner still checks the live editor, draft and
 * permission before it accepts a suggestion or opens a preview. */
internal class SmartCandidateRail(context: Context, attrs: AttributeSet?) : LinearLayout(context, attrs) {
    private lateinit var action: View
    private lateinit var icon: ImageView
    private lateinit var text: TextView
    private lateinit var others: List<TextView>
    private var optionPadding = 0
    private lateinit var count: TextView
    private var preview: SmartChoices? = null
    var drawn: SmartChoices? = null
        private set
    private var statusDrawn = false
    private var wantsClick = false
    var showingStop = false
        private set
    val holdingStop get() = showingStop && action.isPressed
    private var direct = 0
    private var available = 0
    private var leadOnly = false
    var leadFits = false
        private set
    var onLeadFitChanged: (() -> Unit)? = null
    private var multiline = false
    private val measuring = android.text.TextPaint()
    private val contact = SuzakuCandidateTouch { source ->
        if (preview == null) null else if (source === action) text else source as? TextView
    }
    var onStatus: ((View) -> Unit)? = null
    var onChoice: ((View, SmartChoices, Int, Boolean) -> Unit)? = null
    var onStep: ((View, SmartChoices, PinyinStep) -> Unit)? = null

    override fun onFinishInflate() {
        super.onFinishInflate()
        action = findViewById(R.id.smartAction)
        icon = findViewById(R.id.smartIcon)
        text = findViewById<TextView>(R.id.smartText).apply { fitControlLabel(14, maxDp = 18) }
        count = findViewById(R.id.smartCount)
        others = listOf(R.id.smartSecond, R.id.smartThird).map { findViewById(it) }
        optionPadding = others.first().paddingLeft
        (listOf(action) + others).forEachIndexed { slot, target ->
            // Finish Stop in release order, before a queued result can
            // replace the button or the other thumb can change the draft.
            target.requireContainedTap(
                wordContact = { view, event -> contact.observe(view, event) || view === action && showingStop },
                actionReady = ::matchesFrame,
            )
            target.setOnClickListener { choose(it, slot, review = contact.needsReview(it)) }
            target.setOnLongClickListener {
                it.isPressed = false
                choose(it, slot, review = true)
                true
            }
        }
        count.requireContainedTap(actionReady = ::matchesFrame)
        count.setOnClickListener { choose(it, 0, review = true) }
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val width = MeasureSpec.getSize(widthMeasureSpec)
        if (width != available) {
            available = width
            if (preview != null) layoutChoices()
        }
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
    }

    override fun dispatchDraw(canvas: Canvas) {
        super.dispatchDraw(canvas)
        val checkLead = leadOnly && direct == 1 && drawn !== preview
        drawn = preview
        if (checkLead) {
            // The available width can change on rotation or in a small window.
            // Reconcile the estimate with the same painted line Enter requires.
            val visible = firstDirect() != null
            if (visible != leadFits) {
                leadFits = visible
                post { onLeadFitChanged?.invoke() }
            }
        }
        statusDrawn = preview == null && !showingStop && wantsClick
        action.isClickable = wantsClick
    }

    // Stop is safe immediately. A retry or a word replacing it must be
    // visible both at touch-down and at activation (including TalkBack).
    private fun matchesFrame() = when {
        preview != null -> drawn === preview
        showingStop -> true
        else -> statusDrawn
    }

    private fun choose(source: View, slot: Int, review: Boolean) {
        if (!source.isShown || !source.isEnabled || !matchesFrame()) return
        val page = preview
        if (page == null) {
            if (source === action && !review) onStatus?.invoke(source)
        } else {
            val button = page.buttons.getOrNull(slot) ?: return
            val inspect = review || !fullyVisible(page, slot)
            if (button.step != null && !inspect) onStep?.invoke(source, page, button.step)
            else onChoice?.invoke(source, page, button.rank, inspect)
        }
    }

    fun firstDirect(): SmartChoices? = preview?.takeIf { fullyVisible(it, 0) }

    private fun fullyVisible(page: SmartChoices, slot: Int): Boolean {
        if (slot >= direct || drawn !== page || isLayoutRequested) return false
        val label = if (slot == 0) text else others[slot - 1]
        return label.isEnabled && label.text.toString() == page.buttons[slot].label && label.showsWholeLine()
    }

    private fun disarm(target: View) {
        target.cancelPendingInputEvents()
        target.cancelLongPress()
        target.isPressed = false
    }

    fun bind(
        label: String, page: SmartChoices?, loading: Boolean, enabled: Boolean, clickable: Boolean,
        hybrid: Boolean = false, description: String = label,
    ) {
        if (leadOnly != hybrid) {
            leadOnly = hybrid
            val density = resources.displayMetrics.density
            icon.layoutParams.width = ((if (hybrid) 22 else 32) * density).toInt()
            val inset = ((if (hybrid) 3 else 6) * density).toInt()
            icon.setPadding(inset, inset, inset, inset)
        }
        action.isEnabled = enabled
        wantsClick = enabled && clickable
        val showing = page != null
        // Separate the status from the first local word without moving
        // either target. Give the full width back to an actual answer.
        val gutter = if (hybrid && !showing) (8 * resources.displayMetrics.density).toInt() else 0
        if (text.paddingRight != gutter) text.setPadding(0, 0, gutter, 0)
        showingStop = loading && !showing
        val wrap = hybrid && page != null && !SmartChoiceLayout.isConversion(page, 0)
        if (showing != (preview != null) || multiline != wrap) {
            multiline = wrap
            action.setBackgroundResource(if (showing) R.drawable.ime_choice else R.drawable.ime_tool)
            // The 4 dp insets paint a smaller pill. Reserving them as text
            // padding too clips large glyphs and sends a short tap to review.
            action.setPadding(action.paddingLeft, 0, action.paddingRight, 0)
            text.setTextColor(context.skinColor(if (showing) R.attr.skinStrong else R.attr.skinSecondary))
            text.gravity = if (showing) Gravity.CENTER else Gravity.CENTER_VERTICAL
            if (showing && !wrap) {
                text.setAutoSizeTextTypeWithDefaults(TextView.AUTO_SIZE_TEXT_TYPE_NONE)
                text.maxLines = 1
                text.sizeCandidateLabel(17f)
            } else {
                text.maxLines = 2
                if (wrap) text.fitControlLabel(17, minDp = 13) else text.fitControlLabel(14, maxDp = 18)
            }
        }
        icon.visibility = if (showing) GONE else VISIBLE
        if (!showing) icon.setImageResource(if (loading) R.drawable.ic_smart_stop else R.drawable.ic_smart_spark)
        text.text = label
        if (page == null && text.textScaleX != 1f) text.textScaleX = 1f
        action.contentDescription = description
        preview = page
        layoutChoices(newOffer = true)
    }

    private fun layoutChoices(newOffer: Boolean = false) {
        if (newOffer) leadFits = false
        // A finger that pressed Cancel must never pick a just-arrived result.
        drawn = null
        // A child label can redraw without this parent recording a frame.
        // Publish the replacement click to accessibility with its first paint.
        if (preview != null || showingStop || !wantsClick) statusDrawn = false
        action.isClickable = wantsClick && matchesFrame()
        if (wantsClick && !action.isClickable) invalidate()
        contact.clear()
        disarm(action)
        disarm(count)
        val page = preview
        val labels = page?.labels.orEmpty()
        val buttons = page?.buttons.orEmpty()
        if (leadOnly) {
            // Only rank one occupies the reserved space. A clipped word
            // opens the wheel, exactly like a long continuation.
            count.visibility = GONE
            count.contentDescription = null
            others.forEach {
                disarm(it)
                it.visibility = GONE
                it.text = null
                it.contentDescription = null
            }
            direct = if (page != null && SmartChoiceLayout.isConversion(page, 0)) 1 else 0
            action.isLongClickable = page != null
            if (page != null) {
                var room = available - action.paddingLeft - action.paddingRight
                if (direct != 0) {
                    val word = CandidateLabel(text, text.text, 17f, minimumSp = 14f)
                    // A whole spelling matters more than a decorative star.
                    if (word.width(measuring, 1f) + icon.layoutParams.width <= room) {
                        room -= icon.layoutParams.width
                        icon.setImageResource(R.drawable.ic_smart_spark)
                        icon.visibility = VISIBLE
                    } else icon.visibility = GONE
                    text.textScaleX = 1f
                    // Keep a complete local copy when only the AI preview fits.
                    // Decide during binding so an ordinary reply needs one frame.
                    val fits = word.fitPreview(measuring, room)
                    if (newOffer) leadFits = fits
                } else {
                    icon.setImageResource(R.drawable.ic_ime_fan)
                    // Keep at least five em for the first words of an
                    // extension. A tap still opens the full preview.
                    icon.visibility = if (room - icon.layoutParams.width >= 5 * text.autoSizeMinTextSize)
                        VISIBLE else GONE
                    text.textScaleX = 1f
                }
                action.contentDescription = context.getString(R.string.hybrid_lead, labels.first())
            }
            return
        }
        val segmented = buttons.getOrNull(1)?.step != null
        val inset = if (segmented) resources.displayMetrics.density.toInt() else optionPadding
        others.forEach {
            if (it.paddingLeft != inset) it.setPadding(inset, it.paddingTop, inset, it.paddingBottom)
        }
        if (!segmented) {
            if (text.textScaleX != 1f) text.textScaleX = 1f
            others.forEach { if (it.textScaleX != 1f) it.textScaleX = 1f }
        }
        val gap = (count.layoutParams as LayoutParams).marginStart
        val minimum = count.layoutParams.width
        if (available > 0 && page != null && (segmented || resources.configuration.fontScale > 1f)) {
            val words = mutableListOf<CandidateLabel>()
            for (slot in 0..others.size) {
                val button = buttons.getOrNull(slot) ?: break
                if (!SmartChoiceLayout.isConversion(page, button.rank)) break
                val sp = if (slot == 0) 17f else 16f
                words += CandidateLabel(
                    if (slot == 0) text else others[slot - 1], button.label, sp,
                    if (slot == 0) action.paddingLeft + action.paddingRight else 0,
                    minimumSp = if (segmented) 14f else sp,
                )
            }
            // A long answer after the conversions still needs a review button.
            val review = if (words.size < buttons.size) minimum else null
            if (words.isEmpty()) text.sizeCandidateLabel(17f)
            else fitCandidateGroup(CandidateSizing.labelBudget(available, words.size, gap, review),
                words, minimum, allowCondensed = segmented && words.size == 3)
        } else if (page != null) {
            text.sizeCandidateLabel(17f)
            others.forEach { it.sizeCandidateLabel(16f) }
        }
        val desired = buttons.mapIndexed { slot, entry ->
            if (slot > others.size || page == null || !SmartChoiceLayout.isConversion(page, entry.rank)) 0
            else {
                val button = if (slot == 0) text else others[slot - 1]
                val padding = if (slot == 0) action.paddingLeft + action.paddingRight else 0
                val length = ceil(Layout.getDesiredWidth(entry.label, button.paint)).toInt()
                maxOf(minimum, length + button.compoundPaddingLeft + button.compoundPaddingRight + padding)
            }
        }
        val sizes = SmartChoiceLayout.directWidths(available, desired, gap, minimum)
        direct = sizes.size
        action.isLongClickable = direct > 0
        val more = buttons.drop(direct).any { it.step == null }
        count.visibility = if (more && available >= 2 * minimum + gap) VISIBLE else GONE
        count.text = if (more) context.getString(R.string.smart_count, labels.size) else null
        count.contentDescription = if (more) {
            resources.getQuantityString(R.plurals.smart_review, labels.size, labels.size, labels.first())
        } else null
        fun describe(slot: Int): String {
            val button = buttons[slot]
            button.step?.let { return context.getString(R.string.candidate_segment, it.label, it.remaining) }
            return context.getString(R.string.smart_ranked, button.rank + 1, labels.size, button.label)
        }
        if (page != null) {
            action.contentDescription = if (direct > 0) describe(0) else count.contentDescription
        }
        others.forEachIndexed { index, button ->
            disarm(button)
            val slot = index + 1
            if (slot < direct) {
                button.layoutParams.width = sizes[slot]
                button.text = buttons[slot].label
                button.contentDescription = describe(slot)
                button.visibility = VISIBLE
            } else {
                button.visibility = GONE
                button.text = null
                button.contentDescription = null
            }
        }
        if (page != null) requestLayout()
    }
}
