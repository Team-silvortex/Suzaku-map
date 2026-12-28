package dev.suzaku.android.ime

import android.content.ClipData
import android.content.Intent
import android.content.pm.ActivityInfo
import android.os.SystemClock
import android.view.MotionEvent
import android.widget.TextView

private class TrialClipboard {
    var reads = 0
    var contents: ClipData? = null

    fun put(text: String, hidden: Boolean = false) {
        contents = ClipData.newPlainText("sample", text).apply {
            if (hidden) description.extras = android.os.PersistableBundle().apply {
                putBoolean("android.content.extra.IS_SENSITIVE", true)
            }
        }
    }
}

private fun ImeTestSession.withTrialClipboard(block: TrialClipboard.() -> Unit) {
    val app = context.applicationContext as ImePreviewApplication
    val trial = TrialClipboard()
    app.sampleClipboard = {
        trial.reads++
        trial.contents
    }
    try {
        trial.block()
    } finally {
        app.sampleClipboard = null
    }
}

private fun ImeTestSession.openTrialClipboard() {
    showTool(R.id.toolClipboard)
    click("toolClipboard")
    await("clipboard preview") { imeView("clipboardPreview") != null }
}

private fun ImeTestSession.clipboardMessage(label: Int, view: Int = R.id.clipboardPreview) = onMain {
    (activeView(view) as? TextView)?.text?.toString() == captions.getString(label)
}

internal fun ImeTestSession.aChangedClipboardNeverReplacesAnActiveSpellingOnTheFirstPaste() = withTrialClipboard {
    chooseLanguage("languageChinese")
    type("nihao")
    expect(screen.first, "nihao", 0)
    val prefix = "a".repeat(80)
    put(prefix + "one")
    openTrialClipboard()
    check(reads == 1)
    captureKeyboard("clipboard-long")
    // Both values have the same first eighty characters and timestamp.
    put(prefix + "two")
    click("clipboardPasteButton")
    expect(screen.first, "nihao", 0)
    check(reads == 2)
    check(clipboardMessage(R.string.clipboard_changed, R.id.clipboardStatus))
    captureKeyboard("clipboard-changed")
    expectUnclipped(R.id.clipboardStatus, R.id.clipboardRefreshButton, R.id.clipboardPasteButton)
    onMain {
        val preview = checkNotNull(activeView(R.id.clipboardPreview)) as TextView
        val layout = checkNotNull(preview.layout)
        check(preview.text.endsWith("two") && preview.height - preview.compoundPaddingTop -
            preview.compoundPaddingBottom >= layout.getLineBottom(0))
        if (preview.maxLines == 1) {
            check(layout.getEllipsisStart(0) + layout.getEllipsisCount(0) <= preview.length() - 3)
        }
    }
    click("clipboardPasteButton")
    expect(screen.first, "nihao" + prefix + "two")
    check(reads == 3 && clipboardMessage(R.string.clipboard_pasted, R.id.clipboardStatus))
}

internal fun ImeTestSession.clipboardPasteKeepsTheSpellingAndCannotReadOrInsertOnASlideOff() = withTrialClipboard {
    chooseLanguage("languageChinese")
    type("nihao")
    expect(screen.first, "nihao", 0)
    put(" 👋")
    showTool(R.id.toolClipboard)
    leaveAction(R.id.toolClipboard, returnInside = true)
    check(reads == 0 && imeView("clipboardDrawer") == null)
    openTrialClipboard()
    leaveAction(R.id.clipboardPasteButton, returnInside = false)
    leaveAction(R.id.clipboardRefreshButton, returnInside = true)
    check(reads == 1)
    expect(screen.first, "nihao", 0)
    click("clipboardPasteButton")
    expect(screen.first, "nihao 👋")
    check(reads == 2)
}

internal fun ImeTestSession.clipboardNeverExpandsAnIntentOrUriAndHonoursEarlierSensitivityFlags() = withTrialClipboard {
    put("hidden sample", hidden = true)
    openTrialClipboard()
    check(clipboardMessage(R.string.clipboard_sensitive))
    captureKeyboard("clipboard-hidden")
    click("clipboardPasteButton")
    expect(screen.first, "hidden sample")
    check(clipboardMessage(R.string.clipboard_sensitive))
    val uri = android.net.Uri.parse("sample://offline/only")
    for (entry in listOf(ClipData.newRawUri("sample", uri), ClipData.newIntent("sample", Intent("sample.action")), null)) {
        contents = entry
        click("clipboardRefreshButton")
        check(clipboardMessage(R.string.clipboard_empty))
        check(imeView("clipboardPasteButton")?.isEnabled == false)
    }
    check(reads == 5)
}

internal fun ImeTestSession.refreshingAClipboardPreviewCancelsTheOtherThumbAndNeverExposesANewSecret() = withTrialClipboard {
    put("first")
    openTrialClipboard()
    val time = SystemClock.uptimeMillis()
    val held = onMain {
        checkNotNull(activeView(R.id.clipboardPasteButton)).apply {
            touch(MotionEvent.ACTION_DOWN, pressTime = time)
        }
    }
    put("second", hidden = true)
    click("clipboardRefreshButton")
    check(clipboardMessage(R.string.clipboard_sensitive))
    onMain { held.touch(MotionEvent.ACTION_UP, pressTime = time) }
    instrumentation.waitForIdleSync()
    expect(screen.first, "")
    check(reads == 2)
    put("third", hidden = true)
    click("clipboardPasteButton")
    expect(screen.first, "")
    check(clipboardMessage(R.string.clipboard_sensitive))
    check(clipboardMessage(R.string.clipboard_changed, R.id.clipboardStatus))
    click("clipboardPasteButton")
    expect(screen.first, "third")
    check(reads == 4)
    click("toolKeyboard")
    onMain {
        val preview = ownedPanel().findViewById<TextView>(R.id.clipboardPreview)
        check(preview.text.toString() == captions.getString(R.string.clipboard_empty))
    }
}

internal fun ImeTestSession.clipboardActionsFitTheFirstFrameWithLongTextAndStayInsideTheirEditor() = withTrialClipboard {
    val wide = landscapeFrom(bounds(R.id.imePanel))
    onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
    awaitPanel("landscape clipboard", wide)
    put("A synthetic multilingual example 示例 ".repeat(10))
    openTrialClipboard()
    captureKeyboard("clipboard-wide")
    expectUnclipped(R.id.clipboardPasteButton, R.id.clipboardRefreshButton, R.id.clipboardStatus)
    val time = SystemClock.uptimeMillis()
    val held = onMain {
        checkNotNull(activeView(R.id.clipboardPasteButton)).apply {
            touch(MotionEvent.ACTION_DOWN, pressTime = time)
        }
    }
    focus(screen.password, R.string.candidate_secure_input)
    onMain { held.touch(MotionEvent.ACTION_UP, pressTime = time) }
    instrumentation.waitForIdleSync()
    check(reads == 1 && imeView("clipboardDrawer") == null)
    expect(screen.password, "")
    expect(screen.first, "")
    focus(screen.second, R.string.candidate_empty)
    put("changed")
    openTrialClipboard()
    check(reads == 2)
    click("clipboardPasteButton")
    expect(screen.second, "changed")
}

internal fun ImeTestSession.aClipboardTapNeverChoosesAnUnseenLocalConversion() = withTrialClipboard {
    chooseLanguage("languageChinese")
    type("nihao")
    expect(screen.first, "nihao", 0)
    put("!")
    openTrialClipboard()
    click("clipboardPasteButton")
    expect(screen.first, "nihao!")
}
