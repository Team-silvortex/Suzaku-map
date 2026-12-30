package dev.suzaku.android.ime

import android.view.MotionEvent
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.TextView
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.atomic.AtomicInteger
import kotlin.math.roundToInt

// Reading each key back through accessibility can introduce a real pause.
// Keep a continuous run of presses in one turn of the keyboard's UI queue.
private fun ImeTestSession.typeBurst(letters: String) = onMain {
    for (letter in letters) {
        val key = softButton(letter.toString())
        check(key.isEnabled && key.performClick())
    }
}

internal fun ImeTestSession.hybridLongDuplicateKeepsAFullWordReachable() {
    val calls = ConcurrentLinkedQueue<String>()
    val input = "wodudaozheyiyele"
    val word = "我读到这一页了"
    withHybrid({ language, spelling ->
        calls.add("$language/$spelling")
        if (calls.size == 1) arrayOf("timeout") else arrayOf("ok", word)
    }) {
        typeBurst(input)
        waitForHybrid(captions.getString(R.string.hybrid_retry), word)
        check(calls.toList() == listOf("zh/$input")) { "Unexpected calls before Retry: $calls" }
        captureKeyboard("lead-before-duplicate")
        click("smartAction")
        waitForHybrid(word)
        await("lead and local strip painted together") {
            onMain {
                val strip = activeView(R.id.candidateStrip) as ViewGroup
                val rail = activeView(R.id.smartText) as TextView
                (strip.parent as SuzakuCandidateScrollView).wordsDrawn && !rail.isLayoutRequested && !strip.isLayoutRequested
            }
        }
        captureKeyboard("lead-after-duplicate")
        val wheel = captions.getString(R.string.fan_open, word + "，", 2)
        val hasLead = onMain {
            val lead = activeView(R.id.smartText) as TextView
            val first = neighbours().firstOrNull()
            val visible = lead.showsWholeLine()
            val local = first?.text?.toString() == word && first.showsWholeLine()
            check(local != visible) {
                "Duplicate lead width=${lead.width} visible=$visible, local width=${first?.width} complete=$local"
            }
            if (!visible && first != null) {
                check(lead.textSize <= first.textSize * 1.25f) {
                    "Clipped preview dominates the complete word: ${lead.textSize} vs ${first.textSize}"
                }
            }
            if (visible) {
                checkNotNull(first)
                check(first.contentDescription == wheel && first.text.toString() == captions.getString(R.string.fan_more) + " ×2") {
                    "Expected a continuation count beside the whole conversion, saw " + first.text
                }
                val port = (first.parent as ViewGroup).parent as SuzakuCandidateScrollView
                val suffix = first.text.lastIndexOf('×')
                val layout = first.layout
                check(first.right <= port.width &&
                    layout.getEllipsisStart(0) + layout.getEllipsisCount(0) <= suffix) {
                    "End of group at ${first.right} outside ${port.width}, or count clipped"
                }
                check(first.textSize <= lead.textSize * 1.25f) {
                    "Continuation count dominates the conversion: ${first.textSize} vs ${lead.textSize}"
                }
                val minimum = first.resources.getDimensionPixelSize(R.dimen.candidate_touch_height)
                check(first.width >= minimum && first.height >= minimum)
                check("，，" !in wheel) { "Repeated speech separator in $wheel" }
            }
            visible
        }
        if (hasLead) {
            click("candidateStrip", wheel)
            await("two local endings keep the original phrase") {
                imeView("fanPreview")?.text?.toString() == "我读到这一页了，我先做个记号。"
            }
            expect(screen.first, input, 0)
            captureKeyboard("lead-open-endings")
            click("fanCancel")
            waitForHybrid(word)
        }
        key(finishTyping)
        expect(screen.first, word)
        check(calls.toList() == listOf("zh/$input", "zh/$input")) { "Unexpected calls after Retry: $calls" }
    }
}

