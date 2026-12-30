package dev.suzaku.android.ime

import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.TextView
import java.util.concurrent.ConcurrentLinkedQueue

private fun ImeTestSession.writtenField(
    writes: ConcurrentLinkedQueue<String>,
    accept: Boolean,
    acceptRetry: Boolean = false,
) = onMain {
    screen.wrappedField { base ->
        object : android.view.inputmethod.InputConnectionWrapper(base, false) {
            override fun commitText(text: CharSequence?, newCursorPosition: Int): Boolean {
                writes.add(text.toString())
                return (accept || acceptRetry && writes.size == 2) && super.commitText(text, newCursorPosition)
            }
        }
    }
}

private fun ImeTestSession.expectCheckNotice() = await("readable reminder to check the host field") {
    onMain {
        val row = activeView(R.id.candidateStrip) as? ViewGroup
        val label = row?.getChildAt(0) as? TextView
        label != null && label.text == captions.getString(R.string.writing_check_notice) && unclipped(label)
    }
}

private fun ImeTestSession.openWritingCheck() {
    await("offered the last unchecked draft") {
        imeView("composePreview")?.text?.toString() == captions.getString(R.string.writing_check)
    }
    expectUnclipped(R.id.composePreview)
    click("composePreview")
}

private fun ImeTestSession.afterRefusedInlineChoice(model: Boolean) {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = false)
    focus(field, R.string.candidate_empty)
    fun convert() {
        chooseLanguage("languageChinese")
        type("ni")
        expect(field, "ni", 0)
        if (model) {
            await("short model conversion") { imeView("smartText")?.text?.toString() == "你" }
            click("smartAction")
        } else {
            click("candidateStrip", "你")
        }
        await("one refused inline conversion") { writes.isNotEmpty() }
        check(onMain { field.text.toString() == "ni" })
        key("x")
        expect(field, "nix", 2)
        key("y")
        expect(field, "nixy", 2)
        check(writes.toList() == listOf("你"))
    }
    if (model) withSmartModel({ _, _ -> arrayOf("ok", "你") }) { convert() } else convert()
}

internal fun ImeTestSession.inlineTypingAfterARefusedLocalWordKeepsTheOriginalSpelling() =
    afterRefusedInlineChoice(model = false)

internal fun ImeTestSession.inlineTypingAfterARefusedModelWordKeepsTheOriginalSpelling() =
    afterRefusedInlineChoice(model = true)

internal fun ImeTestSession.typingAfterAnUnreportedWriteLeavesTheOriginalSpellingInPlace() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = false)
    focus(field, R.string.candidate_empty)
    type("ni")
    expect(field, "ni", 0)
    click("composePreview")
    type("hao")
    expectWriting("nihao")
    click("writingInsert")
    await("editor rejected a single write") { writes.isNotEmpty() }
    expect(field, "ni", 0)
    await("offered the rejected draft") {
        imeView("composePreview")?.text?.toString() == captions.getString(R.string.writing_check)
    }
    key("x")
    expect(field, "nix", 2)
    key("y")
    expect(field, "nixy", 2)
    click("composePreview")
    expectWriting("xy")
    check(writes.toList() == listOf("nihao"))
}

private fun ImeTestSession.awaitWritingTitle(field: EditText, writes: ConcurrentLinkedQueue<String>) {
    val title = captions.getString(R.string.writing_title)
    fun tag(label: CharSequence?) = when (label?.toString()) {
        title -> "write"
        captions.getString(R.string.writing_check) -> "check"
        null -> "missing"
        else -> "other"
    }
    fun status(): String {
        val accessible = tag(imeView("composePreview")?.text)
        return onMain {
            val rendered = tag((activeView(R.id.composePreview) as? TextView)?.text)
            "rendered=$rendered, accessible=$accessible, focus=${field.isFocused}, " +
                "window=${field.hasWindowFocus()}, viewport=${screen.hasEditorViewport}, writes=${writes.size}"
        }
    }
    await("the report retires the check", ::status) {
        imeView("composePreview")?.text?.toString() == title &&
            onMain { (activeView(R.id.composePreview) as? TextView)?.text?.toString() == title }
    }
}

