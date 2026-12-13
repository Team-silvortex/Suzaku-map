package dev.suzaku.android.ime

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.util.AttributeSet
import android.view.MotionEvent
import android.view.View

data class StrokePoint(val x: Float, val y: Float)

class SuzakuHandwriteCanvasView @JvmOverloads constructor(
    context: Context,
    attrs: AttributeSet? = null,
) : View(context, attrs) {
    private val pathPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.parseColor("#3C88D8")
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
        strokeWidth = 8f
    }

    private val guidePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.parseColor("#BCD0E8")
        style = Paint.Style.STROKE
        strokeWidth = 2f
    }

    private val paths = mutableListOf<Path>()
    private val strokes = mutableListOf<List<StrokePoint>>()
    private var currentPath = Path()
    private var currentStroke = mutableListOf<StrokePoint>()
    internal var revision = 0L
        private set
    var onStrokeFinished: ((List<List<StrokePoint>>) -> Unit)? = null
    var onStrokeStarted: (() -> Unit)? = null
    var onStrokeCancelled: (() -> Unit)? = null

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val midY = height / 2f
        canvas.drawLine(0f, midY, width.toFloat(), midY, guidePaint)
        paths.forEach { canvas.drawPath(it, pathPaint) }
        canvas.drawPath(currentPath, pathPaint)
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        if (!isEnabled) return false
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                revision++
                parent?.requestDisallowInterceptTouchEvent(true)
                currentPath = Path().apply { moveTo(event.x, event.y) }
                currentStroke = mutableListOf(StrokePoint(event.x, event.y))
                onStrokeStarted?.invoke()
                postInvalidateOnAnimation()
                return true
            }
            MotionEvent.ACTION_MOVE -> {
                if (currentStroke.isEmpty()) return false
                for (index in 0 until event.historySize) {
                    appendPoint(event.getHistoricalX(index), event.getHistoricalY(index))
                }
                appendPoint(event.x, event.y)
                postInvalidateOnAnimation()
                return true
            }
            MotionEvent.ACTION_CANCEL -> {
                if (currentStroke.isEmpty()) return false
                cancelPendingStroke()
                return true
            }
            MotionEvent.ACTION_UP -> {
                if (currentStroke.isEmpty()) return false
                appendPoint(event.x, event.y)
                paths.add(currentPath)
                strokes.add(currentStroke.toList())
                resetCurrentStroke()
                onStrokeFinished?.invoke(strokes.map { it.toList() })
                performClick()
                return true
            }
        }
        return super.onTouchEvent(event)
    }

    override fun performClick(): Boolean {
        super.performClick()
        return true
    }

    fun clearCanvas() {
        revision++
        paths.clear()
        strokes.clear()
        resetCurrentStroke()
    }

    // A finished stroke can still have recognition waiting on the main queue.
    // Invalidate it even if the same drawer is reopened before that queue drains.
    internal fun cancelPendingStroke() {
        revision++
        if (currentStroke.isNotEmpty()) resetCurrentStroke()
        onStrokeCancelled?.invoke()
    }

    private fun resetCurrentStroke() {
        if (currentStroke.isNotEmpty()) parent?.requestDisallowInterceptTouchEvent(false)
        currentPath = Path()
        currentStroke.clear()
        postInvalidateOnAnimation()
    }

    fun strokeGroups(): List<List<StrokePoint>> = strokes.map { it.toList() }

    private fun appendPoint(x: Float, y: Float) {
        val previous = currentStroke.lastOrNull()
        if (previous?.x == x && previous.y == y) {
            return
        }
        currentPath.lineTo(x, y)
        currentStroke.add(StrokePoint(x, y))
    }
}