internal fun ImeTestSession.hybridRestoresTheLocalLeadAfterAnEditBackToTheSamePage() {
    val calls = AtomicInteger()
    withHybrid({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "你好")
    }) {
        type("nihao")
        waitForHybrid("你好")
        await("the local duplicate has left the row") {
            onMain { neighbours().isNotEmpty() && neighbours().none { it.text.toString() == "你好" } }
        }
        onMain {
            // Both edits finish before the pending layout. The final native
            // page looks unchanged but its matching AI answer has gone away.
            activeView(R.id.candidateStrip)!!.requestLayout()
            for (label in listOf("x", "Backspace")) {
                val button = softButton(label)
                button.touch(MotionEvent.ACTION_DOWN)
                button.touch(MotionEvent.ACTION_UP)
            }
        }
        expect(screen.first, "nihao", 0)
        await("complete local first word after erasing the last edit", {
            onMain { "lead=${leadText()} locals=${neighbours().map { it.text }}" }
        }) {
            onMain {
                leadText() != "你好" && neighbours().firstOrNull()?.let {
                    it.text.toString() == "你好" && it.showsWholeLine()
                } == true
            }
        }
        key(finishTyping)
        expect(screen.first, "你好")
        check(calls.get() == 1)
    }
}

internal fun ImeTestSession.hybridLongDuplicateComesBackAtTheStartAfterANarrowerLayout() =
    checkDuplicateAcrossWidths(pause = false)

internal fun ImeTestSession.hybridLongDuplicateAfterAPauseDoesNotRepeatEitherRequestOnResize() =
    checkDuplicateAcrossWidths(pause = true)

private fun ImeTestSession.checkDuplicateAcrossWidths(pause: Boolean) {
    val calls = ConcurrentLinkedQueue<String>()
    val prefix = "wodudaozhe"
    val input = "wodudaozheyiyele"
    val word = "我读到这一页了"
    val expected = if (pause) listOf("zh/$prefix", "zh/$input") else listOf("zh/$input")
    withHybrid({ language, spelling ->
        calls.add("$language/$spelling")
        arrayOf("ok", if (spelling == prefix) "我读到这" else word)
    }) {
        if (pause) {
            typeBurst(prefix)
            waitForHybrid("我读到这")
            expect(screen.first, prefix, 0)
            typeBurst(input.removePrefix(prefix))
        } else {
            typeBurst(input)
        }
        waitForHybrid(word)
        expect(screen.first, input, 0)
        check(calls.toList() == expected) { "Unexpected calls before resizing: $calls" }
        val port = onMain { activeView(R.id.candidateScroll) as SuzakuCandidateScrollView }
        val rail = onMain { activeView(R.id.smartAction)!!.parent as SmartCandidateRail }
        val params = onMain { rail.layoutParams as LinearLayout.LayoutParams }
        val original = LinearLayout.LayoutParams(params)
        // Only constrain the actual row in this test. A window resize can
        // rebuild the entire dock and would not prove same-page behaviour.
        fun fit(dp: Int, full: Boolean) {
            val pixels = (dp * context.resources.displayMetrics.density).roundToInt()
            onMain {
                rail.layoutParams = LinearLayout.LayoutParams(original).apply {
                    weight = 0f
                    width = pixels
                }
            }
            await("the same lead at $dp dp, full=$full") {
                onMain {
                    val label = activeView(R.id.smartText) as TextView
                    rail.width == pixels && !rail.isLayoutRequested && !label.isLayoutRequested &&
                        leadText() == word && label.showsWholeLine() == full
                }
            }
            instrumentation.waitForIdleSync()
        }
        try {
            fit(120, full = true)
            await("a complete lead replaces its duplicate") {
                onMain { neighbours().isNotEmpty() && neighbours().none { it.text.toString() == word } }
            }
            await("the group has its measured caption") {
                onMain { port.wordsDrawn && !port.isLayoutRequested && !neighbours().first().isLayoutRequested }
            }
            if (!pause) captureKeyboard("lead-before-browsing")
            val caption = onMain {
                val first = neighbours().first()
                val count = first.layout.getEllipsisCount(0)
                val name = first.text.toString()
                "$name ($count hidden)" to (count == 0 && name.endsWith("×2") && first.right <= port.width)
            }
            onMain {
                port.scrollTo(12, 0)
                check(port.scrollX == 12)
            }
            fit(72, full = false)
            onMain {
                check(port.scrollX == 12 && neighbours().none { it.text.toString() == word })
                port.scrollTo(0, 0)
            }
            waitForHybrid(word, word)
            key(finishTyping)
            expect(screen.first, word)
            check(calls.toList() == expected) { "Unexpected calls after resizing: $calls" }
            check(caption.second) { "Opening the wheel was labelled ${caption.first}" }
        } finally {
            onMain { rail.layoutParams = original }
        }
    }
}
