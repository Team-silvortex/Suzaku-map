package dev.suzaku.android.ime

import android.animation.ValueAnimator
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Typeface
import android.graphics.drawable.InsetDrawable
import android.graphics.text.LineBreaker
import android.text.Layout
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
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.TextView
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin

/** Lives in the IME's own window. The selected sector has no editor side effects. */
internal class SuzakuContinuationFan(
    context: Context,
    val target: FanSource,
    val item: CandidateItem,
    private val side: SuzakuHand?,
    private val feedback: (View) -> Unit,
    private val rounds: SmartRounds?,
    private val progress: (SmartRounds) -> Unit,
    private val dismiss: () -> Unit,
    private val accept: (Int) -> Unit,
) {
    val root = LinearLayout(context).apply {
        id = R.id.continuationFan
        orientation = if (side != null) LinearLayout.HORIZONTAL else LinearLayout.VERTICAL
        isMotionEventSplittingEnabled = false
        isSaveEnabled = false
        importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
        setBackgroundResource(R.drawable.gboard_candidate_bar_bg)
        val gap = px(4)
        setPadding(gap, gap, gap, gap)
    }

    private var shown: FanSource? = null
    private var selected = 0
    private var entire = false

    init {
        display()
        rounds?.changed = {
            progress(rounds)
            display()
        }
    }

    // A single local answer never grows new sectors or another round.
    // Measure with the actual font and wrapping before attaching the view,
    // so the keyboard does not jump from a large preview to a small one.
    fun heightFor(width: Int, limit: Int): Int {
        if (width <= 0 || item.grouped || rounds != null || side != null) return limit
        fun exact(size: Int) = View.MeasureSpec.makeMeasureSpec(size, View.MeasureSpec.EXACTLY)
        root.measure(exact(width), exact(limit))
        val text = root.findViewById<TextView>(R.id.fanPreview)
        val lines = text.layout?.height ?: return limit
        val viewport = (text.parent as View).measuredHeight
        val needed = maxOf(root.px(40), lines + root.px(12))
        return limit - (viewport - needed).coerceAtLeast(0)
    }

    fun close() {
        rounds?.close()
        root.cancelPendingInputEvents()
    }

    fun back() {
        when {
            rounds?.working == true -> rounds.stop()
            rounds?.canGoBack == true -> rounds.previous()
            else -> dismiss()
        }
    }

    // A generation cannot turn a held Continue/Stop gesture into Use.
    // Keep the outer window and keyboard fixed, retire the old touch targets.
    private fun display() = with(root) {
        val source = rounds?.page ?: target
        val group = rounds?.page?.item ?: item
        val same = shown === source
        val position = if (same) selected else rounds?.initialSlot ?: source.selectedIndex
        val ring = Ring(context, source, group, position)
        if (same && entire) ring.full = true
        shown = source
        cancelPendingInputEvents()
        removeAllViews()
        val sideActions = side != null
        val gap = px(4)
        fun cells() = if (sideActions) LayoutParams(0, LayoutParams.MATCH_PARENT, 1f)
            else LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f)
        addView(ring, cells())
        val actions = LinearLayout(context).apply {
            orientation = if (sideActions) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
            isMotionEventSplittingEnabled = false
        }
        val actionSize = if (sideActions) LayoutParams(px(88), LayoutParams.MATCH_PARENT)
            else LayoutParams(LayoutParams.MATCH_PARENT, px(48))
        addView(actions, if (side == SuzakuHand.LEFT) 0 else 1, actionSize)
        fun slot(weight: Float = 1f) = if (sideActions) LayoutParams(LayoutParams.MATCH_PARENT, 0, weight)
            else LayoutParams(0, LayoutParams.MATCH_PARENT, weight)

        fun action(viewId: Int, label: Int, listener: (Button) -> Unit) {
            val button = Button(context).apply {
                id = viewId
                isAllCaps = false
                minWidth = 0
                minHeight = 0
                maxLines = 1
                filterTouchesWhenObscured = true
                requireContainedTap()
                val face = if (viewId == R.id.fanApply) R.drawable.candidate_chip_primary else R.drawable.tool_button_bg
                background = InsetDrawable(context.getDrawable(face), gap / 2)
                setPadding(gap, 0, gap, 0)
                setTextColor(context.skinColor(R.attr.skinStrong))
                val maxSize = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, 14f, resources.displayMetrics)
                setAutoSizeTextTypeUniformWithConfiguration(px(10), maxSize.roundToInt().coerceAtLeast(px(10) + 1),
                    1, TypedValue.COMPLEX_UNIT_PX)
                setText(label)
                if (viewId == R.id.fanStop) contentDescription = context.getString(R.string.round_stop)
                if (viewId == R.id.fanContinue && rounds != null) {
                    val whole = rounds.origin.draft.workspace?.fullFor != null
                    val request = if (whole) R.string.round_reason_full else R.string.round_reason
                    contentDescription = context.getString(request, rounds.round + 1)
                }
                setOnClickListener {
                    if (isShown && isEnabled && isAttachedToWindow && ring.isAttachedToWindow) {
                        selected = group.slots[ring.index]
                        entire = ring.full
                        listener(this)
                    }
                }
            }
            // Keep Continue and Use in their own columns even if the next
            // round has a single answer and no Full text button.
            val back = viewId == R.id.fanCancel || viewId == R.id.fanPrevious
            actions.addView(button, slot(if (rounds != null && !group.grouped && back) 2f else 1f))
        }
        if (rounds?.canGoBack == true && !rounds.working) {
            action(R.id.fanPrevious, R.string.round_back) { rounds.previous() }
        } else action(R.id.fanCancel, android.R.string.cancel) { dismiss() }
        if (group.grouped) action(R.id.fanExpand, if (ring.full) R.string.fan_back else R.string.fan_full) {
            ring.full = !ring.full
            it.setText(if (ring.full) R.string.fan_back else R.string.fan_full)
        }
        if (rounds?.working == true) {
            action(R.id.fanStop, R.string.assistant_stop) { rounds.stop() }
            // Stop replaces Continue. Nothing can be adopted while waiting.
            actions.addView(FrameLayout(context).apply {
                val indicator = ProgressBar(context, null, android.R.attr.progressBarStyleSmall)
                indicator.indeterminateTintList = android.content.res.ColorStateList.valueOf(context.skinColor(R.attr.skinStrong))
                indicator.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
                addView(indicator, FrameLayout.LayoutParams(px(20), px(20), Gravity.CENTER))
            }, slot())
        } else {
            if (rounds != null && source is SmartChoices) {
                action(R.id.fanContinue, R.string.round_write) {
                    feedback(it)
                    rounds.more(source, selected)
                }
            }
            action(R.id.fanApply, R.string.fan_apply) {
                if (rounds == null || source is SmartChoices && rounds.accepts(source)) accept(selected)
            }
        }
    }

    /** Sector labels and touches share one coordinate system in every layout. */
    private inner class Ring(
        context: Context, private val target: FanSource, private val item: CandidateItem, position: Int,
    ) : FrameLayout(context) {
        private val accent = context.skinColor(R.attr.skinAccent)
        private val tint = context.skinColor(R.attr.skinTint)
        private val railColor = context.skinColor(R.attr.skinBorder)
        private val stopColor = context.skinColor(R.attr.skinSecondary)
        private val grip = context.skinColor(R.attr.skinOnAccent)
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
        private val bounds = RectF()
        private val rail = RectF()
        private var thumbAngle: Double? = null
        private val preview = TextView(context).apply {
            id = R.id.fanPreview
            includeFontPadding = false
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
        private val numbers = SuzakuContinuations.sectorNumbers(labels)
        private val numberPaint = Paint()
        private val singleContinuation = if (item.grouped) 0 else (target as? SmartChoices)?.continuedFrom ?: 0
        // A third choice can make the group stem much shorter than the
        // opening shared by the first two. Use the full, untrimmed cue.
        private val endingStart: Int
            get() = if (item.grouped) target.labels[item.slots[index]].length - labels[index].length
                else singleContinuation
        private val arc = FanArc(0f, 0f, labels.size)
        private var positionPreview = true
        private var reader: ValueAnimator? = null
        private val beginReading = Runnable {
            if ((full && singleContinuation == 0) || !isShown || !isAttachedToWindow || windowVisibility != VISIBLE ||
                !ValueAnimator.areAnimatorsEnabled() ||
                context.getSystemService(AccessibilityManager::class.java)?.isTouchExplorationEnabled == true
            ) return@Runnable
            // One clock for the selected cue and the unabridged sentence.
            // Inactive sectors stay still while a long ending reads through once.
            val cue = if (item.grouped) getChildAt(index) as TextView else null
            val cueDistance = cue?.let { ((it.layout?.height ?: 0) - it.height).coerceAtLeast(0) } ?: 0
            val origin = hub.scrollY
            val distance = (preview.height - hub.height - origin).coerceAtLeast(0)
            if (distance == 0 && cueDistance == 0) return@Runnable
            reader = ValueAnimator.ofFloat(0f, 1f).apply {
                duration = maxOf(900L, distance * 1450L / preview.lineHeight.coerceAtLeast(1),
                    cueDistance * 1450L / (cue?.lineHeight ?: 1).coerceAtLeast(1))
                interpolator = LinearInterpolator()
                addUpdateListener {
                    val t = it.animatedFraction
                    hub.scrollTo(0, origin + (distance * t).roundToInt())
                    cue?.scrollTo(0, (cueDistance * t).roundToInt())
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
        var index = item.slots.indexOf(position).coerceAtLeast(0)
            private set
        var full = !item.grouped
            set(value) {
                field = value
                dragging = false
                thumbAngle = null
                refresh()
            }

        init {
            id = R.id.fanArc
            setWillNotDraw(false)
            labels.forEachIndexed { i, cue ->
                addView(TextView(context).apply {
                    text = numbers[i] ?: cue.trimEnd { it in ".,;!?。，、！？； " }.ifEmpty { cue }
                    breakStrategy = LineBreaker.BREAK_STRATEGY_BALANCED
                    contentDescription = target.labels[item.slots[i]]
                    gravity = Gravity.CENTER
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
            if (rounds?.working == true) {
                selected = item.slots[next]
                entire = full
                rounds.stop()
                return
            }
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
                if (i == index) label.maxLines = Int.MAX_VALUE
                label.ellipsize = if (i == index) null else TextUtils.TruncateAt.END
                label.setTextColor(context.skinColor(if (i == index) R.attr.skinOnAccent else R.attr.skinInk))
                label.setTypeface(null, if (i == index) Typeface.BOLD else Typeface.NORMAL)
                val scale = if (i == index) 1.16f else 1f
                label.animate().cancel()
                if (label.isLaidOut && !full && ValueAnimator.areAnimatorsEnabled()) {
                    label.animate().scaleX(scale).scaleY(scale).setDuration(110L).start()
                } else {
                    label.scaleX = scale
                    label.scaleY = scale
                }
            }
            val whole = target.labels[item.slots[index]]
            // Balancing the paragraph can split an otherwise fitting
            // time across two lines in the one-line wheel viewport.
            preview.breakStrategy = if (full) LineBreaker.BREAK_STRATEGY_BALANCED else LineBreaker.BREAK_STRATEGY_SIMPLE
            preview.text = SpannableString(whole).apply {
                setSpan(ForegroundColorSpan(context.skinColor(R.attr.skinStrong)), endingStart, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
            requestLayout()
            invalidate()
        }

        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
            val w = MeasureSpec.getSize(widthMeasureSpec)
            val h = MeasureSpec.getSize(heightMeasureSpec)
            setMeasuredDimension(w, h)
            val r = minOf(w / 2f, h.toFloat(), px(202).toFloat()) - px(6)
            val band = (r * 0.34f).coerceIn(px(46).toFloat(), px(62).toFloat())
            arc.radius = r.coerceAtLeast(1f)
            arc.inner = (r - band).coerceAtLeast(1f)
            arc.railWidth = minOf(arc.inner * 0.30f, px(28).toFloat())
            val radius = (arc.radius + arc.inner) / 2
            val center = w / 2f
            val bottom = h - px(3).toFloat()
            bounds.set(center - radius, bottom - radius, center + radius, bottom + radius)
            rail.set(center - arc.track, bottom - arc.track, center + arc.track, bottom + arc.track)
            fun exact(size: Float) = MeasureSpec.makeMeasureSpec(size.roundToInt().coerceAtLeast(1), MeasureSpec.EXACTLY)
            if (!full) {
                val chord = (2 * radius * sin(Math.PI / (2 * labels.size))).toFloat()
                val limit = minOf(band, chord - px(3))
                // Near the crown there is room across the arc. Diagonal cues
                // need a smaller box so the magnified text stays in its sector.
                for (i in labels.indices) {
                    val label = getChildAt(i) as TextView
                    val top = abs(cos(arc.angle(i))) < 0.01
                    val width = if (top) minOf(chord * 0.75f, band * 1.5f) else limit * 0.75f
                    val height = limit * 0.58f
                    val size = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP,
                        if (index == i) 13f else 12f, resources.displayMetrics)
                    // Keep a pair of full-width characters together even on
                    // narrow arcs. A single glyph per line doubles the time
                    // taken to read the selected ending at large font scales.
                    val pair = maxOf(px(10).toFloat(), (width - px(2)) / 2f)
                    val normal = minOf(size, height * 0.75f, pair)
                    val fitted = numbers[i]?.let { number ->
                        // Keep both times readable even on the inactive sector.
                        // Leave scrolling available if one line cannot fit.
                        numberPaint.set(label.paint)
                        val minimum = minOf(normal, px(11).toFloat())
                        val range = normal - minimum
                        minimum + range * CandidateSizing.fitLine {
                            numberPaint.textSize = minimum + range * it
                            numberPaint.measureText(number) <= width.roundToInt()
                        }
                    } ?: normal
                    if (label.textSize != fitted) label.setTextSize(TypedValue.COMPLEX_UNIT_PX, fitted)
                    // TextView.lineHeight describes the primary typeface.
                    // A fallback CJK font can have a taller baseline. Measure
                    // the actual wrapped lines, including any ellipsis.
                    val active = i == index
                    if (!active && label.maxLines != 2) label.maxLines = 2
                    val widthSpec = exact(width)
                    val natural = MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED)
                    label.measure(widthSpec, natural)
                    val layout = label.layout
                    val two = layout.lineCount > 1 && layout.getLineBottom(1) <= height
                    if (!two && !active && layout.lineCount > 1) {
                        label.maxLines = 1
                        label.measure(widthSpec, natural)
                    }
                    val visible = label.layout.getLineBottom(if (two) 1 else 0)
                    label.measure(widthSpec, exact(visible.toFloat()))
                }
            }
            // Inscribe a slightly taller rectangle inside the track. A large
            // system font still gets a whole line and Full text uses all space.
            val hubWidth = exact(if (full) w.toFloat() - px(12) else arc.hub * 1.40f)
            val room = if (full) h.toFloat() - px(8) else arc.hub * 0.68f
            hub.measure(hubWidth, exact(room))
            if (!full) {
                val text = preview.layout
                if (text.height > hub.measuredHeight) {
                    val height = endingHeight(text, hub.measuredHeight)
                    if (height in 1 until hub.measuredHeight) hub.measure(hubWidth, exact(height.toFloat()))
                }
            }
        }

        // Keep the shared lead-in when the distinguishing line still fits.
        // Jumping straight to that line on a tall wheel can skip the
        // entire scroll and leave a moving sector next to a finished hub.
        private fun openingLine(text: Layout, room: Int): Int {
            val lead = text.getLineForOffset(item.label.length)
            val change = text.getLineForOffset(endingStart)
            return if (text.getLineBottom(change) - text.getLineTop(lead) <= room) lead else change
        }

        // The first English line can be shorter than the CJK line being
        // read. Fit complete lines from the selected ending. At the end
        // of the text, use spare space for complete preceding lines.
        private fun endingHeight(text: Layout, room: Int): Int {
            var first = openingLine(text, room)
            var last = first
            while (last + 1 < text.lineCount && text.getLineBottom(last + 1) - text.getLineTop(first) <= room) {
                last++
            }
            if (last == text.lineCount - 1) {
                while (first > 0 && text.getLineBottom(last) - text.getLineTop(first - 1) <= room) first--
            }
            return text.getLineBottom(last) - text.getLineTop(first)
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
            place(hub, middle, if (full) height / 2f else base - arc.hub * 0.34f)
            val layout = preview.layout
            if (positionPreview && layout != null) {
                // Full text is an explicit request to read from the start.
                // A single continuation has no sectors. Land just before the
                // new ending, even when its 256-character request was a tail.
                val line = when {
                    singleContinuation > 0 -> (layout.getLineForOffset(singleContinuation) - 1).coerceAtLeast(0)
                    full -> 0
                    else -> openingLine(layout, hub.height)
                }
                // Clamp in pixels. Rounding the bottom offset back to the
                // previous line can leave only the shared opening visible.
                val last = (preview.height - hub.height).coerceAtLeast(0)
                hub.scrollTo(0, minOf(layout.getLineTop(line), last))
                positionPreview = false
                if (!full || singleContinuation > 0) postDelayed(beginReading, 650)
            }
        }

        override fun onDraw(canvas: Canvas) {
            if (full) return
            val step = 180f / labels.size
            paint.style = Paint.Style.STROKE
            paint.strokeCap = Paint.Cap.BUTT
            for (i in labels.indices) {
                paint.strokeWidth = arc.radius - arc.inner + if (index == i) px(6) else 0
                paint.color = if (index == i) accent else tint
                canvas.drawArc(bounds, 180 + i * step + 0.65f, step - 1.3f, false, paint)
            }
            // A continuous rail under the thumb leaves the moving text visible.
            // Release snaps the handle to the centre of the chosen sector.
            paint.strokeCap = Paint.Cap.ROUND
            paint.strokeWidth = px(3).toFloat()
            paint.color = railColor
            canvas.drawArc(rail, 182f, 176f, false, paint)
            val inset = minOf(4f, step / 5)
            paint.color = accent
            canvas.drawArc(rail, 180 + index * step + inset, step - 2 * inset, false, paint)
            paint.style = Paint.Style.FILL
            val knob = minOf(arc.railWidth * 0.34f, px(if (dragging) 10 else 8).toFloat())
            for (i in labels.indices) {
                val angle = arc.angle(i)
                paint.color = if (i == index) accent else stopColor
                canvas.drawCircle(middle - arc.track * cos(angle).toFloat(),
                    base - arc.track * sin(angle).toFloat(), knob * 0.38f, paint)
            }
            val angle = thumbAngle ?: arc.angle(index)
            val x = middle - arc.track * cos(angle).toFloat()
            val y = (base - arc.track * sin(angle).toFloat()).coerceAtMost(base - knob)
            paint.color = accent
            canvas.drawCircle(x, y, knob, paint)
            paint.color = grip
            canvas.drawCircle(x, y, knob * 0.44f, paint)
        }

        override fun dispatchTouchEvent(event: MotionEvent): Boolean {
            if (full) return super.dispatchTouchEvent(event)
            val x = event.x - middle
            val y = event.y - base
            val hit = arc.slot(x, y, if (dragging) index else null)
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    dragging = hit != null
                    thumbAngle = arc.direction(x, y)
                    start = index
                    when {
                        hit == null -> return super.dispatchTouchEvent(event)
                        hit == index -> refresh()
                        else -> select(hit)
                    }
                }
                MotionEvent.ACTION_MOVE -> if (dragging && hit != null) {
                    thumbAngle = arc.direction(x, y)
                    select(hit)
                    invalidate()
                }
                MotionEvent.ACTION_UP -> if (dragging) {
                    dragging = false
                    thumbAngle = null
                    select(hit ?: start, pulse = hit != null)
                    invalidate()
                    return true
                }
                MotionEvent.ACTION_POINTER_DOWN, MotionEvent.ACTION_CANCEL -> if (dragging) {
                    dragging = false
                    thumbAngle = null
                    select(start, pulse = false)
                    invalidate()
                    return true
                }
            }
            return dragging || super.dispatchTouchEvent(event)
        }
    }
}

private fun View.px(dp: Int) = (dp * resources.displayMetrics.density).roundToInt()
