package dev.suzaku.android.ime

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.util.AttributeSet
import android.util.TypedValue
import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.widget.Button
import android.widget.FrameLayout
import android.widget.ScrollView
import android.widget.TextView

/** Let the destination and trigger share the first screen. Preserve
 * system text sizes when they fit and keep long addresses scrollable. */
internal class SmartApprovalScroll(context: Context, attrs: AttributeSet) : ScrollView(context, attrs) {
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
        val service = findViewById<TextView>(R.id.smartApprovalService)
        if (measuredHeight == 0 || service.visibility != VISIBLE) return
        val trigger = findViewById<TextView>(R.id.smartApprovalMessage)
        val title = findViewById<TextView>(R.id.smartApprovalTitle)
        val required = title.measuredHeight + service.measuredHeight + trigger.measuredHeight
        val compact = resources.displayMetrics.density * 18f
        if (required <= measuredHeight || service.textSize <= compact) return
        service.setTextSize(TypedValue.COMPLEX_UNIT_PX, compact)
        trigger.setTextSize(TypedValue.COMPLEX_UNIT_PX, compact)
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
    }
}

/** An explicit user gesture on the typing rail. This surface has no draft,
 * network or chat access. Read and recheck the exact service on the BYOK worker. */
internal class SmartApproval(
    private val host: SuzakuKeyboardDock,
    private val live: () -> Boolean,
    private val close: () -> Unit,
    private val setup: () -> Unit,
    private val activate: () -> Unit,
) {
    private val app = host.context.applicationContext
    private val main = Handler(Looper.getMainLooper())
    private val generation = SmartRequests.version
    private val surface = LayoutInflater.from(host.context).inflate(R.layout.smart_approval, host, false)
    private val message = surface.findViewById<TextView>(R.id.smartApprovalMessage)
    private val confirm = surface.findViewById<Button>(R.id.smartApprovalConfirm)
    private val cancel = surface.findViewById<Button>(R.id.smartApprovalCancel)
    private val panel = host.findViewById<View>(R.id.imePanel)

    private data class Proposal(
        val entry: ModelCredentialStore.Entry,
        val profile: ByokProfile,
    )

    private sealed interface Review {
        class Ready(val proposal: Proposal) : Review
        class Setup(val reason: Int) : Review
    }

    private fun read(): Review {
        val services = ByokServices.read(app)
        check(services.smart == null)
        val slot = services.slots.singleOrNull() ?: return Review.Setup(
            if (services.slots.isEmpty()) R.string.smart_start_key else R.string.smart_start_choose,
        )
        val entry = checkNotNull(ModelCredentialStore(app, slot).entry())
        val profile = services.typingProposal(entry, ByokDefaults(app, slot).read(entry))
        return if (profile.valid) Review.Ready(Proposal(entry, profile))
               else Review.Setup(R.string.smart_start_model)
    }

    fun show() {
        // Use the current keyboard bounds, never grow the window or focus a new editor.
        val width = host.width - host.paddingLeft - host.paddingRight
        val height = host.height - host.paddingTop - host.paddingBottom
        if (width <= 0 || height <= 0 || !panel.isShown) return close()
        // Preserve the measured key rows. Neither a second finger nor an
        // accessibility service should be able to act through this review.
        panel.visibility = View.INVISIBLE
        // Replace the hidden panel's canvas, including on transparent IME windows.
        surface.setBackgroundColor(host.context.skinColor(R.attr.skinCanvas))
        surface.accessibilityPaneTitle = host.context.getString(R.string.byok_smart_enable)
        confirm.requireContainedTap()
        cancel.setOnClickListener { if (surface.parent === host) close() }
        host.addView(surface, FrameLayout.LayoutParams(width, height, Gravity.CENTER))
        byokWorker.execute {
            val review = runCatching { read() }.getOrElse { Review.Setup(R.string.credential_unavailable) }
            main.post {
                if (!current()) {
                    if (surface.parent === host) close()
                    return@post
                }
                when (review) {
                    is Review.Setup -> {
                        message.setText(review.reason)
                        confirm.setText(if (review.reason == R.string.smart_start_choose)
                            R.string.smart_start_select else R.string.smart_start_setup)
                        confirm.setOnClickListener {
                            if (current()) {
                                close()
                                setup()
                            }
                        }
                    }
                    is Review.Ready -> offer(review.proposal)
                }
                confirm.visibility = View.VISIBLE
            }
        }
    }

    private fun current(): Boolean = surface.parent === host && surface.isShown &&
        generation % 2L == 0L && generation == SmartRequests.version && live()

    private fun offer(proposal: Proposal) {
        val profile = proposal.profile
        val context = host.context
        surface.findViewById<TextView>(R.id.smartApprovalTitle).setText(R.string.smart_start_title)
        surface.findViewById<TextView>(R.id.smartApprovalService).apply {
            text = context.getString(R.string.smart_start_destination, proposal.entry.endpoint, profile.model)
            visibility = View.VISIBLE
        }
        val trigger = if (profile.typing.automatic) R.string.smart_start_auto else R.string.smart_start_manual
        message.setText(trigger)
        surface.findViewById<TextView>(R.id.smartApprovalTuning).apply {
            text = context.describeTyping(profile)
            visibility = View.VISIBLE
        }
        surface.findViewById<TextView>(R.id.smartApprovalScope).visibility = View.VISIBLE
        confirm.setText(if (profile.typing.automatic) R.string.smart_start_confirm_auto
            else R.string.smart_start_confirm_manual)
        confirm.setOnClickListener {
            if (!current() || !confirm.isEnabled) return@setOnClickListener
            confirm.isEnabled = false
            cancel.isEnabled = false
            byokWorker.execute {
                val saved = runCatching {
                    check(generation == SmartRequests.version && (read() as? Review.Ready)?.proposal == proposal)
                    AssistantAccess.smart(app).enable(proposal.entry, profile.model, profile.protocol, null, profile.typing)
                }.isSuccess
                main.post {
                    if (saved && SmartRequests.version == generation + 2) {
                        SmartRequests.selectLocal(app, false)
                        activate()
                    } else if (surface.parent === host) {
                        message.setText(R.string.smart_start_changed)
                        confirm.visibility = View.GONE
                        cancel.isEnabled = true
                    }
                }
            }
        }
    }

    fun dismiss() {
        if (surface.parent !== host) return
        host.removeView(surface)
        if (panel.visibility == View.INVISIBLE) panel.visibility = View.VISIBLE
    }
}