internal fun ImeTestSession.writingEchoDuringRetryIsNotAnotherReview() {
    val writes = ConcurrentLinkedQueue<String>()
    lateinit var retry: View
    lateinit var service: SuzakuInputMethodService
    var inFlight = false
    val field = onMain {
        screen.wrappedField { base ->
            object : android.view.inputmethod.InputConnectionWrapper(base, false) {
                override fun commitText(text: CharSequence?, newCursorPosition: Int): Boolean {
                    writes.add(text.toString())
                    if (writes.size != 2 || !super.commitText(text, newCursorPosition)) return false
                    // The first call was refused. Publish the only accepted
                    // position before returning, while the author is still
                    // looking at the same button that sent this retry.
                    inFlight = retry.isAttachedToWindow
                    service.onUpdateSelection(0, 0, 5, 5, -1, -1)
                    return true
                }
            }
        }
    }
    focus(field, R.string.candidate_empty)
    click("composePreview")
    type("hello")
    click("writingInsert")
    await("first refusal") { writes.size == 1 }
    expect(field, "")
    openWritingCheck()
    expectWriting("hello")
    onMain {
        service = inputService()
        retry = checkNotNull(activeView(R.id.writingInsert))
        field.beginBatchEdit()
    }
    try {
        click("writingInsert")
        expect(field, "hello")
        check(onMain { inFlight }) { "The retry returned before the controlled report" }
        awaitWritingTitle(field, writes)
        check(writes.toList() == listOf("hello", "hello"))
    } finally {
        onMain { field.endBatchEdit() }
    }
}

// A transient notice from Check used to cover part of the new editor's
// keyboard. Exercise the first real gesture there without a settling delay.
internal fun ImeTestSession.writingCheckLeavesTheNextFieldFreeToScroll() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = false)
    focus(field, R.string.candidate_empty)
    click("composePreview")
    type("hello")
    click("writingInsert")
    await("one refused attempt") { writes.size == 1 }
    expect(field, "")
    expectCheckNotice()
    openWritingCheck()
    expectWriting("hello")
    focus(screen.first, R.string.candidate_empty)
    pullAndChooseFromWindow("pull-after-check")
    expect(field, "")
    check(writes.toList() == listOf("hello"))
}

internal fun ImeTestSession.writingCheckNeedsANewTapAndNeverFollowsTheNextEditor() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = false, acceptRetry = true)
    focus(field, R.string.candidate_empty)
    click("composePreview")
    type("hello")
    val old = onMain { ownedPanel().findViewById<View>(R.id.writingInsert) }
    click("writingInsert")
    await("one attempted write") { writes.isNotEmpty() }
    expect(field, "")
    openWritingCheck()
    expectWriting("hello")
    onMain { old.performClick() }
    check(writes.toList() == listOf("hello"))
    expect(field, "")
    click("writingInsert")
    expect(field, "hello")
    awaitWritingTitle(field, writes)
    check(writes.toList() == listOf("hello", "hello"))

    click("composePreview")
    type("again")
    click("writingInsert")
    await("an outstanding write at the first editor") {
        writes.size == 3 && imeView("composePreview")?.text?.toString() == captions.getString(R.string.writing_check)
    }
    val checkButton = onMain {
        ownedPanel().findViewById<View>(R.id.composePreview).also { it.touch(MotionEvent.ACTION_DOWN) }
    }
    focus(screen.second, R.string.candidate_empty)
    onMain { checkButton.touch(MotionEvent.ACTION_UP) }
    instrumentation.waitForIdleSync()
    await("the next editor has its own empty workspace") {
        imeView("composePreview")?.text?.toString() == captions.getString(R.string.writing_title)
    }
    click("composePreview")
    expectWriting("")
    expect(field, "hello")
    expect(screen.second, "")
    check(writes.toList() == listOf("hello", "hello", "again"))
}

internal fun ImeTestSession.returningToTypingFromCheckClosesOnlyTheUnacceptedSpelling() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = false)
    focus(field, R.string.candidate_empty)
    type("ni")
    expect(field, "ni", 0)
    click("composePreview")
    type("hao")
    click("writingInsert")
    await("one refused write") { writes.isNotEmpty() }
    openWritingCheck()
    expectWriting("nihao")
    expect(field, "ni", 0)
    key("x")
    click("writingShort")
    key("y")
    expect(field, "niy", 2)
    click("composePreview")
    expectWriting("nihaox")
    expect(field, "niy", 2)
    check(writes.toList() == listOf("nihao"))
}

