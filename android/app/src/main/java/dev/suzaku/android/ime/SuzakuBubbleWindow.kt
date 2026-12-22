package dev.suzaku.android.ime

import android.content.Context
import android.content.Intent
import android.graphics.PixelFormat
import android.hardware.display.DisplayManager
import android.os.Build
import android.view.ContextThemeWrapper
import android.view.Display
import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.view.WindowInsets
import android.view.WindowManager
import android.widget.Button
import android.widget.FrameLayout
import android.widget.ImageButton
import kotlin.math.roundToInt

/** Only the visible control owns a window. No full-screen touch layer, text
 * connection or application focus is needed to move or use this switcher. */
internal class SuzakuBubbleWindow(
    private val service: SuzakuBubbleService,
    private val store: SuzakuImeSettingsStore,
    private val stop: () -> Unit,
) {
    private val type = WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY
    private val windowContext = if (Build.VERSION.SDK_INT >= 30) {
        val display = checkNotNull(service.getSystemService(DisplayManager::class.java)
            .getDisplay(Display.DEFAULT_DISPLAY))
        service.createDisplayContext(display).createWindowContext(type, null)
    } else service
    private val windows = checkNotNull(windowContext.getSystemService(WindowManager::class.java))
    private val root = FrameLayout(windowContext)
    private val params = WindowManager.LayoutParams(
        1, 1, type, WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
            WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL, PixelFormat.TRANSLUCENT,
    ).apply {
        gravity = Gravity.TOP or Gravity.LEFT
        title = "suzaku-map keyboard switcher"
    }
    private var attached = false
    private var expanded = false
    private var skin: SuzakuSkin? = null
    private var position = store.bubblePosition ?: BubblePosition.switcher
    private var bounds = BubbleBounds(0, 0)
    private var keyboardHeight = 0
    private var verticalMargin = 0
    private val reflow = Runnable {
        if (attached && !expanded) measureAndPlace(root.getChildAt(0), false)
    }
    private val reconfigureWindow = Runnable {
        if (attached) display(false)
    }
    private fun px(value: Int) = (value * windowContext.resources.displayMetrics.density).roundToInt()

    fun avoidKeyboard(height: Int) {
        if (keyboardHeight == height) return
        keyboardHeight = height
        if (attached && !expanded) {
            root.removeCallbacks(reflow)
            root.postOnAnimation(reflow)
        }
    }

    fun show(reconfigure: Boolean = false) {
        val next = store.bubblePosition ?: BubblePosition.switcher
        if (attached && !reconfigure && next == position && skin == activeSkin()) return
        position = next
        if (attached && reconfigure) {
            // The Service can receive the orientation before its display
            // context does. Use the new window metrics on the next frame.
            root.removeCallbacks(reconfigureWindow)
            root.postOnAnimation(reconfigureWindow)
            return
        }
        display(false)
    }

    fun hide() {
        if (!attached) return
        attached = false
        root.removeCallbacks(reflow)
        root.removeCallbacks(reconfigureWindow)
        root.cancelPendingInputEvents()
        windows.removeViewImmediate(root)
        root.removeAllViews()
    }

    private fun activeSkin() = store.appearance.resolve(service.resources.configuration.uiMode)

    private fun display(menu: Boolean) {
        root.removeCallbacks(reflow)
        root.removeCallbacks(reconfigureWindow)
        val current = activeSkin()
        skin = current
        val wrapper = ContextThemeWrapper(windowContext, current.style)
        val view = if (menu) menu(wrapper) else button(wrapper)
        expanded = menu
        root.cancelPendingInputEvents()
        root.removeAllViews()
        root.addView(view)
        measureAndPlace(view, menu)
    }

    private fun measureAndPlace(view: View, menu: Boolean) {
        val width: Int
        val height: Int
        if (Build.VERSION.SDK_INT >= 30) {
            val metrics = windows.currentWindowMetrics
            val bars = metrics.windowInsets.getInsetsIgnoringVisibility(
                WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout()
            )
            width = metrics.bounds.width() - bars.left - bars.right
            height = metrics.bounds.height() - bars.top - bars.bottom
        } else {
            val config = windowContext.resources.configuration
            width = px(config.screenWidthDp)
            height = px(config.screenHeightDp)
        }
        val pad = px(6)
        // A menu is an explicit, temporary choice. The idle bubble must
        // never cover the keys or a continuation, even in landscape.
        val covered = if (menu) 0 else keyboardHeight
        val room = (height - covered).coerceAtLeast(0)
        val fits = menu || room >= px(48)
        root.visibility = if (fits) View.VISIBLE else View.GONE
        val diameter = minOf(px(56), room).coerceAtLeast(1)
        verticalMargin = if (menu) pad else minOf(pad, (room - diameter).coerceAtLeast(0) / 2)
        params.width = minOf(if (menu) px(224) else diameter, width - 2 * pad).coerceAtLeast(1)
        val maxHeight = (height - 2 * pad).coerceAtLeast(1)
        params.height = if (menu) {
            view.measure(
                View.MeasureSpec.makeMeasureSpec(params.width, View.MeasureSpec.EXACTLY),
                View.MeasureSpec.makeMeasureSpec(maxHeight, View.MeasureSpec.AT_MOST),
            )
            view.measuredHeight.coerceIn(1, maxHeight)
        } else diameter
        bounds = BubbleBounds(
            width - params.width - 2 * pad, height - params.height - 2 * verticalMargin, covered,
        )
        place(position)
    }

    private fun place(point: BubblePosition) {
        position = point
        params.x = px(6) + bounds.left(point)
        params.y = verticalMargin + bounds.top(point)
        try {
            if (attached) {
                windows.updateViewLayout(root, params)
            } else {
                windows.addView(root, params)
                attached = true
            }
        } catch (_: WindowManager.BadTokenException) {
            stop()
        } catch (_: WindowManager.InvalidDisplayException) {
            stop()
        } catch (_: SecurityException) {
            stop()
        }
    }

    private fun button(context: Context) = ImageButton(context).apply {
        id = R.id.floatingSwitcher
        contentDescription = context.getString(R.string.bubble_open)
        setBackgroundResource(R.drawable.compact_bubble_bg)
        val emblem = android.util.TypedValue()
        check(context.theme.resolveAttribute(R.attr.skinEmblem, emblem, true))
        setImageResource(emblem.resourceId)
        val inset = px(8)
        setPadding(inset, inset, inset, inset)
        setOnTouchListener(SuzakuBubbleDrag(
            this, { position }, { bounds },
            { if (attached && this.parent === root) place(it) },
            { if (attached && this.parent === root) store.bubblePosition = it },
        ))
        setOnClickListener { if (attached && it.parent === root && !expanded) display(true) }
    }

    private fun menu(context: Context): View {
        val row = LayoutInflater.from(context).inflate(R.layout.bubble_menu, root, false)
        val action = service.imeSetupStatus().action(SuzakuShortcutService.available)
        row.findViewById<Button>(R.id.bubbleAction).setText(action.label)
        fun click(id: Int, block: () -> Unit) {
            row.findViewById<View>(id).setOnClickListener { source ->
                if (!attached || row.parent !== root || !source.isShown || !expanded) return@setOnClickListener
                display(false)
                block()
            }
        }
        click(R.id.bubbleClose) {}
        click(R.id.bubbleAction) { SuzakuImeHandoff.perform(service, action) }
        click(R.id.bubbleSettings) {
            service.startActivity(Intent(service, SuzakuPanelActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP))
        }
        click(R.id.bubbleStop, stop)
        return row
    }
}
