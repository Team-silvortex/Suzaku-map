package dev.suzaku.android.ime

import android.text.SpannableString
import android.text.Spanned
import android.text.style.BackgroundColorSpan
import android.view.LayoutInflater
import android.view.View
import android.view.inputmethod.InputConnection
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import kotlin.math.roundToInt

/** Replaces the ordinary toolbar only for this editor. The preview never
 * accepts focus. A second IME connection would displace the real destination. */
internal class WritingPanel(
    dock: SuzakuKeyboardDock,
    val draft: WritingDraft,
    val connection: InputConnection,
    val original: SuzakuImeRenderSnapshot,
    target: WritingTarget,
    replacePrevious: Boolean,
    private val active: () -> Boolean,
    private val grant: () -> Long?,
    private val feedback: (View) -> Unit,
    private val refresh: () -> Unit,
    private val leave: () -> Unit,
    private val insert: () -> Unit,
) {
    var target = target
        private set
    private val panel = dock.findViewById<LinearLayout>(R.id.imePanel)
    private val normal = dock.findViewById<LinearLayout>(R.id.composeBar)
    private val tools = dock.findViewById<View>(R.id.toolBar)
    private val toolsVisibility = tools.visibility
    private val keys = dock.findViewById<View>(R.id.drawerContainer)
    private val language = dock.findViewById<View>(R.id.inputLanguage)
    val root = LayoutInflater.from(dock.context).inflate(R.layout.writing_workspace, panel, false) as LinearLayout
    private val actions = root.findViewById<LinearLayout>(R.id.writingActions)
    private val preview = root.findViewById<View>(R.id.writingPreview)
    private val content = root.findViewById<TextView>(R.id.writingText)
    private val emptyHint = content.hint
    private val shortHint = root.context.getText(R.string.writing_hint_short)
    private val title = root.findViewById<TextView>(R.id.writingTitle)
    private val shortTitle = root.context.getString(
        if (draft.checkBeforeWritingAgain) R.string.writing_check else R.string.writing_title,
    )
    private val scope = root.findViewById<View>(R.id.writingScope)
    private val recent = root.findViewById<Button>(R.id.writingRecent)
    private val whole = root.findViewById<Button>(R.id.writingWhole)
    private val scroll = root.findViewById<ScrollView>(R.id.writingScroll)
    private val expand = root.findViewById<View>(R.id.writingExpand)
    private val quick = root.findViewById<Button>(R.id.writingShort)
    private val undo = root.findViewById<Button>(R.id.writingUndo)
    private val use = root.findViewById<Button>(R.id.writingInsert)
    private val density = root.resources.displayMetrics.density
    private val inline = dock.geometry.compact && root.resources.configuration.screenWidthDp >= 360
    private val previewLines = if (dock.geometry.compact) 1 else 2
    private val height = maxOf((48 * density).roundToInt(),
        content.lineHeight * previewLines + (10 * density).roundToInt())
    private var expanded = false
    private var expandedHeight = height
    private val clear = root.findViewById<Button>(R.id.writingClear)
    private val editActions = arrayOf<View>(undo, clear, use)
    private var displayedRevision = -1L
    private var displayed: String? = null
    private var highlighted = 0
    private var warned = false
    private val follow = Runnable {
        scroll.isVerticalScrollBarEnabled = content.height > scroll.height
        scroll.scrollTo(0, (content.height - scroll.height).coerceAtLeast(0))
    }

    init {
        // A one-pixel overflow can scroll a one-line draft. Give the font's
        // top and bottom extents priority over padding without moving the keys.
        val font = content.paint.fontMetricsInt
        val body = font.bottom - font.top + content.lineHeight * (previewLines - 1)
        val padding = ((height - body) / 2).coerceIn(0, content.paddingTop)
        content.setPadding(content.paddingLeft, padding, content.paddingRight, padding)
        listOf(quick, undo, clear, use, recent, whole).forEach { button ->
            val inset = (4 * density).roundToInt()
            button.setPadding(inset, 0, inset, 0)
            button.fitControlLabel(16, maxDp = 18)
        }
        // Neither the scope label nor the last two digits may move the text.
        val counter = root.resources.getQuantityString(R.plurals.writing_room, 99, 99)
        title.minWidth = listOf(
            shortTitle, root.context.getString(R.string.writing_all), counter,
        ).maxOf {
            kotlin.math.ceil(title.paint.measureText(it)).toInt()
        } + title.paddingStart + title.paddingEnd
        normal.removeView(language)
        normal.visibility = View.GONE
        tools.visibility = View.GONE
        actions.addView(language, 0)
        panel.addView(root, panel.indexOfChild(normal))
        preview.layoutParams.height = height
        arrangeHeader()
        content.addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
            if (bottom - top != oldBottom - oldTop) followEnd()
        }
        fun on(view: View, action: () -> Unit) = view.setOnClickListener {
            // A key may have changed the draft before the queued render.
            if (it in editActions && draft.revision != displayedRevision) return@setOnClickListener
            if (it.isShown && it.isAttachedToWindow && it.isEnabled && active()) {
                feedback(it)
                action()
            }
        }
        if (replacePrevious) {
            use.setText(R.string.writing_replace)
            use.contentDescription = root.context.getString(R.string.writing_replace_spelling)
        } else if (draft.checkBeforeWritingAgain) {
            use.setText(R.string.writing_again)
            use.contentDescription = use.text.toString() + " · " + root.context.getString(R.string.writing_check_hint)
        } else if (target.replacesSelection) {
            use.setText(R.string.writing_selection)
            use.contentDescription = root.context.getString(R.string.writing_replace_selection)
        }
        on(quick, leave)
        on(undo) { if (draft.undo()) refresh() }
        on(clear) { if (draft.clear()) refresh() }
        on(use) { if (draft.canInsert) insert() }
        on(expand) { expand(!expanded) }
        on(recent) { draft.selectScope(null); refresh() }
        on(whole) {
            val revision = grant() ?: return@on
            if (draft.seed != null) {
                draft.selectScope(revision)
                refresh()
            }
        }
        render()
    }

    // In a short window the editor needs the same space above the IME as in
    // quick typing. Give the language key and three actions a fixed allowance
    // before dividing the remaining row between text and actions.
    private fun arrangeHeader() {
        if (!inline) return
        root.orientation = if (expanded) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
        val full = LinearLayout.LayoutParams.MATCH_PARENT
        val actionHeight = actions.layoutParams.height
        preview.layoutParams = if (expanded) LinearLayout.LayoutParams(full, height)
            else LinearLayout.LayoutParams(0, height, 3f)
        actions.layoutParams = if (expanded) LinearLayout.LayoutParams(full, actionHeight)
            else LinearLayout.LayoutParams(2 * actionHeight, actionHeight, 2f)
    }

    private fun expand(open: Boolean) {
        if (expanded == open) return
        expanded = open
        if (open) {
            // GONE removes the drawer's margins too. Transfer its complete
            // footprint so expanding the draft never moves the editor.
            val margins = keys.layoutParams as android.view.ViewGroup.MarginLayoutParams
            expandedHeight = height + keys.height + margins.topMargin + margins.bottomMargin
            if (inline) expandedHeight -= actions.layoutParams.height
        }
        arrangeHeader()
        keys.visibility = if (open) View.GONE else View.VISIBLE
        clear.visibility = if (open) View.VISIBLE else View.GONE
        expand.rotation = if (open) 0f else 180f
        expand.contentDescription = root.context.getString(if (open) R.string.writing_collapse else R.string.writing_expand)
        render()
        followEnd()
    }

    fun back() = if (expanded) expand(false) else leave()

    fun review(open: Boolean) {
        if (open) expand(false)
        root.visibility = if (open) View.GONE else View.VISIBLE
    }

    private fun followEnd() {
        scroll.removeCallbacks(follow)
        scroll.post(follow)
    }

    private fun choose(option: Button, selected: Boolean) {
        if (option.isSelected == selected) return
        option.isSelected = selected
        option.setBackgroundResource(if (selected) R.drawable.candidate_chip_primary else R.drawable.tool_button_bg)
        option.setTextColor(root.context.skinColor(R.attr.skinStrong))
    }

    private fun rearm(button: View) {
        button.cancelPendingInputEvents()
        button.isPressed = false
        button.requireContainedTap { displayedRevision == draft.revision }
    }

    // A report can change where Reinsert would write without changing the
    // passage. Require a new press there. Keep undo, scope and typing intact.
    fun followReport(at: WritingTarget) {
        target = at
        rearm(use)
    }

    fun render() {
        val activeGrant = grant()
        val canShare = activeGrant != null && draft.seed != null
        val all = canShare && draft.fullFor == activeGrant
        val showScope = expanded && canShare
        scope.visibility = if (showScope) View.VISIBLE else View.GONE
        if (showScope) {
            choose(recent, !all)
            choose(whole, all)
        }
        val target = when {
            !expanded -> height
            showScope -> (expandedHeight - scope.layoutParams.height).coerceAtLeast(height)
            else -> expandedHeight
        }
        if (preview.layoutParams.height != target) preview.layoutParams = preview.layoutParams.apply { height = target }
        val label = if (all) root.context.getString(R.string.writing_all) else shortTitle
        val heading = if (draft.remaining < 100) {
            label + "\n" + root.resources.getQuantityString(R.plurals.writing_room, draft.remaining, draft.remaining)
        } else label
        if (title.text != heading) title.text = heading
        val mark = if (showScope) draft.seed?.excerptSize ?: 0 else 0
        val edited = displayed != draft.text
        // TextView also measures an invisible, wrapped hint. A single word
        // must not scroll away to make room for the empty-state instructions.
        val hint = when {
            draft.text.isNotEmpty() -> null
            expanded -> emptyHint
            else -> shortHint
        }
        if (content.hint != hint) content.hint = hint
        if (edited || highlighted != mark) {
            displayed = draft.text
            highlighted = mark
            content.text = if (mark == 0) draft.text else SpannableString(draft.text).apply {
                val begin = draft.text.offsetByCodePoints(length, -mark)
                val accent = root.context.skinColor(R.attr.skinAccent)
                setSpan(BackgroundColorSpan((accent and 0x00ffffff) or 0x26000000), begin, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
            if (edited) followEnd()
        }
        // Retire both a held finger and a click queued after UP. Several edits
        // can restore identical text before the next frame, with different undo.
        if (displayedRevision != draft.revision) {
            displayedRevision = draft.revision
            editActions.forEach(::rearm)
        }
        undo.isEnabled = draft.canUndo
        clear.isEnabled = draft.text.isNotEmpty()
        use.isEnabled = draft.canInsert
        undo.alpha = if (undo.isEnabled) 1f else 0.45f
        use.alpha = if (use.isEnabled) 1f else 0.45f
        // Keep the limit visible without interrupting the last few keystrokes.
        if (!warned && draft.overflow) Toast.makeText(root.context, R.string.writing_limit, Toast.LENGTH_SHORT).show()
        warned = draft.overflow
    }

    fun close() {
        scroll.removeCallbacks(follow)
        root.cancelPendingInputEvents()
        content.text = null
        actions.removeView(language)
        normal.addView(language, 0)
        normal.visibility = View.VISIBLE
        tools.visibility = toolsVisibility
        keys.visibility = View.VISIBLE
        panel.removeView(root)
    }
}