internal fun ImeTestSession.aDelayedInsertionReportKeepsTheLaterChangesInWrite() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = true)
    focus(field, R.string.candidate_empty)
    click("composePreview")
    type("hello")
    onMain { field.beginBatchEdit() }
    try {
        click("writingInsert")
        expect(field, "hello")
        openWritingCheck()
        expectWriting("hello")
        key("x")
        expectWriting("hellox")
    } finally {
        onMain { field.endBatchEdit() }
    }
    instrumentation.waitForIdleSync()
    key("y")
    expectWriting("helloxy")
    check(writes.toList() == listOf("hello"))
    expect(field, "hello")
}

// The editor writes immediately but publishes its cursor in a later batch.
// Keep using the IME during that interval, without replaying a model request.
private fun ImeTestSession.startCheckedWrite(
    field: EditText,
    beforeReport: () -> Unit,
) {
    onMain { field.beginBatchEdit() }
    try {
        click("writingInsert")
        expect(field, "hello")
        openWritingCheck()
        expectWriting("hello")
        beforeReport()
    } finally {
        onMain { field.endBatchEdit() }
    }
    instrumentation.waitForIdleSync()
}

private fun ImeTestSession.revisePassage(revised: String = "go") {
    click("writingExpand")
    click("writingClear")
    expectWriting("")
    click("writingExpand")
    type(revised)
    expectWriting(revised)
}

internal fun ImeTestSession.writingEchoSplitRetryKeepsTheReopenedRevision() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = true)
    focus(field, R.string.candidate_empty)
    click("composePreview")
    type("hello")
    startCheckedWrite(field) {
        click("writingInsert")
        expect(field, "hellohello")
        openWritingCheck()
        key("x")
        expectWriting("hellox")

        // The two requested writes are real. Publish the first caret while
        // EditText still holds the cumulative update for the end of its batch.
        lateinit var stroke: TwoThumbStroke
        lateinit var button: View
        onMain {
            button = checkNotNull(activeView(R.id.writingInsert))
            stroke = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
            stroke.send(MotionEvent.ACTION_DOWN, button)
            check(button.isPressed)
            val manager = field.context.getSystemService(android.view.inputmethod.InputMethodManager::class.java)
            manager.updateSelection(field, 5, 5, -1, -1)
        }
        await("first caret report disarmed the old press") { onMain { !button.isPressed } }
        onMain { stroke.send(MotionEvent.ACTION_UP, button) }
        expectWriting("hellox")
    }
    key("y")
    expect(field, "hellohello")
    expectWriting("helloxy")
    check(writes.toList() == listOf("hello", "hello"))
}

internal fun ImeTestSession.writingEchoDisarmsReinsertBeforeTheThumbLifts() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = true)
    focus(field, R.string.candidate_empty)
    click("composePreview")
    type("hello")
    lateinit var stroke: TwoThumbStroke
    lateinit var button: View
    startCheckedWrite(field) {
        onMain {
            button = checkNotNull(activeView(R.id.writingInsert))
            stroke = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
            stroke.send(MotionEvent.ACTION_DOWN, button)
            check(button.isPressed)
        }
    }
    onMain { stroke.send(MotionEvent.ACTION_UP, button) }
    instrumentation.waitForIdleSync()
    check(writes.toList() == listOf("hello")) { "A held Reinsert dispatched twice" }
    expect(field, "hello")
    expectWriting("hello")
    revisePassage()
    click("writingInsert")
    expect(field, "hellogo")
    check(writes.toList() == listOf("hello", "go"))
}

