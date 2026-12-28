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
    private lateinit var count: TextView
    private var preview: SmartChoices? = null
    private var drawn: SmartChoices? = null
    private var direct = 0
    private var available = 0
    private val contact = SuzakuCandidateTouch { source ->
        if (preview == null) null else if (source === action) text else source as? TextView
    }
    var onStatus: ((View) -> Unit)? = null
    var onChoice: ((View, SmartChoices, Int, Boolean) -> Unit)? = null

    override fun onFinishInflate() {
        super.onFinishInflate()
        action = findViewById(R.id.smartAction)
        icon = findViewById(R.id.smartIcon)
        text = findViewById(R.id.smartText)
        count = findViewById(R.id.smartCount)
        others = listOf(R.id.smartSecond, R.id.smartThird).map { findViewById(it) }
        (listOf(action) + others).forEachIndexed { slot, target ->
            target.requireContainedTap(contact::observe)
            target.setOnClickListener { choose(it, slot, review = contact.needsReview(it)) }
            target.setOnLongClickListener {
                it.isPressed = false
                choose(it, slot, review = true)
                true
            }
        }
        count.requireContainedTap()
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
        drawn = preview
    }

    private fun choose(source: View, slot: Int, review: Boolean) {
        if (!source.isShown || !source.isEnabled) return
        val page = preview
        if (page == null) {
            if (source === action && !review) onStatus?.invoke(source)
        } else if (drawn === page && slot in page.labels.indices) {
            onChoice?.invoke(source, page, slot, review || !fullyVisible(page, slot))
        }
    }

    fun firstDirect(): SmartChoices? = preview?.takeIf { fullyVisible(it, 0) }

    private fun fullyVisible(page: SmartChoices, slot: Int): Boolean {
        if (slot >= direct || drawn !== page || isLayoutRequested) return false
        val label = if (slot == 0) text else others[slot - 1]
        return label.isEnabled && label.text.toString() == page.labels[slot] && label.showsWholeLine()
    }

    private fun disarm(target: View) {
        target.cancelPendingInputEvents()
        target.cancelLongPress()
        target.isPressed = false
    }

    fun bind(label: String, page: SmartChoices?, loading: Boolean, enabled: Boolean, clickable: Boolean) {
        action.isEnabled = enabled
        action.isClickable = enabled && clickable
        val showing = page != null
        if (showing != (text.maxLines == 1)) {
            action.setBackgroundResource(if (showing) R.drawable.ime_choice else R.drawable.ime_tool)
            // The 4 dp insets paint a smaller pill. Reserving them as text
            // padding too clips large glyphs and sends a short tap to review.
            action.setPadding(action.paddingLeft, 0, action.paddingRight, 0)
            text.setTextColor(context.skinColor(if (showing) R.attr.skinStrong else R.attr.skinSecondary))
            text.gravity = if (showing) Gravity.CENTER else Gravity.CENTER_VERTICAL
            if (showing) {
                text.setAutoSizeTextTypeWithDefaults(TextView.AUTO_SIZE_TEXT_TYPE_NONE)
                text.maxLines = 1
                text.sizeCandidateLabel(17f)
            } else {
                text.maxLines = 2
                text.fitControlLabel(14)
            }
        }
        icon.visibility = if (showing) GONE else VISIBLE
        if (!showing) icon.setImageResource(if (loading) R.drawable.ic_smart_stop else R.drawable.ic_smart_spark)
        text.text = label
        action.contentDescription = label
        preview = page
        layoutChoices()
    }

    private fun layoutChoices() {
        // A finger that pressed Cancel must never pick a just-arrived result.
        drawn = null
        contact.clear()
        disarm(action)
        disarm(count)
        val page = preview
        val labels = page?.labels.orEmpty()
        val gap = (count.layoutParams as LayoutParams).marginStart
        val minimum = count.layoutParams.width
        if (available > 0 && page != null && resources.configuration.fontScale > 1f) {
            val words = mutableListOf<CandidateLabel>()
            for (slot in 0..others.size) {
                if (!SmartChoiceLayout.isConversion(page, slot)) break
                words += if (slot == 0) CandidateLabel(text, labels[slot], 17f, action.paddingLeft + action.paddingRight)
                    else CandidateLabel(others[slot - 1], labels[slot], 16f)
            }
            // A long answer after the conversions still needs a review button.
            val review = if (words.size < labels.size) minimum else null
            if (words.isEmpty()) text.sizeCandidateLabel(17f)
            else fitCandidateGroup(CandidateSizing.labelBudget(available, words.size, gap, review), words, minimum)
        }
        val desired = labels.mapIndexed { slot, label ->
            if (slot > others.size || page == null || !SmartChoiceLayout.isConversion(page, slot)) 0
            else {
                val button = if (slot == 0) text else others[slot - 1]
                val padding = if (slot == 0) action.paddingLeft + action.paddingRight else 0
                val length = ceil(Layout.getDesiredWidth(label, button.paint)).toInt()
                maxOf(minimum, length + button.compoundPaddingLeft + button.compoundPaddingRight + padding)
            }
        }
        val sizes = SmartChoiceLayout.directWidths(available, desired, gap, minimum)
        direct = sizes.size
        action.isLongClickable = direct > 0
        val more = labels.size > direct
        count.visibility = if (more && available >= 2 * minimum + gap) VISIBLE else GONE
        count.text = if (more) context.getString(R.string.smart_count, labels.size) else null
        count.contentDescription = if (more) {
            resources.getQuantityString(R.plurals.smart_review, labels.size, labels.size, labels.first())
        } else null
        fun describe(slot: Int) = context.getString(R.string.smart_ranked, slot + 1, labels.size, labels[slot])
        if (page != null) {
            action.contentDescription = if (direct > 0) describe(0) else count.contentDescription
        }
        others.forEachIndexed { index, button ->
            disarm(button)
            val slot = index + 1
            if (slot < direct) {
                button.layoutParams.width = sizes[slot]
                button.text = labels[slot]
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
