package dev.suzaku.android.ime

import android.view.View
import android.widget.Button
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.TextView

/** One canvas, its recognition revision and the choices drawn for that revision.
 * The owner supplies a field generation only while this tool is active. */
internal class SuzakuHandwritingPanel(val drawer: View) {
    private val handwriteStatus: TextView = drawer.findViewById(R.id.handwriteStatus)
    private val handwriteCanvas: SuzakuHandwriteCanvasView = drawer.findViewById(R.id.handwriteCanvas)
    private val handwriteCandidateStrip: LinearLayout = drawer.findViewById(R.id.handwriteCandidateStrip)
    private val viewport = handwriteCandidateStrip.parent as HorizontalScrollView
    private val handwriteApplyButton: SuzakuActionButton = drawer.findViewById(R.id.handwriteApplyButton)
    private val handwriteClearButton: Button = drawer.findViewById(R.id.handwriteClearButton)
    private val captions get() = drawer.resources
    private lateinit var chips: SuzakuCandidateChips
    private var selected: String? = null

    private fun showSelection(value: String?, drawing: Boolean = false) {
        // Another stroke can produce the same word. A press on the old
        // drawing still must not insert the new result on release.
        handwriteApplyButton.changeAction()
        selected = value
        handwriteApplyButton.isEnabled = !drawing && value != null
        for (index in 0 until handwriteCandidateStrip.childCount) {
            val choice = handwriteCandidateStrip.getChildAt(index) as TextView
            choice.isEnabled = !drawing
            chips.markHandwritingChoice(choice, !drawing && choice.text == value)
        }
    }

    // At the edge a tap may land on just the visible part of a word.
    // Move as little as possible after release. Leave a fully visible word alone.
    private fun reveal(choice: View) {
        val x = viewport.scrollX
        val target = when {
            choice.left < x || choice.width > viewport.width -> choice.left
            choice.right > x + viewport.width -> choice.right - viewport.width
            else -> return
        }
        viewport.scrollTo(target, 0)
    }

    fun bind(
        chips: SuzakuCandidateChips,
        field: () -> Long?,
        onSelect: (String) -> Boolean,
        onApply: (String) -> Unit,
    ) {
        drawer.findViewById<TextView>(R.id.handwriteTitle).fitControlLabel(14, maxDp = 17)
        handwriteStatus.fitControlLabel(12, maxDp = 15)
        styleDrawerAction(handwriteApplyButton)
        styleDrawerAction(handwriteClearButton)
        this.chips = chips
        handwriteApplyButton.isEnabled = false

        fun select(seed: String, auto: Boolean) {
            val generation = field() ?: return
            if (!onSelect(seed) || generation != field()) return
            showSelection(seed)
            val count = handwriteCandidateStrip.childCount
            handwriteStatus.text = when {
                auto -> captions.getString(R.string.handwrite_status_auto, seed)
                count > 1 -> captions.getQuantityString(R.plurals.handwrite_status_ready_count, count, count, seed)
                else -> captions.getString(R.string.handwrite_status_ready, seed)
            }
        }

        fun showChoices(seeds: List<String>, generation: Long) {
            val strip = handwriteCandidateStrip
            strip.removeAllViews()
            // Only a fresh recognition restarts browsing. Selecting a word
            // in the current row must leave the row under the same finger.
            viewport.scrollTo(0, 0)
            showSelection(null)
            if (seeds.isEmpty()) {
                handwriteStatus.setText(R.string.handwrite_status_idle)
                return
            }
            seeds.forEachIndexed { index, seed ->
                val chip = chips.auxiliary(seed, primary = false)
                // In a scrolling drawer Android can defer the pressed state.
                // Let it dispatch short taps after checking the gesture bounds.
                chip.requireContainedTap()
                chip.setOnClickListener {
                    if (!it.isEnabled || generation != field() || strip.getChildAt(index) !== it) return@setOnClickListener
                    select(seed, auto = false)
                    if (selected == seed && generation == field()) reveal(chip)
                }
                strip.addView(chip)
            }
        }

        handwriteCanvas.onStrokeStarted = {
            if (field() != null) {
                showSelection(selected, drawing = true)
                handwriteStatus.setText(R.string.handwrite_status_writing)
            }
        }
        handwriteCanvas.onStrokeCancelled = {
            showSelection(selected)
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
        handwriteApplyButton.setOnClickListener {
            if (it.isEnabled && field() != null) selected?.let(onApply)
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
        showSelection(null)
        setTextIfChanged(handwriteStatus, captions.getString(R.string.handwrite_status_idle))
    }

    fun committed() {
        showSelection(null)
        handwriteStatus.setText(R.string.handwrite_status_committed)
    }
}