internal fun ImeTestSession.writingEchoMovesTheNextExplicitWriteToTheReportedCaret() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = true)
    focus(field, R.string.candidate_empty)
    click("composePreview")
    type("hello")
    startCheckedWrite(field) { revisePassage() }
    expectWriting("go")
    onMain { field.beginBatchEdit() }
    try {
        click("writingInsert")
        expect(field, "hellogo")
        openWritingCheck()
        key("x")
        expectWriting("gox")
    } finally {
        onMain { field.endBatchEdit() }
    }
    instrumentation.waitForIdleSync()
    key("y")
    expect(field, "hellogo")
    expectWriting("goxy")
    check(writes.toList() == listOf("hello", "go"))
}

private fun ImeTestSession.reviseBeforeFirstReport(acceptBoth: Boolean) {
    val writes = ConcurrentLinkedQueue<String>()
    // The existing fixture can accept just the second of three requests.
    // Its first refusal leaves the original passage available for a retry.
    val field = writtenField(writes, accept = acceptBoth, acceptRetry = true)
    focus(field, R.string.candidate_empty)
    click("composePreview")
    type("hello")
    if (!acceptBoth) {
        click("writingInsert")
        openWritingCheck()
        expectWriting("hello")
        expect(field, "")
    }
    val expected = if (acceptBoth) listOf("hello", "go") else listOf("hello", "hello", "go")
    val received = if (acceptBoth) "hellogo" else "hello"
    startCheckedWrite(field) {
        revisePassage()
        click("writingInsert")
        await("both attempts reached the editor") { writes.size == expected.size }
        expect(field, received)
        openWritingCheck()
        key("x")
        expectWriting("gox")
    }
    key("y")
    expect(field, received)
    expectWriting("goxy")
    check(writes.toList() == expected)
}

internal fun ImeTestSession.writingEchoKeepsTheLaterRejectedRevision() =
    reviseBeforeFirstReport(acceptBoth = false)

internal fun ImeTestSession.writingEchoCanCoverTwoExplicitInsertsInOneBatch() =
    reviseBeforeFirstReport(acceptBoth = true)

internal fun ImeTestSession.writingEchoCannotIdentifyTwoDifferentEqualLengthRevisions() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = false, acceptRetry = true)
    focus(field, R.string.candidate_empty)
    click("composePreview")
    type("hello")
    click("writingInsert")
    openWritingCheck()
    expect(field, "")
    // Only the middle attempt reaches the field. Its 0 -> 5 report
    // could also be for "world". Keep the revised text for manual review.
    startCheckedWrite(field) {
        revisePassage("world")
        click("writingInsert")
        await("both equal-length revisions dispatched") { writes.size == 3 }
        expect(field, "hello")
    }
    expectCheckNotice()
    openWritingCheck()
    expectWriting("world")
    check(writes.toList() == listOf("hello", "hello", "world"))
    expect(field, "hello")
}

internal fun ImeTestSession.writingEchoCannotCoverACaretBetweenTwoExplicitInserts() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = true)
    focus(field, R.string.candidate_empty)
    click("composePreview")
    type("hello")
    startCheckedWrite(field) {
        revisePassage()
        click("writingInsert")
        expect(field, "hellogo")
        openWritingCheck()
        expectWriting("go")
        onMain { field.setSelection(6) }
    }
    await("a different caret ends the old review") {
        imeView("writingWorkspace") == null && imeView("composePreview")?.text?.toString() ==
            captions.getString(R.string.writing_title)
    }
    check(onMain { field.text.toString() == "hellogo" && field.selectionStart == 6 && field.selectionEnd == 6 })
    check(writes.toList() == listOf("hello", "go"))
}

internal fun ImeTestSession.writingSelectionWarnsBeforeReplacingOnlyTheSelectedWords() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = true)
    onMain {
        field.setText("周四下午开会")
        field.setSelection(2, 4)
    }
    focus(field, R.string.candidate_empty)
    chooseLanguage("languageChinese")
    click("composePreview")
    expectWriting("")
    type("shangwu")
    click("candidateStrip", "上午")
    expectWriting("上午")
    click("writingShort")
    expect(field, "周四下午开会")
    check(writes.isEmpty())
    check(onMain { field.selectionStart == 2 && field.selectionEnd == 4 })
    click("composePreview")
    expectWriting("上午")
    await("replace identifies the selected range") {
        val button = imeView("writingInsert")
        button != null && button.text?.toString() == captions.getString(R.string.writing_selection) &&
            button.contentDescription?.toString() == captions.getString(R.string.writing_replace_selection)
    }
    expectUnclipped(R.id.writingInsert, R.id.writingShort, R.id.writingUndo)
    captureKeyboard("write-selection", field)
    click("writingInsert")
    expect(field, "周四上午开会")
    check(onMain { field.selectionStart == 4 && field.selectionEnd == 4 })
    check(writes.toList() == listOf("上午"))
}

