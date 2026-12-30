package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.graphics.Rect
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.TextView

internal fun ImeTestSession.aToolLoadsOnlyItsOwnControlsAndReusesThemUntilRebuild() {
    val app = context.applicationContext as ImePreviewApplication
    val speech = SyntheticSpeech()
    var reads = 0
    val loaded = mutableMapOf<Int, View>()
    // Use the actual view tree, including GONE controls. Accessibility alone
    // cannot distinguish an uninflated tool from one behind the active tool.
    val tools = listOf(R.id.stickerDrawer, R.id.handwriteCanvas, R.id.clipboardPreview, R.id.voiceTranscriptInput)
    fun checkViews(open: Int? = null) = onMain {
        val root = ownedPanel()
        val created = tools.mapNotNull { root.findViewById<View>(it) }
        if (open != null && open !in loaded) loaded[open] = checkNotNull(root.findViewById<View>(open))
        check(created.toSet() == loaded.values.toSet()) {
            "Expected ${loaded.size} requested tools, found ${created.size}"
        }
        check(loaded.values.all { it.isAttachedToWindow })
        check(listOf(R.id.stickerDrawer, R.id.handwriteDrawer, R.id.clipboardDrawer, R.id.voiceDrawer)
            .count { root.findViewById<View>(it)?.isShown == true } == if (open == null) 0 else 1)
    }
    fun keys() {
        click("toolKeyboard")
        await("return from tool") { imeView("keyboardRows") != null }
        checkViews()
        expect(screen.first, "hi", 0)
    }
    try {
        app.speech = speech
        app.sampleClipboard = { reads++; null }
        // Force a new dock even when an earlier case already opened a tool.
        changeKeyboard(KeyboardChange.Theme(SuzakuSkin.QINGLONG))
        expectSkin(SuzakuSkin.QINGLONG)
        type("hi")
        expect(screen.first, "hi", 0)
        checkViews()
        repeat(2) { round ->
            openStickers()
            checkViews(R.id.stickerDrawer)
            keys()
            showTool(R.id.toolHandwrite)
            click("toolHandwrite")
            await("canvas") { imeView("handwriteStatus") != null }
            checkViews(R.id.handwriteCanvas)
            expectUnclipped(R.id.handwriteTitle, R.id.handwriteStatus, R.id.handwriteApplyButton, R.id.handwriteClearButton,
                R.id.handwriteCanvas)
            if (round == 0) captureKeyboard("handwriting-ready")
            keys()
            check(reads == round)
            showTool(R.id.toolClipboard)
            click("toolClipboard")
            await("clipboard panel") { imeView("clipboardPreview") != null }
            checkViews(R.id.clipboardPreview)
            expectUnclipped(R.id.clipboardStatus, R.id.clipboardRefreshButton, R.id.clipboardPasteButton)
            keys()
            check(reads == round + 1 && speech.languages.size == round)
            showTool(R.id.toolVoice)
            click("toolVoice")
            await("listen") { imeView("voiceListenButton")?.text == captions.getString(R.string.voice_stop) }
            checkViews(R.id.voiceTranscriptInput)
            keys()
            check(speech.languages.size == round + 1 && speech.cancelled == round + 1)
        }
        changeKeyboard(KeyboardChange.Theme(SuzakuSkin.SUZAKU))
        expectSkin(SuzakuSkin.SUZAKU)
        check(onMain { loaded.values.none { it.isAttachedToWindow } })
        loaded.clear()
        checkViews()
        expect(screen.first, "hi", 0)
        check(reads == 2 && speech.languages.size == 2)
    } finally {
        app.speech = null
        app.sampleClipboard = null
    }
}

