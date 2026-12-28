package dev.suzaku.android.ime

import android.animation.LayoutTransition
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

/** One canvas, its recognition revision and the choices drawn for that revision.
 * The owner supplies a field generation only while this tool is active. */
internal class SuzakuHandwritingPanel(val drawer: View) {
    private val handwriteStatus: TextView = drawer.findViewById(R.id.handwriteStatus)
    private val handwriteCanvas: SuzakuHandwriteCanvasView = drawer.findViewById(R.id.handwriteCanvas)
    private val handwriteCandidateStrip: LinearLayout = drawer.findViewById(R.id.handwriteCandidateStrip)
    private val handwriteApplyButton: Button = drawer.findViewById(R.id.handwriteApplyButton)
    private val handwriteClearButton: Button = drawer.findViewById(R.id.handwriteClearButton)
    private val captions get() = drawer.resources
    private var selected: String? = null

    fun bind(
        heightDp: Int,
        chips: SuzakuCandidateChips,
        field: () -> Long?,
        onSelect: (String) -> Boolean,
        onApply: (String) -> Unit,
    ) {
        styleDrawerAction(handwriteApplyButton)
        styleDrawerAction(handwriteClearButton)
        handwriteCandidateStrip.layoutTransition = buildStripTransition()
        handwriteCanvas.layoutParams.height =
            ((heightDp - 69).coerceIn(68, 242) * captions.displayMetrics.density).toInt()

        fun select(seed: String, auto: Boolean): Boolean {
            val generation = field() ?: return false
            selected = seed
            if (!onSelect(seed) || generation != field()) return false
            val count = handwriteCandidateStrip.childCount
            handwriteStatus.text = when {
                auto -> captions.getString(R.string.handwrite_status_auto, seed)
                count > 1 -> captions.getQuantityString(R.plurals.handwrite_status_ready_count, count, count, seed)
                else -> captions.getString(R.string.handwrite_status_ready, seed)
            }
            return true
        }

        fun showChoices(seeds: List<String>, generation: Long) {
            val strip = handwriteCandidateStrip
            strip.removeAllViews()
            if (seeds.isEmpty()) {
                forgetSelection()
                return
            }
            seeds.forEachIndexed { index, seed ->
                val chip = chips.auxiliary(
                    seed, primary = index == 0, selected = seed == selected, animateAppearance = true,
                )
                chip.setOnClickListener {
                    // A disappearing chip can retain its parent during a strip transition.
                    if (generation != field() || strip.getChildAt(index) !== it) return@setOnClickListener
                    if (select(seed, auto = false)) showChoices(seeds, generation)
                }
                strip.addView(chip)
            }
        }

        handwriteCanvas.onStrokeStarted = {
            if (field() != null) handwriteStatus.setText(R.string.handwrite_status_writing)
        }
        handwriteCanvas.onStrokeCancelled = {
            handwriteStatus.text = selected?.let { captions.getString(R.string.handwrite_status_ready, it) }
                ?: captions.getString(R.string.handwrite_status_idle)
        }
        handwriteCanvas.onStrokeFinished = stroke@ { strokes ->
            val generation = field() ?: return@stroke
            handwriteStatus.setText(R.string.handwrite_status_recognizing)
            val revision = handwriteCanvas.revision
            handwriteCanvas.post {
                if (generation != field() || revision != handwriteCanvas.revision) return@post
                val seeds = SuzakuHandwriteRecognizer.candidateSeeds(strokes)
                showChoices(seeds, generation)
                seeds.firstOrNull()?.let { select(it, auto = true) }
            }
        }
        handwriteApplyButton.requireContainedTap()
        handwriteApplyButton.setOnClickListener {
            if (field() != null) selected?.let(onApply)
        }
        handwriteClearButton.setOnClickListener {
            if (field() != null) clear()
        }
    }

    fun render(assistant: Boolean) {
        val label = if (assistant) R.string.assistant_insert_voice else R.string.handwrite_use_seed
        setTextIfChanged(handwriteApplyButton, captions.getString(label))
    }

    fun cancelPendingStroke() = handwriteCanvas.cancelPendingStroke()

    fun clear() {
        handwriteCanvas.clearCanvas()
        handwriteCandidateStrip.removeAllViews()
        forgetSelection()
    }

    fun forgetSelection() {
        selected = null
        setTextIfChanged(handwriteStatus, captions.getString(R.string.handwrite_status_idle))
    }

    fun committed() {
        selected = null
        handwriteStatus.setText(R.string.handwrite_status_committed)
    }

    private fun buildStripTransition(): LayoutTransition = LayoutTransition().apply {
        setDuration(LayoutTransition.APPEARING, 120L)
        setDuration(LayoutTransition.CHANGE_APPEARING, 120L)
        setDuration(LayoutTransition.DISAPPEARING, 90L)
    }
}