private fun ImeTestSession.reviseAfterSelectedWrite(reverse: Boolean) {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = true)
    onMain {
        field.setText("AoldB")
        if (reverse) field.setSelection(4, 1) else field.setSelection(1, 4)
    }
    focus(field, R.string.candidate_empty)
    click("composePreview")
    expectWriting("")
    type("hello")
    onMain { field.beginBatchEdit() }
    try {
        click("writingInsert")
        expect(field, "AhelloB")
        check(onMain { field.selectionStart == 6 && field.selectionEnd == 6 })
        openWritingCheck()
        expectWriting("hello")
        key("x")
        expectWriting("hellox")
    } finally {
        onMain { field.endBatchEdit() }
    }
    instrumentation.waitForIdleSync()
    key("y")
    expect(field, "AhelloB")
    expectWriting("helloxy")
    check(writes.toList() == listOf("hello"))
}

internal fun ImeTestSession.writingReportKeepsTheNextEditAfterReplacingASelection() =
    reviseAfterSelectedWrite(reverse = false)

internal fun ImeTestSession.writingReportKeepsTheNextEditAfterReplacingAReversedSelection() =
    reviseAfterSelectedWrite(reverse = true)

internal fun ImeTestSession.writingReportForTheOriginalSpellingDoesNotThrowAwayTheRevision() {
    onMain { screen.first.beginBatchEdit() }
    try {
        type("ni")
        expect(screen.first, "ni", 0)
        click("composePreview")
        type("hao")
        expectWriting("nihao")
    } finally {
        onMain { screen.first.endBatchEdit() }
    }
    instrumentation.waitForIdleSync()
    key("x")
    expect(screen.first, "ni", 0)
    expectWriting("nihaox")
    click("writingInsert")
    expect(screen.first, "nihaox")
}

internal fun ImeTestSession.writingReportForTheOriginalSpellingCannotConfirmARefusedWrite() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = false)
    focus(field, R.string.candidate_empty)
    onMain { field.beginBatchEdit() }
    try {
        type("ni")
        expect(field, "ni", 0)
        click("composePreview")
        type("hao")
        click("writingInsert")
        await("one attempted insertion while composing") { writes.isNotEmpty() }
        expect(field, "ni", 0)
    } finally {
        onMain { field.endBatchEdit() }
    }
    instrumentation.waitForIdleSync()
    key("x")
    expect(field, "nix", 2)
    check(writes.toList() == listOf("nihao"))
}

internal fun ImeTestSession.writingReportCanCoalesceTheFirstSpellingWithItsReplacement() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = true)
    focus(field, R.string.candidate_empty)
    onMain { field.beginBatchEdit() }
    try {
        type("ni")
        expect(field, "ni", 0)
        click("composePreview")
        type("hao")
        click("writingInsert")
        expect(field, "nihao")
        openWritingCheck()
        key("x")
        expectWriting("nihaox")
    } finally {
        onMain { field.endBatchEdit() }
    }
    instrumentation.waitForIdleSync()
    key("y")
    expect(field, "nihao")
    expectWriting("nihaoxy")
    check(writes.toList() == listOf("nihao"))
}

internal fun ImeTestSession.writingReportCannotAbsorbAChangedPositionInTheSpelling() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = true)
    focus(field, R.string.candidate_empty)
    onMain { field.beginBatchEdit() }
    try {
        type("ni")
        expect(field, "ni", 0)
        click("composePreview")
        type("hao")
        expectWriting("nihao")
        onMain { field.setSelection(1) }
    } finally {
        onMain { field.endBatchEdit() }
    }
    await("a caret inside the spelling ends the old preview") {
        imeView("writingWorkspace") == null && imeView("composePreview") != null
    }
    check(writes.isEmpty())
    check(onMain { field.text.toString() == "ni" && field.selectionStart == 1 && field.selectionEnd == 1 })
}