internal fun ImeTestSession.retiredToolButtonsCannotOpenDrawersInTheNewKeyboard() {
    val landscape = landscapeFrom(bounds(R.id.imePanel))
    type("hi")
    expect(screen.first, "hi", 0)
    click("toolMore")
    bounds(R.id.toolHandwrite)
    val old = onMain {
        val panel = ownedPanel()
        val tools = listOf(R.id.toolHandwrite, R.id.toolClipboard, R.id.toolMore)
            .map { panel.findViewById<View>(it) }
        screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
        tools
    }
    awaitPanel("replacement keyboard for retired tools") {
        old.none { tool -> tool.isAttachedToWindow } && landscape(it)
    }
    onMain {
        val panel = ownedPanel()
        val more = panel.findViewById<View>(R.id.toolMore)
        val wasOpen = more.isSelected
        val rows = panel.findViewById<View>(R.id.keyboardRows)
        check(rows.isShown)
        old.forEach {
            it.performClick()
            check(more.isSelected == wasOpen && rows.isShown) {
                "Detached ${it.resources.getResourceEntryName(it.id)} changed the active keyboard"
            }
        }
    }
    check(imeView("handwriteStatus") == null && imeView("clipboardPreview") == null)
    // A new dock can draw while the app is replacing the composing range.
    // The old clicks above must already be harmless during that handoff.
    expect(screen.first, "hi", 0)
    key("Backspace")
    expect(screen.first, "h", 0)
}

internal fun ImeTestSession.aHandwritingWordPickedAtTheEdgeStaysReadableAfterCancellingAStroke() {
    click("toolMore")
    click("toolHandwrite")
    await("handwriting drawer") { imeView("handwriteStatus") != null }
    drawHorizontalStroke()
    expect(screen.first, "wave", 0)
    val first = settledHandwritingWord(0, "wave")
    val pressed = onMain {
        val strip = first.parent as LinearLayout
        val viewport = strip.parent as HorizontalScrollView
        val next = strip.getChildAt(1) as TextView
        // Expose the right part of the word when the choices can scroll.
        viewport.scrollTo(next.left + next.width / 3, 0)
        // Dispatch through the real scroller. A centered single-line
        // TextView's own content coordinates can be far outside its bounds.
        val left = strip.left + next.left - viewport.scrollX
        val start = maxOf(0, left)
        val end = minOf(viewport.width, left + next.width)
        check(start < end)
        val x = (start + end) / 2f
        val press = android.os.SystemClock.uptimeMillis()
        viewport.touch(MotionEvent.ACTION_DOWN, x, press)
        val immediate = next.isPressed
        viewport.touch(MotionEvent.ACTION_UP, x, press)
        immediate
    }
    instrumentation.waitForIdleSync()
    onMain {
        check(!first.isSelected) { "The quick tap left the initial word selected (pressed on down=$pressed)" }
    }
    expect(screen.first, "line", 0)
    val picked = settledHandwritingWord(1, "line")
    onMain {
        val canvas = ownedPanel().findViewById<SuzakuHandwriteCanvasView>(R.id.handwriteCanvas)
        val apply = ownedPanel().findViewById<View>(R.id.handwriteApplyButton)
        check(picked.isSelected && !first.isSelected && apply.isEnabled)
        canvas.touch(MotionEvent.ACTION_DOWN, 2f)
        check(!apply.isEnabled && !picked.isEnabled)
        canvas.touch(MotionEvent.ACTION_CANCEL)
        check(apply.isEnabled && picked.isEnabled && picked.isSelected && !first.isSelected)
    }
    captureKeyboard("pen-cancelled")
    expect(screen.first, "line", 0)
    click("handwriteApplyButton")
    expect(screen.first, "line")
}

