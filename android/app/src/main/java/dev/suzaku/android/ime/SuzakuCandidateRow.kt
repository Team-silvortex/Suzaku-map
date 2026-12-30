package dev.suzaku.android.ime

import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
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
    private val onStep: (View, CandidateRenderState, PinyinStep) -> Unit,
    private val onReview: (View, CandidateRenderState, CandidateItem) -> Unit,
    private val onHostChoice: (View, CandidateRenderState, Int) -> Unit,
    private val beforeRebind: () -> Unit,
) {
    private val pageNumber: TextView = dock.findViewById(R.id.candidatePage)
    private val previousPage: ImageButton = dock.findViewById(R.id.candidatePrevious)
    private val nextPage: ImageButton = dock.findViewById(R.id.candidateNext)
    private val captions get() = dock.resources
    val chips = SuzakuCandidateChips(dock, ::onCandidateClicked)
    private val strip = chips.strip
    private val scroll = strip.parent as SuzakuCandidateScrollView
    private val fade = scroll.horizontalFadingEdgeLength
    private var lastEmptyHint = 0
    private var status: TextView? = null
    private var hybrid = false
    private var visibleItems = emptyList<CandidateItem>()

    var page: CandidateRenderState? = null
        private set
    val awaitingLayout get() = page?.mode == CandidateRenderMode.NATIVE &&
        strip.isShown && strip.isLayoutRequested && dock.isAttachedToWindow

    init {
        previousPage.setOnClickListener { changePage(it, -1) }
        nextPage.setOnClickListener { changePage(it, 1) }
        scroll.onPage = { changePage(scroll, it) }
        // A screen reader can still browse one row at a time without a swipe.
        // Leave the scroll view's ordinary horizontal scroll actions intact.
        scroll.accessibilityDelegate = object : View.AccessibilityDelegate() {
            override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfo) {
                super.onInitializeAccessibilityNodeInfo(host, info)
                val current = page?.takeIf { dock.hasExpandedChoices && it.showPager } ?: return
                val status = captions.getString(R.string.candidate_page_description, current.page + 1, current.pages)
                if (android.os.Build.VERSION.SDK_INT >= 30) info.stateDescription = status
                else info.contentDescription = status
                if (current.hasPrevious) info.addAction(AccessibilityNodeInfo.AccessibilityAction(
                    R.id.candidatePrevious, captions.getString(R.string.candidate_previous)))
                if (current.hasNext) info.addAction(AccessibilityNodeInfo.AccessibilityAction(
                    R.id.candidateNext, captions.getString(R.string.candidate_next)))
            }

            override fun performAccessibilityAction(host: View, action: Int, args: Bundle?): Boolean {
                val delta = when (action) {
                    R.id.candidatePrevious -> -1
                    R.id.candidateNext -> 1
                    else -> return super.performAccessibilityAction(host, action, args)
                }
                if (!dock.hasExpandedChoices || !host.isShown || !host.isEnabled) return false
                val turn = page?.turnPage(delta) ?: return false
                onIntent(host, turn)
                return true
            }
        }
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
        visibleItems = emptyList()
        scroll.wordsDrawn = false
    }

    fun clear() {
        cancelPresses()
        strip.removeAllViews()
        dock.showPageCount(0)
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
        val item = visibleItems.getOrNull(index) ?: return
        if (item.step != null) {
            // A clipped segment is never a request to commit the whole word.
            if (review) view.requestRectangleOnScreen(android.graphics.Rect(0, 0, view.width, view.height))
            else onStep(view, current, item.step)
        } else if (review || item.preview) onReview(view, current, item)
        else current.choose(item.slots.single())?.let { onIntent(view, it) }
    }

    private fun refreshPager(state: CandidateRenderState) {
        scroll.importantForAccessibility = if (state.showPager) View.IMPORTANT_FOR_ACCESSIBILITY_YES
            else View.IMPORTANT_FOR_ACCESSIBILITY_AUTO
        if (hybrid || !state.showPager) {
            dock.showPageCount(0)
            return
        }
        setEnabledState(previousPage, state.hasPrevious, disabledAlpha = 0.36f)
        setEnabledState(nextPage, state.hasNext, disabledAlpha = 0.36f)
        dock.showPageCount(state.pages)
        setTextIfChanged(pageNumber, captions.getString(R.string.candidate_page, state.page + 1, state.pages))
        pageNumber.contentDescription = captions.getString(R.string.candidate_page_description, state.page + 1, state.pages)
    }

    /** Enter can confirm the actual first native word, never a prefix,
     * a preview group, a partially scrolled word or a replacement rank. */
    fun firstDirect(): CandidateRenderState? {
        val current = page ?: return null
        if (!hybrid || !scroll.wordsDrawn || scroll.isLayoutRequested || strip.isLayoutRequested) return null
        val first = visibleItems.firstOrNull() ?: return null
        if (first.preview || first.step != null || first.slots.singleOrNull() != 0) return null
        val label = strip.getChildAt(0) as? TextView ?: return null
        return current.takeIf { label.isEnabled && label.text.toString() == first.label && label.showsWholeLine() }
    }

    /** An answer can arrive without an editor change. Keep the native
     * identity (and any expanded board) and never move a browsing anchor. */
    fun showLead(model: SmartChoices?) {
        val local = page ?: return
        if (!hybrid || scroll.scrollX != 0 || model != null && !HybridCandidates.matches(local, model)) return
        val updated = HybridCandidates.beside(local, model)
        if (updated == visibleItems) return
        cancelPresses()
        visibleItems = updated
        renderWords(local)
        strip.requestLayout()
    }

    private fun renderWords(state: CandidateRenderState) {
        scroll.wordsDrawn = false
        chips.render(state, visibleItems, hybrid)
        scroll.invalidate()
    }

    fun render(
        state: CandidateRenderState, emptyHint: Int, alongside: Boolean = false, lead: SmartChoices? = null,
    ) {
        val previous = page
        if (state == previous && lastEmptyHint == emptyHint && hybrid == alongside) return
        lastEmptyHint = emptyHint
        beforeRebind()
        val items = if (alongside) HybridCandidates.beside(state, lead) else state.items
        if (!state.sameTargets(previous) || hybrid != alongside) {
            cancelPresses()
            val keepAnchor = hybrid == alongside && state.mode == CandidateRenderMode.NATIVE && state.sharesPage(previous)
            if (!keepAnchor || items != visibleItems) {
                val prior = if (keepAnchor) visibleItems else emptyList()
                scroll.rebind(prior.map { it.anchor }, items.map { it.anchor })
            }
        }
        page = state
        if (hybrid != alongside) scroll.setFadingEdgeLength(if (alongside) fade / 3 else fade)
        hybrid = alongside
        visibleItems = items
        refreshPager(state)
        strip.suppressLayout(true)
        try {
            when (state.mode) {
                CandidateRenderMode.EDITOR_COMPLETIONS -> {
                    strip.removeAllViews()
                    renderHostLabels(state)
                }
                CandidateRenderMode.NATIVE -> renderWords(state)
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
            fitControlLabel(14, maxDp = 18)
        }.also { status = it }
        setTextIfChanged(label, captions.getString(message))
        if (label.parent === strip) return
        strip.removeAllViews()
        strip.addView(label)
    }

    private fun renderHostLabels(state: CandidateRenderState) {
        state.labels.forEachIndexed { index, label ->
            val chip = chips.auxiliary(label, primary = index == 0)
            chip.requireContainedTap(wordContact = { _, _ -> true })
            chip.setOnClickListener {
                if (state === page && strip.getChildAt(index) === it) onHostChoice(it, state, index)
            }
            strip.addView(chip)
        }
    }
}
