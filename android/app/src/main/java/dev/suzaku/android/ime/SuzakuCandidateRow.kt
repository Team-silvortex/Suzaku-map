package dev.suzaku.android.ime

import android.view.Gravity
import android.view.View
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.TextView

/**
 * One dock's local and host-provided candidate row. A slot belongs to the
 * exact page rendered here. Only the service can resolve it to a native
 * operation or a host completion, after checking the live editor.
 */
internal class SuzakuCandidateRow(
    private val dock: SuzakuKeyboardDock,
    private val onIntent: (View, CandidateIntent) -> Unit,
    private val onReview: (View, CandidateRenderState, CandidateItem) -> Unit,
    private val onHostChoice: (View, CandidateRenderState, Int) -> Unit,
    private val beforeRebind: () -> Unit,
) {
    private val pager: View = dock.findViewById(R.id.candidatePager)
    private val pageNumber: TextView = dock.findViewById(R.id.candidatePage)
    private val previousPage: ImageButton = dock.findViewById(R.id.candidatePrevious)
    private val nextPage: ImageButton = dock.findViewById(R.id.candidateNext)
    private val captions get() = dock.resources
    val chips = SuzakuCandidateChips(dock, ::onCandidateClicked)
    private val strip = chips.strip
    private val scroll = strip.parent as SuzakuCandidateScrollView
    private var lastEmptyHint = 0
    private var status: TextView? = null

    var page: CandidateRenderState? = null
        private set
    val awaitingLayout get() = page?.mode == CandidateRenderMode.NATIVE &&
        strip.isShown && strip.isLayoutRequested && dock.isAttachedToWindow

    init {
        previousPage.setOnClickListener { changePage(it, -1) }
        nextPage.setOnClickListener { changePage(it, 1) }
        scroll.onPage = { changePage(scroll, it) }
        scroll.onMeasureViewport = { width ->
            val label = status
            if (label != null && label.parent === strip) {
                // The scroll container normally measures its child with no
                // width limit. A passive status must fit the actual viewport.
                if (width > 0 && label.layoutParams.width != width) {
                    label.layoutParams.width = width
                    label.requestLayout()
                }
            } else if (page?.mode == CandidateRenderMode.NATIVE) {
                chips.measureWords(width - scroll.horizontalFadingEdgeLength)
            }
        }
    }

    private fun changePage(source: View, delta: Int) {
        page?.turnPage(delta)?.let { onIntent(source, it) }
    }

    // A rotating dock may keep its pixels until the next editor is verified.
    // Even identical labels must get a new page before accepting another tap.
    fun invalidateTargets() {
        page = null
    }

    fun clear() {
        cancelPresses()
        strip.removeAllViews()
        pager.visibility = View.GONE
        invalidateTargets()
    }

    fun cancelPresses() {
        previousPage.cancelPendingInputEvents()
        previousPage.isPressed = false
        nextPage.cancelPendingInputEvents()
        nextPage.isPressed = false
        scroll.cancelActiveGesture()
        chips.cancelPresses()
        for (index in 0 until strip.childCount) {
            strip.getChildAt(index).apply {
                cancelPendingInputEvents()
                isPressed = false
            }
        }
    }

    private fun onCandidateClicked(view: View, index: Int, review: Boolean) {
        if (!chips.owns(view, index)) return
        val current = page ?: return
        val item = current.items.getOrNull(index) ?: return
        if (review || item.preview) onReview(view, current, item)
        else current.choose(item.slots.single())?.let { onIntent(view, it) }
    }

    private fun refreshPager(state: CandidateRenderState) {
        setVisibilityIfChanged(pager, if (state.showPager) View.VISIBLE else View.GONE)
        if (!state.showPager) return
        setEnabledState(previousPage, state.hasPrevious, disabledAlpha = 0.36f)
        setEnabledState(nextPage, state.hasNext, disabledAlpha = 0.36f)
        dock.showPageCount(state.pages)
        setTextIfChanged(pageNumber, captions.getString(R.string.candidate_page, state.page + 1, state.pages))
        pageNumber.contentDescription = captions.getString(R.string.candidate_page_description, state.page + 1, state.pages)
    }

    fun render(state: CandidateRenderState, emptyHint: Int) {
        val previous = page
        if (state == previous && lastEmptyHint == emptyHint) return
        lastEmptyHint = emptyHint
        beforeRebind()
        if (!state.sameTargets(previous)) {
            cancelPresses()
            val keepAnchor = state.mode == CandidateRenderMode.NATIVE && state.sharesPage(previous)
            if (!keepAnchor || state.items != previous?.items) {
                val prior = if (keepAnchor) previous?.items.orEmpty() else emptyList()
                scroll.rebind(prior.map { it.anchor }, state.items.map { it.anchor })
            }
        }
        page = state
        refreshPager(state)
        strip.suppressLayout(true)
        try {
            when (state.mode) {
                CandidateRenderMode.EDITOR_COMPLETIONS -> {
                    strip.removeAllViews()
                    renderHostLabels(state)
                }
                CandidateRenderMode.NATIVE -> chips.render(state)
                CandidateRenderMode.SECURE -> showStatus(R.string.candidate_secure_input)
                CandidateRenderMode.DIRECT -> showStatus(R.string.candidate_direct_input)
                CandidateRenderMode.EMPTY -> showStatus(emptyHint)
                CandidateRenderMode.EDITOR_WAITING -> showStatus(R.string.candidate_editor_completion_waiting)
            }
        } finally {
            strip.suppressLayout(false)
            strip.requestLayout()
        }
    }

    // Never turn a previously clickable word into a field or privacy notice.
    private fun showStatus(message: Int) {
        val label = status ?: TextView(dock.context).apply {
            gravity = Gravity.CENTER
            includeFontPadding = false
            maxLines = 1
            setTextColor(context.skinColor(R.attr.skinSecondary))
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT, resources.getDimensionPixelSize(R.dimen.candidate_touch_height),
            )
            fitControlLabel(14)
        }.also { status = it }
        setTextIfChanged(label, captions.getString(message))
        if (label.parent === strip) return
        strip.removeAllViews()
        strip.addView(label)
    }

    private fun renderHostLabels(state: CandidateRenderState) {
        state.labels.forEachIndexed { index, label ->
            val chip = chips.auxiliary(label, primary = index == 0, selected = false)
            chip.setOnClickListener {
                if (state === page && strip.getChildAt(index) === it) onHostChoice(it, state, index)
            }
            strip.addView(chip)
        }
    }
}