internal fun ImeTestSession.cancelledStrokeAndClearedRecognitionKeepTheTypedDraft() {
    type("hi")
    click("toolMore")
    click("toolHandwrite")
    await("handwriting drawer") { imeView("handwriteStatus") != null }
    onMain {
        val root = ownedPanel()
        val canvas = root.findViewById<SuzakuHandwriteCanvasView>(R.id.handwriteCanvas)
        canvas.touch(MotionEvent.ACTION_DOWN, 2f)
        canvas.touch(MotionEvent.ACTION_MOVE)
        canvas.touch(MotionEvent.ACTION_CANCEL)
        check(canvas.strokeGroups().isEmpty())
        canvas.touch(MotionEvent.ACTION_DOWN, 2f)
        canvas.touch(MotionEvent.ACTION_UP)
        check(canvas.strokeGroups().size == 1)
        check(root.findViewById<View>(R.id.handwriteClearButton).performClick())
        canvas.touch(MotionEvent.ACTION_DOWN, 2f)
        canvas.touch(MotionEvent.ACTION_UP)
        check(root.findViewById<View>(R.id.toolKeyboard).performClick())
        check(root.findViewById<View>(R.id.toolMore).performClick())
        check(root.findViewById<View>(R.id.toolHandwrite).performClick())
        val status = root.findViewById<TextView>(R.id.handwriteStatus)
        check(status.text == captions.getString(R.string.handwrite_status_idle))
    }
    instrumentation.waitForIdleSync()
    click("toolKeyboard")
    key("t")
    expect(screen.first, "hit", 0)
}

internal fun ImeTestSession.removedHandwritingChipsCannotReplaceANewDraft() {
    click("toolMore")
    click("toolHandwrite")
    await("handwriting drawer") { imeView("handwriteStatus") != null }
    onMain {
        val canvas = ownedPanel().findViewById<SuzakuHandwriteCanvasView>(R.id.handwriteCanvas)
        canvas.touch(MotionEvent.ACTION_DOWN, 2f)
        canvas.touch(MotionEvent.ACTION_UP)
    }
    expect(screen.first, "wave", 0)
    val old = onMain {
        val root = ownedPanel()
        val strip = root.findViewById<LinearLayout>(R.id.handwriteCandidateStrip)
        val chip = checkNotNull(strip.getChildAt(1))
        check(root.findViewById<View>(R.id.handwriteClearButton).performClick())
        check(chip.performClick())
        check(strip.childCount == 0)
        chip
    }
    focus(screen.second, R.string.candidate_empty)
    key("x")
    expect(screen.second, "x", 0)
    click("toolMore")
    click("toolHandwrite")
    onMain { check(old.performClick()) }
    click("toolKeyboard")
    key("y")
    expect(screen.second, "xy", 0)
}

internal fun ImeTestSession.slidingOffThePictureOrTextActionKeepsTheStickerInReview() {
    val field = onMain { screen.imageField() }
    focus(field, R.string.candidate_empty)
    openStickers()
    click("stickerGrid", captions.getString(R.string.sticker_holiday))
    for (button in listOf(R.id.stickerInsert, R.id.stickerFallback)) {
        for (back in listOf(false, true)) {
            leaveAction(button, back)
            check(screen.pictures.isEmpty()) { "Picture sent on release outside the button" }
            check(onMain { activeView(R.id.stickerReview) != null })
            expect(field, "")
        }
    }
    click("stickerInsert")
    await("one deliberate picture insert") { screen.pictures.size == 1 }
    expect(field, "")
}

private fun ImeTestSession.openStickers() {
    showTool(R.id.toolStickers)
    click("toolStickers")
    await("sticker picker") { imeView("stickerGrid") != null }
    expectUnclipped(R.id.stickerPack, R.id.stickerEmoji, R.id.stickerGrid)
}

