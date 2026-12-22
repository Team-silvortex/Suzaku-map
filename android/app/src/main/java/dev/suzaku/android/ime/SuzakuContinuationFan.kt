package dev.suzaku.android.ime

import android.animation.ValueAnimator
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Typeface
import android.graphics.text.LineBreaker
import android.text.SpannableString
import android.text.Spanned
import android.text.TextUtils
import android.text.style.ForegroundColorSpan
import android.util.TypedValue
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.accessibility.AccessibilityManager
import android.view.animation.LinearInterpolator
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.LinearLayout.LayoutParams
import android.widget.ScrollView
import android.widget.TextView
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin

/** Lives in the IME's own window. The selected sector has no editor side effects. */
internal class SuzakuContinuationFan(
    context: Context,
    val target: CandidateRenderState,
    val item: CandidateItem,
    side: SuzakuHand?,
    private val feedback: (View) -> Unit,
    dismiss: () -> Unit,
    accept: (CandidateIntent.Choose) -> Unit,
) {
    val root = LinearLayout(context).apply {
        val sideActions = side != null
        val ring = Ring(context)
        id = R.id.continuationFan
        orientation = if (sideActions) LinearLayout.HORIZONTAL else LinearLayout.VERTICAL
        isMotionEventSplittingEnabled = false
        isSaveEnabled = false
        importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
        setBackgroundResource(R.drawable.gboard_candidate_bar_bg)
        val gap = px(4)
        setPadding(gap, gap, gap, gap)
        fun cells() = if (sideActions) LayoutParams(0, LayoutParams.MATCH_PARENT, 1f)
            else LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f)
        addView(ring, cells())
        val actions = LinearLayout(context).apply {
            orientation = if (sideActions) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
            isMotionEventSplittingEnabled = false
        }
        val actionSize = if (sideActions) LayoutParams(px(88), LayoutParams.MATCH_PARENT)
            else LayoutParams(LayoutParams.MATCH_PARENT, px(48))
        addView(actions, if (side == SuzakuHand.LEFT) 0 else -1, actionSize)
        fun action(viewId: Int, label: Int, listener: (Button) -> Unit) {
            val button = Button(context).apply {
                id = viewId
                isAllCaps = false
                minWidth = 0
                minHeight = 0
                setPadding(0, 0, 0, 0)
                setBackgroundResource(if (viewId == R.id.fanApply) R.drawable.candidate_chip_primary else R.drawable.tool_button_bg)
                setTextColor(context.skinColor(R.attr.skinStrong))
                textSize = 14f
                setText(label)
                setOnClickListener { if (isShown && isEnabled) listener(this) }
            }
            actions.addView(button, (if (sideActions) LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f)
                else LayoutParams(0, LayoutParams.MATCH_PARENT, 1f)).apply {
                setMargins(gap / 2, gap / 2, gap / 2, gap / 2)
            })
        }
        action(R.id.fanCancel, android.R.string.cancel) { dismiss() }
        if (item.grouped) action(R.id.fanExpand, R.string.fan_full) {
            ring.full = !ring.full
            it.setText(if (ring.full) R.string.fan_back else R.string.fan_full)
        }
        action(R.id.fanApply, R.string.fan_apply) {
            target.choose(item.slots[ring.index])?.let(accept)
        }
    }

    /** Sector labels and touches share one coordinate system in every layout. */
    private inner class Ring(context: Context) : FrameLayout(context) {
        private val accent = context.skinColor(R.attr.skinAccent)
        private val tint = context.skinColor(R.attr.skinTint)
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
        private val bounds = RectF()
        private val preview = TextView(context).apply {
            id = R.id.fanPreview
            breakStrategy = LineBreaker.BREAK_STRATEGY_BALANCED
            gravity = Gravity.CENTER
            setTextColor(context.skinColor(R.attr.skinInk))
            textSize = 15f
            isSaveEnabled = false
            accessibilityLiveRegion = ACCESSIBILITY_LIVE_REGION_POLITE
        }
        private val hub = object : ScrollView(context) {
            override fun dispatchTouchEvent(event: MotionEvent): Boolean {
                if (event.actionMasked == MotionEvent.ACTION_DOWN) stopReading()
                return super.dispatchTouchEvent(event)
            }
        }.apply {
            isFillViewport = true
            isSaveEnabled = false
            addView(preview)
        }
        private val labels = if (item.grouped) SuzakuContinuations.cues(item, target.labels) else emptyList()
        private val arc = FanArc(0f, 0f, labels.size)
        private var positionPreview = true
        private var reader: ValueAnimator? = null
        private val beginReading = Runnable {
            if (full || !isShown || !isAttachedToWindow || windowVisibility != VISIBLE ||
                !ValueAnimator.areAnimatorsEnabled() ||
                context.getSystemService(AccessibilityManager::class.java)?.isTouchExplorationEnabled == true
            ) return@Runnable
            // One clock for the selected cue and the unabridged sentence.
            // Inactive sectors stay still while a long ending reads through once.
            val cue = getChildAt(index) as TextView
            val cueDistance = ((cue.layout?.height ?: 0) - cue.height).coerceAtLeast(0)
            val origin = hub.scrollY
            val distance = (preview.height - hub.height - origin).coerceAtLeast(0)
            if (distance == 0 && cueDistance == 0) return@Runnable
            reader = ValueAnimator.ofFloat(0f, 1f).apply {
                duration = maxOf(900L, distance * 1450L / preview.lineHeight.coerceAtLeast(1),
                    cueDistance * 1450L / cue.lineHeight.coerceAtLeast(1))
                interpolator = LinearInterpolator()
                addUpdateListener {
                    val t = it.animatedFraction
                    hub.scrollTo(0, origin + (distance * t).roundToInt())
                    cue.scrollTo(0, (cueDistance * t).roundToInt())
                }
                start()
            }
        }

        private fun stopReading() {
            removeCallbacks(beginReading)
            reader?.cancel()
            reader = null
        }

        override fun onWindowVisibilityChanged(visibility: Int) {
            if (visibility != VISIBLE) stopReading()
            super.onWindowVisibilityChanged(visibility)
        }

        override fun onDetachedFromWindow() {
            stopReading()
            super.onDetachedFromWindow()
        }

        private var dragging = false
        private var start = 0
        private val middle get() = width / 2f
        private val base get() = height.toFloat() - px(3)
        var index = item.slots.indexOf(target.selectedIndex).coerceAtLeast(0)
            private set
        var full = !item.grouped
            set(value) {
                field = value
                dragging = false
                refresh()
            }

        init {
            id = R.id.fanArc
            setWillNotDraw(false)
            labels.forEachIndexed { i, cue ->
                addView(TextView(context).apply {
                    text = cue.trimEnd { it in ".,;!?。，、！？； " }.ifEmpty { cue }
                    breakStrategy = LineBreaker.BREAK_STRATEGY_BALANCED
                    contentDescription = target.labels[item.slots[i]]
                    gravity = Gravity.CENTER
                    setAutoSizeTextTypeUniformWithConfiguration(11, 14, 1, TypedValue.COMPLEX_UNIT_SP)
                    maxLines = 2
                    ellipsize = TextUtils.TruncateAt.END
                    includeFontPadding = false
                    isSaveEnabled = false
                    setOnClickListener { if (isShown && !full) { if (i == index) refresh() else select(i) } }
                })
            }
            addView(hub)
            refresh()
        }

        private fun select(next: Int, pulse: Boolean = true) {
            if (index == next) return
            index = next
            refresh()
            if (pulse) feedback(this)
        }

        private fun refresh() {
            stopReading()
            positionPreview = true
            for (i in labels.indices) {
                val label = getChildAt(i) as TextView
                label.visibility = if (full) GONE else VISIBLE
                label.isSelected = i == index
                label.scrollTo(0, 0)
                label.maxLines = if (i == index) Int.MAX_VALUE else 2
                label.ellipsize = if (i == index) null else TextUtils.TruncateAt.END
                label.setTextColor(context.skinColor(if (i == index) R.attr.skinOnAccent else R.attr.skinInk))
                label.setTypeface(null, if (i == index) Typeface.BOLD else Typeface.NORMAL)
            }
            val whole = target.labels[item.slots[index]]
            val shared = if (item.grouped) item.label.length else 0
            preview.text = SpannableString(whole).apply {
                setSpan(ForegroundColorSpan(context.skinColor(R.attr.skinStrong)), shared, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
            requestLayout()
            invalidate()
        }

        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
            val w = MeasureSpec.getSize(widthMeasureSpec)
            val h = MeasureSpec.getSize(heightMeasureSpec)
            setMeasuredDimension(w, h)
            val r = minOf(w / 2f, h.toFloat(), px(202).toFloat()) - px(4)
            val band = (r * 0.40f).coerceIn(px(48).toFloat(), px(70).toFloat())
            arc.radius = r.coerceAtLeast(1f)
            arc.inner = (r - band).coerceAtLeast(1f)
            paint.strokeWidth = band
            val radius = (arc.radius + arc.inner) / 2
            val center = w / 2f
            val bottom = h - px(3).toFloat()
            bounds.set(center - radius, bottom - radius, center + radius, bottom + radius)
            fun exact(size: Float) = MeasureSpec.makeMeasureSpec(size.roundToInt().coerceAtLeast(1), MeasureSpec.EXACTLY)
            if (!full) {
                val chord = (2 * radius * sin(Math.PI / (2 * labels.size))).toFloat()
                val limit = minOf(band, chord - px(3))
                // A label fits in a disc wholly inside its own sector, even at
                // diagonal angles. The center preview keeps the unabridged text.
                for (i in labels.indices) getChildAt(i).measure(exact(limit * 0.82f), exact(limit * 0.57f))
            }
            hub.measure(
                exact(if (full) w.toFloat() - px(12) else arc.inner * 1.5f),
                exact(if (full) h.toFloat() - px(8) else arc.inner * 0.60f),
            )
        }

        override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
            fun place(view: View, cx: Float, cy: Float) {
                val x = (cx - view.measuredWidth / 2f).roundToInt()
                val y = (cy - view.measuredHeight / 2f).roundToInt()
                view.layout(x, y, x + view.measuredWidth, y + view.measuredHeight)
            }
            if (!full) for (i in labels.indices) {
                val angle = arc.angle(i)
                place(getChildAt(i), middle - bounds.width() / 2 * cos(angle).toFloat(),
                    base - bounds.height() / 2 * sin(angle).toFloat())
            }
            place(hub, middle, if (full) height / 2f else base - hub.measuredHeight / 2f)
            val layout = preview.layout
            if (positionPreview && layout != null) {
                // Initially reveal the divergence. Full view starts at the beginning.
                val line = if (full) 0 else layout.getLineForOffset(item.label.length)
                val last = (preview.height - hub.height).coerceAtLeast(0)
                val origin = minOf(layout.getLineTop(line), (last - preview.lineHeight).coerceAtLeast(0))
                hub.scrollTo(0, origin)
                positionPreview = false
                if (!full) postDelayed(beginReading, 650)
            }
        }

        override fun onDraw(canvas: Canvas) {
            if (full) return
            val step = 180f / labels.size
            for (i in labels.indices) {
                paint.color = if (index == i) accent else tint
                canvas.drawArc(bounds, 180 + i * step + 0.65f, step - 1.3f, false, paint)
            }
        }

        override fun dispatchTouchEvent(event: MotionEvent): Boolean {
            if (full) return super.dispatchTouchEvent(event)
            val hit = arc.slot(event.x - middle, event.y - base)
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    dragging = hit != null
                    start = index
                    when {
                        hit == null -> return super.dispatchTouchEvent(event)
                        hit == index -> refresh()
                        else -> select(hit)
                    }
                }
                MotionEvent.ACTION_MOVE -> if (dragging && hit != null) select(hit)
                MotionEvent.ACTION_UP -> if (dragging) {
                    dragging = false
                    select(hit ?: start, pulse = hit != null)
                    return true
                }
                MotionEvent.ACTION_POINTER_DOWN, MotionEvent.ACTION_CANCEL -> if (dragging) {
                    dragging = false
                    select(start, pulse = false)
                    return true
                }
            }
            return dragging || super.dispatchTouchEvent(event)
        }
    }
}

private fun View.px(dp: Int) = (dp * resources.displayMetrics.density).roundToInt()