internal fun ImeTestSession.writingReportForAnExplicitRetryStartsAtTheOriginalSpelling() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = false, acceptRetry = true)
    focus(field, R.string.candidate_empty)
    type("ni")
    expect(field, "ni", 0)
    click("composePreview")
    type("hao")
    click("writingInsert")
    await("first attempt left the original spelling marked") { writes.size == 1 }
    expect(field, "ni", 0)
    openWritingCheck()
    expectWriting("nihao")
    onMain { field.beginBatchEdit() }
    try {
        click("writingInsert")
        expect(field, "nihao")
        openWritingCheck()
        key("x")
        expectWriting("nihaox")
    } finally {
        onMain { field.endBatchEdit() }
    }
    instrumentation.waitForIdleSync()
    key("y")
    expect(field, "nihao")
    expectWriting("nihaoxy")
    check(writes.toList() == listOf("nihao", "nihao"))
}

internal fun ImeTestSession.writingRetainsTheReviewedDraftWhenTheEditorRejectsReplacement() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = false)
    focus(field, R.string.candidate_empty)
    chooseLanguage("languageChinese")
    type("ni")
    expect(field, "ni", 0)
    click("composePreview")
    type("hao")
    click("candidateStrip", "你好")
    expectWriting("你好")
    click("writingShort")
    key("m")
    expect(field, "nim", 0)
    click("composePreview")
    expectWriting("你好")
    await("replace warns that the current spelling has changed") {
        imeView("writingInsert")?.text?.toString() == captions.getString(R.string.writing_replace)
    }
    expectUnclipped(R.id.writingShort, R.id.writingUndo, R.id.writingInsert, R.id.writingTitle)
    check(writes.isEmpty())
    click("writingInsert")
    await("one replacement attempted") { writes.isNotEmpty() }
    instrumentation.waitForIdleSync()
    expect(field, "nim", 0)
    val needsCheck = imeView("writingWorkspace") == null
    if (needsCheck) {
        expectCheckNotice()
        captureKeyboard("write-check", field)
        openWritingCheck()
    }
    expectWriting("你好")
    if (needsCheck) {
        await("a new write would be an explicit repeat") {
            imeView("writingInsert")?.text?.toString() == captions.getString(R.string.writing_again)
        }
        expectUnclipped(R.id.writingInsert, R.id.writingTitle)
        check(imeView("writingTitle")?.text?.toString() == captions.getString(R.string.writing_check))
        val warning = captions.getString(R.string.writing_check_hint)
        check(imeView("writingInsert")?.contentDescription?.contains(warning) == true)
        expectCheckNotice()
        captureKeyboard("write-reopened", field)
    }
    check(writes.toList() == listOf("你好"))
    expect(field, "nim", 0)
    focus(screen.second, R.string.candidate_empty)
    click("composePreview")
    expectWriting("")
    expect(screen.second, "")
    check(writes.toList() == listOf("你好"))
}

internal fun ImeTestSession.aLateWriteReportRetiresOnlyTheCheckAndNeverInsertsTwice() {
    val writes = ConcurrentLinkedQueue<String>()
    val field = writtenField(writes, accept = true)
    focus(field, R.string.candidate_empty)
    click("composePreview")
    type("hello")
    expectWriting("hello")
    onMain { field.beginBatchEdit() }
    try {
        val button = onMain { ownedPanel().findViewById<View>(R.id.writingInsert) }
        click("writingInsert")
        expect(field, "hello")
        await("the review shortcut while the field holds its report") {
            imeView("composePreview")?.text?.toString() == captions.getString(R.string.writing_check)
        }
        expectUnclipped(R.id.composePreview)
        onMain { button.performClick() }
        check(writes.toList() == listOf("hello"))
    } finally {
        onMain { field.endBatchEdit() }
    }
    await("the ordinary shortcut after the field reports the edit") {
        imeView("composePreview")?.text?.toString() == captions.getString(R.string.writing_title)
    }
    click("composePreview")
    expectWriting("")
    expect(field, "hello")
    check(writes.toList() == listOf("hello"))
}