internal fun ImeTestSession.stickersUseExplicitReviewAndTemporaryPngAccessOnlyInReceivingEditors() {
    val field = onMain { screen.imageField() }
    focus(field, R.string.candidate_empty)
    openStickers()
    captureKeyboard("stickers", field)
    click("stickerGrid", captions.getString(R.string.sticker_holiday))
    await("choose image or text") { imeView("stickerInsert") != null }
    captureKeyboard("sticker-confirm", field)
    expectUnclipped(R.id.stickerBack, R.id.stickerReview, R.id.stickerInsert, R.id.stickerFallback)
    check(screen.pictures.isEmpty())
    click("stickerInsert")
    await("one sticker") { screen.pictures.size == 1 }
    val (info, flags) = screen.pictures.single()
    check(flags == android.view.inputmethod.InputConnection.INPUT_CONTENT_GRANT_READ_URI_PERMISSION)
    check(info.contentUri == SuzakuSticker.HOLIDAY.uri && info.description.hasMimeType("image/png"))
    expect(field, "")
    for (item in SuzakuSticker.entries) {
        val resolver = context.contentResolver
        check(resolver.getType(item.uri) == "image/png")
        val size = checkNotNull(resolver.query(item.uri, null, null, null, null)).use {
            check(it.moveToFirst() && it.getString(0) == item.filename)
            it.getLong(1)
        }
        val png = checkNotNull(resolver.openInputStream(item.uri)).use { it.readBytes() }
        check(size == png.size.toLong() && size in 512L..524288L)
        val bitmap = android.graphics.BitmapFactory.decodeByteArray(png, 0, png.size)
        check(bitmap.width == 512 && bitmap.height == 512)
        check(bitmap.getPixel(0, 0) == 0 && bitmap.getPixel(256, 256) != 0)
        bitmap.recycle()
    }
    openStickers()
    click("stickerGrid", captions.getString(R.string.sticker_think))
    val obsolete = onMain { ownedPanel().findViewById<View>(R.id.stickerInsert) }
    focus(screen.password, R.string.candidate_secure_input)
    onMain { obsolete.performClick() }
    if (imeView("toolMore") != null) click("toolMore")
    check(imeView("toolStickers") == null && screen.pictures.size == 1)
    expect(screen.password, "")
}

private fun ImeTestSession.checkStickerHint(expected: String) {
    await("fully readable sticker notice") {
        onMain {
            val matches = ArrayList<View>()
            ownedPanel().findViewById<View>(R.id.stickerDrawer)
                .findViewsWithText(matches, expected, View.FIND_VIEWS_WITH_TEXT)
            matches.singleOrNull { it is TextView && it.text == expected }?.let(::unclipped) == true
        }
    }
}

internal fun ImeTestSession.decliningAPictureLeavesTextOptionalAndCannotFollowTheNextEditor() {
    val field = onMain { screen.imageField(accept = false) }
    focus(field, R.string.candidate_empty)
    openStickers()
    val art = bounds(R.id.stickerGrid)
    click("stickerGrid", captions.getString(R.string.sticker_holiday))
    val textBounds = bounds(R.id.stickerFallback)
    for (action in listOf(bounds(R.id.stickerInsert), textBounds)) {
        check(!Rect.intersects(art, action)) { "A second tap on a bird at $art can insert at $action" }
    }
    expectUnclipped(R.id.stickerInsert, R.id.stickerFallback)
    checkStickerHint(captions.getString(R.string.sticker_warn))
    checkStickerHint(SuzakuSticker.HOLIDAY.fallback)
    val (image, alternative) = onMain {
        ownedPanel().findViewById<View>(R.id.stickerInsert) to
            ownedPanel().findViewById<View>(R.id.stickerFallback)
    }
    click("stickerInsert")
    await("one refused image, no second picture action") {
        screen.pictures.size == 1 && imeView("stickerInsert") == null
    }
    checkStickerHint(captions.getString(R.string.sticker_failed))
    checkStickerHint(SuzakuSticker.HOLIDAY.fallback)
    expectUnclipped(R.id.stickerFallback)
    check(bounds(R.id.stickerFallback) == textBounds)
    onMain { image.performClick() }
    expect(field, "")
    focus(screen.first, R.string.candidate_empty)
    openStickers()
    click("stickerGrid", captions.getString(R.string.sticker_wave))
    expectUnclipped(R.id.stickerFallback)
    checkStickerHint(captions.getString(R.string.sticker_text_only))
    checkStickerHint(SuzakuSticker.WAVE.fallback)
    check(imeView("stickerInsert") == null)
    onMain {
        image.performClick()
        alternative.performClick()
    }
    instrumentation.waitForIdleSync()
    expect(field, "")
    expect(screen.first, "")
    click("stickerFallback")
    expect(screen.first, SuzakuSticker.WAVE.fallback)
    check(screen.pictures.size == 1)
}

internal fun ImeTestSession.onlyBundledPngNamesAreReadableAndEditorsMustAcceptPng() {
    val info = EditorInfo()
    check(!SuzakuSticker.supported(info))
    for (type in listOf("text/plain", "image/jpeg", "image/gif", "")) {
        info.contentMimeTypes = arrayOf(type)
        check(!SuzakuSticker.supported(info))
    }
    for (type in listOf("image/png", "image/*", "*/*")) {
        info.contentMimeTypes = arrayOf("image/jpeg", type)
        check(SuzakuSticker.supported(info))
    }
    val resolver = context.contentResolver
    val wave = SuzakuSticker.WAVE.uri
    val provider = checkNotNull(context.packageManager.resolveContentProvider(checkNotNull(wave.authority), 0))
    check(!provider.exported && provider.grantUriPermissions)
    val unsupported = listOf(
        wave.buildUpon().appendPath("more").build(),
        wave.buildUpon().appendQueryParameter("size", "large").build(),
        wave.buildUpon().path("/v1/unavailable.png").build()
    )
    for (uri in unsupported) {
        check(resolver.getType(uri) == null)
        check(resolver.query(uri, null, null, null, null) == null)
        check(runCatching { resolver.openFileDescriptor(uri, "r")?.use {} }.exceptionOrNull()
            is java.io.FileNotFoundException)
    }
    check(runCatching { resolver.openFileDescriptor(wave, "rw")?.use {} }.exceptionOrNull()
        is java.io.FileNotFoundException)
}

internal fun ImeTestSession.textOnlyStickerFallbackAndEmojiNeverOverwriteACompositionOrSendAChat() {
    type("hi")
    openStickers()
    click("stickerGrid", captions.getString(R.string.sticker_wave))
    check(imeView("stickerInsert") == null && imeView("stickerFallback") != null)
    expectUnclipped(R.id.stickerFallback)
    expect(screen.first, "hi", 0)
    click("stickerFallback")
    val draft = "hi" + SuzakuSticker.WAVE.fallback
    expect(screen.first, draft, 0)
    openStickers()
    click("stickerEmoji")
    expectUnclipped(R.id.stickerGrid)
    captureKeyboard("emoji")
    onMain {
        val grid = ownedPanel().findViewById<ViewGroup>(R.id.stickerGrid)
        val reactions = buildList {
            for (row in 0 until grid.childCount) {
                val line = grid.getChildAt(row) as ViewGroup
                for (index in 0 until line.childCount) {
                    val button = line.getChildAt(index) as TextView
                    val glyph = button.text.toString()
                    check(button.paint.hasGlyph(glyph)) { "Missing emoji at $row, $index" }
                    check(unclipped(button)) {
                        "Clipped emoji at $row, $index in ${button.width}×${button.height}, " +
                            "line=${button.layout.getLineMax(0)}×${button.layout.height}, " +
                            "layout=${button.layout.width}, requested=${button.isLayoutRequested}"
                    }
                    add(glyph)
                }
            }
        }
        check(reactions.size == 18 && reactions.distinct().size == 18)
    }
    click("stickerGrid", "😂")
    expect(screen.first, draft + "😂", 0)
    click("toolAssistant")
    openStickers()
    click("stickerEmoji")
    click("stickerGrid", "🎄")
    expectChat("🎄")
    click("toolAssistant")
    expect(screen.first, draft + "😂", 0)
    check(screen.pictures.isEmpty())
}
