package dev.suzaku.android.ime

import android.content.Intent
import android.graphics.Rect
import android.os.SystemClock
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.view.inputmethod.EditorInfo
import android.view.inspector.WindowInspector
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Spinner
import android.widget.TextView
import androidx.test.platform.app.InstrumentationRegistry
import java.util.concurrent.ConcurrentLinkedQueue
import org.junit.After
import org.junit.Assert.*
import org.junit.Test

/** A single activity stack in a disposable debug app. The only save and
 * network actions here target the local .invalid fixture, never a provider. */
class ByokFlowTest {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val app = instrumentation.targetContext.applicationContext as ImePreviewApplication
    private val store = ModelCredentialStore(app)
    private val smart = AssistantAccess.smart(app)
    private val chat = AssistantAccess(app)
    private val calls = ConcurrentLinkedQueue<String>()
    private var launcher: SuzakuPanelActivity? = null
    private lateinit var form: ModelCredentialActivity

    private fun <T> ui(block: () -> T): T = instrumentation.testUi(block)

    private fun until(what: String, condition: () -> Boolean) {
        val deadline = SystemClock.uptimeMillis() + 10_000
        do {
            if (ui(condition)) return
            SystemClock.sleep(32)
        } while (SystemClock.uptimeMillis() < deadline)
        error("Missing $what")
    }

    private fun view(id: Int): View = form.findViewById(id)
    private fun field(id: Int): EditText = form.findViewById(id)
    private fun text(id: Int) = form.findViewById<TextView>(id).text.toString()

    /** Inspect only the layout of fixed labels, never the secure editor. */
    private fun readable(vararg ids: Int) {
        for (id in ids) {
            val name = app.resources.getResourceEntryName(id)
            until("layout for $name") { view(id).isShown && view(id).isLaidOut && !view(id).isLayoutRequested }
            ui { verifyLabel(id, name) }
        }
    }

    private fun verifyLabel(id: Int, name: String) {
        val control = view(id)
        val label = (if (control is Spinner) control.selectedView else control) as? TextView
            ?: error("Missing label $name")
        val layout = checkNotNull(label.layout)
        check(control.isShown && !control.isLayoutRequested && layout.lineCount > 0 &&
            layout.getLineEnd(layout.lineCount - 1) == label.text.length &&
            layout.height <= label.height - label.compoundPaddingTop - label.compoundPaddingBottom &&
            (0 until layout.lineCount).all { line ->
                // Wrapped lines can have an invisible trailing space beyond the right edge.
                layout.getEllipsisCount(line) == 0 && layout.getLineMax(line) <= layout.width + 1
            }
        ) {
            "Incomplete $name in ${label.width}×${label.height}, layout ${layout.width}×${layout.height}, " +
                (0 until layout.lineCount).joinToString { "${layout.getLineMax(it)}/${layout.getLineWidth(it)}" }
        }
    }

    // A label can be present and entirely within its button while a word is
    // split between two lines. Check only the fixed captions on the selectors.
    private fun checkSelectors(items: List<TextView>) {
        val failures = items.mapNotNull { item ->
            val layout = checkNotNull(item.layout)
            val hits = Rect().also { item.getHitRect(it) }
            val minimum = (48 * item.resources.displayMetrics.density + .5f).toInt()
            val complete = layout.lineCount == 1 && layout.getLineEnd(0) == item.length() &&
                layout.getEllipsisCount(0) == 0 && layout.getLineMax(0) <= layout.width + 1 &&
                layout.height <= item.height - item.compoundPaddingTop - item.compoundPaddingBottom
            if (complete && hits.width() >= minimum && hits.height() >= minimum) null
            else "${item.resources.getResourceEntryName(item.id)} ${hits.width()}×${hits.height()} " +
                "(${layout.lineCount} lines, text ${item.textSize}px)"
        }
        check(failures.isEmpty()) { "Split labels or small targets: ${failures.joinToString()}" }
    }

    private fun click(id: Int) {
        until("enabled control " + app.resources.getResourceEntryName(id)) {
            form.hasWindowFocus() && view(id).isShown && view(id).isEnabled
        }
        ui { check(view(id).performClick()) }
        instrumentation.waitForIdleSync()
    }

    private fun confirm(allow: Boolean, expected: String) {
        val ok = android.R.id.button1
        val cancel = android.R.id.button2
        until("confirmation") { WindowInspector.getGlobalWindowViews().any { it.findViewById<Button>(ok) != null } }
        ui {
            val dialog = WindowInspector.getGlobalWindowViews().single { it.findViewById<Button>(ok) != null }
            val params = dialog.layoutParams as WindowManager.LayoutParams
            check(params.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
            val message = dialog.findViewById<TextView>(android.R.id.message).text
            check(message.contains(expected) && !message.contains("fixture-only-placeholder"))
            check(dialog.findViewById<Button>(if (allow) ok else cancel).performClick())
        }
        instrumentation.waitForIdleSync()
    }

    private fun setupFlow(test: (SuzakuPanelActivity) -> Unit) {
        check(BuildConfig.DEBUG && store.entry() == null && smart.read() == null && chat.read() == null)
        app.sample = { language, spelling, before, full ->
            check(before.isEmpty() && !full)
            calls.add("$language/$spelling")
            arrayOf("ok", "$spelling the usual time.")
        }
        val home = instrumentation.startActivitySync(
            Intent(app, SuzakuPanelActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        ) as SuzakuPanelActivity
        launcher = home
        until("launcher") { home.hasWindowFocus() }
        val monitor = instrumentation.addMonitor(ModelCredentialActivity::class.java.name, null, false)
        try {
            ui { check(home.findViewById<Button>(R.id.manageCredential).performClick()) }
            form = instrumentation.waitForMonitorWithTimeout(monitor, 10_000) as ModelCredentialActivity
        } finally {
            instrumentation.removeMonitor(monitor)
        }
        until("first provider step") {
            form.hasWindowFocus() && view(R.id.credentialSave).isEnabled && view(R.id.credentialForm).isShown
        }
        test(home)
    }

    @After fun closeFlow() {
        app.sample = null
        val home = launcher ?: return
        try {
            instrumentation.finishTestWindows(if (::form.isInitialized) form else null, home)
        } finally {
            val entry = store.entry()
            if (entry?.endpoint == ImePreviewApplication.PREVIEW_ENDPOINT) store.clear(entry)
        }
    }

    private fun saveFixture() {
        click(R.id.providerCustom)
        ui {
            field(R.id.credentialEndpoint).setText("https://smart.example.invalid/v1")
            check(text(R.id.fullDestination).contains(ImePreviewApplication.PREVIEW_ENDPOINT))
            field(R.id.credentialToken).setText("fixture-only-placeholder")
        }
        click(R.id.credentialSave)
        until("model step") { view(R.id.modelForm).isShown && view(R.id.modelTest).isEnabled }
        assertEquals(ImePreviewApplication.PREVIEW_ENDPOINT, store.entry()?.endpoint)
        ui {
            check(!view(R.id.credentialForm).isShown)
            check(field(R.id.credentialToken).text.isEmpty())
            check(!view(R.id.openAIModels).isShown)
            check(field(R.id.assistantModel).text.isEmpty())
            field(R.id.assistantModel).setText("fixture-model")
        }
        assertNull(smart.read())
        assertNull(chat.read())
        assertTrue(calls.isEmpty())
    }

    @Test fun homeTabsStayReachableWithoutMovingOrSubmittingPracticeText() = setupFlow { home ->
        ui { form.finish() }
        until("home tab") { home.hasWindowFocus() && home.findViewById<View>(R.id.panelTabs).isShown }
        val tabs = intArrayOf(R.id.panelTabHome, R.id.panelTabTyping, R.id.panelTabTheme, R.id.panelTabTools)
        val pages = intArrayOf(R.id.setupScroll, R.id.typingScroll, R.id.themeScroll, R.id.toolsScroll)
        fun section(id: Int) = home.findViewById<View>(id)
        val practice = home.findViewById<EditText>(R.id.practiceField)
        val smartPractice = home.findViewById<EditText>(R.id.assistantPractice)
        ui {
            check(practice.requestFocus())
            practice.setText("draft")
            practice.setSelection(2)
        }
        val nav = section(R.id.panelTabs)
        for (index in listOf(1, 2, 3, 0)) {
            ui { check(section(tabs[index]).performClick()) }
            until("panel page $index") {
                section(pages[index]).isShown && !section(pages[index]).isLayoutRequested && !nav.isLayoutRequested
            }
            ui {
                check(pages.indices.single { section(pages[it]).isShown } == index)
                check(tabs.indices.single { section(tabs[it]).isSelected } == index)
                check(!smartPractice.isShown && smartPractice.text.isEmpty())
                check(practice.text.toString() == "draft" && practice.selectionStart == 2)
                if (index != 0) check(!practice.hasFocus())
                val selected = section(pages[index]) as ScrollView
                selected.scrollTo(0, selected.getChildAt(0).height)
                val rect = Rect()
                check(nav.getGlobalVisibleRect(rect) && rect.width() == nav.width && rect.height() == nav.height)
                checkSelectors(tabs.map { section(it) as TextView })
                for (tab in tabs) {
                    val button = section(tab) as Button
                    check(button.getGlobalVisibleRect(rect) && rect.width() == button.width && rect.height() == button.height) {
                        "Section $index, tab ${button.text}, visible $rect, measured ${button.width} x ${button.height}, " +
                            "bar ${nav.width} x ${nav.height}, parent scroll ${nav.scrollX}, ${nav.scrollY}"
                    }
                }
                check(section(intArrayOf(R.id.manageCredential, R.id.voiceSetup, R.id.skinFollowSystem, R.id.showBubble)[index]).isShown)
            }
        }
        check(calls.isEmpty() && smart.read() == null && chat.read() == null)
    }

    @Test fun savedKeyPagesKeepNavigationVisibleAndSeparateTheTasks() = setupFlow {
        saveFixture()
        val tabs = intArrayOf(R.id.tabService, R.id.tabModel, R.id.tabTyping, R.id.tabChat)
        val pages = intArrayOf(R.id.servicePage, R.id.tryCard, R.id.typingPage, R.id.chatPage)
        fun checkRows(row: ViewGroup) {
            val items = (0 until row.childCount).map(row::getChildAt).filter(View::isShown)
            if (row is LinearLayout) items.zipWithNext().forEach { (first, next) ->
                val a = Rect().also { first.getHitRect(it) }
                val b = Rect().also { next.getHitRect(it) }
                check(!Rect.intersects(a, b)) { "Overlapping setup controls ${first.id}, ${next.id}" }
            }
            items.filterIsInstance<LinearLayout>().forEach(::checkRows)
        }
        val scroll = view(R.id.credentialScroll) as ScrollView
        fun frame(): Rect = Rect().also { rect ->
            val bar = view(R.id.setupTabs)
            check(bar.getGlobalVisibleRect(rect) && rect.width() == bar.width && rect.height() == bar.height)
        }
        readable(*tabs)
        val pinned = ui { frame() }
        fun checkPage(index: Int) {
            readable(R.id.simpleToggle, R.id.advancedToggle, *tabs)
            ui {
                checkSelectors((tabs + intArrayOf(R.id.simpleToggle, R.id.advancedToggle)).map { view(it) as TextView })
                check(frame() == pinned && scroll.scrollY == 0)
                check(tabs.indices.single { view(tabs[it]).isSelected } == index)
                check(pages.indices.single { view(pages[it]).isShown } == index)
                checkRows(scroll.parent as ViewGroup)
                checkRows(scroll.getChildAt(0) as ViewGroup)
                scroll.scrollTo(0, scroll.getChildAt(0).height)
                check(frame() == pinned)
            }
        }
        checkPage(1)
        click(R.id.goToTyping)
        checkPage(2)
        readable(R.id.levelQuick, R.id.levelBalanced, R.id.levelDeep, R.id.smartEnable)
        ui {
            val selectors = intArrayOf(R.id.levelQuick, R.id.levelBalanced, R.id.levelDeep)
            checkSelectors(selectors.map { view(it) as TextView })
        }
        click(R.id.tabChat)
        checkPage(3)
        readable(R.id.assistantEnable)
        click(R.id.tabService)
        checkPage(0)
        click(R.id.tabModel)
        checkPage(1)
        ui { check(text(R.id.assistantModel) == "fixture-model") }
        assertNull(smart.read())
        assertNull(chat.read())
        assertTrue(calls.isEmpty())
    }

    @Test fun hybridDisplayPreferenceDoesNotGrantAccessOrResumeTyping() = setupFlow {
        saveFixture()
        val local = SmartRequests.localSelected(app)
        val hybrid = SmartRequests.hybridSelected(app)
        try {
            ui {
                SmartRequests.selectLocal(app, true)
                SmartRequests.selectHybrid(app, false)
            }
            click(R.id.goToTyping)
            readable(R.id.typingHybrid)
            fun checked() = ui { (view(R.id.typingHybrid) as android.widget.CheckBox).isChecked }
            assertFalse(checked())
            click(R.id.typingHybrid)
            assertTrue(checked())
            assertTrue(SmartRequests.hybridSelected(app))
            click(R.id.tabChat)
            ui { check(!view(R.id.typingHybrid).isShown) }
            click(R.id.tabModel)
            click(R.id.goToTyping)
            assertTrue(checked())
            assertTrue(SmartRequests.localSelected(app))
            assertNull(smart.read())
            assertNull(chat.read())
            assertTrue(calls.isEmpty())
            click(R.id.typingHybrid)
            assertFalse(SmartRequests.hybridSelected(app))
            assertTrue(SmartRequests.localSelected(app))
        } finally {
            ui {
                SmartRequests.selectHybrid(app, hybrid)
                SmartRequests.selectLocal(app, local)
            }
        }
    }

    @Test fun guideShowsTheDestinationAndClearsUnsubmittedKeysOnProviderChange() = setupFlow {
        ui {
            check(view(R.id.simpleToggle).isSelected && !view(R.id.pairingTools).isShown)
            check(!view(R.id.serviceFields).isShown && !view(R.id.credentialEndpoint).isShown)
            check(!view(R.id.advancedPanel).isShown && !view(R.id.credentialToken).isShown)
            check(ByokTemplate.entries.none { view(it.button).isSelected })
        }
        readable(R.id.simpleToggle, R.id.advancedToggle, R.id.providerDeepSeek)
        click(R.id.providerCustom)
        ui {
            check(view(R.id.providerCustom).isSelected && view(R.id.credentialEndpoint).isShown)
            check(field(R.id.credentialEndpoint).text.isEmpty() && !view(R.id.openAIEndpoint).isShown)
            field(R.id.credentialToken).setText("fixture-only-placeholder")
        }
        click(R.id.providerOpenAI)
        ui {
            check(field(R.id.credentialToken).text.isEmpty())
            check(view(R.id.providerOpenAI).isSelected)
            check(text(R.id.openAIEndpoint) == ByokExamples.OPENAI)
            check(!view(R.id.modelForm).isShown && !view(R.id.grantCard).isShown)
            check(form.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
            for (id in listOf(R.id.credentialEndpoint, R.id.credentialToken, R.id.assistantModel)) {
                check(!field(id).isSaveEnabled)
                check(field(id).imeOptions and EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING != 0)
            }
        }
        click(R.id.showKeyHelp)
        readable(R.id.providerOpenAI, R.id.providerCustom, R.id.showKeyHelp,
            R.id.providerHelp, R.id.openKeyPage, R.id.openModelsPage, R.id.credentialSave)
        ui {
            check(view(R.id.openKeyPage).isShown && view(R.id.openModelsPage).isShown)
            field(R.id.credentialToken).setText("fixture-only-placeholder")
        }
        click(R.id.providerDeepSeek)
        ui {
            check(field(R.id.credentialToken).text.isEmpty())
            check(text(R.id.openAIEndpoint) == ByokExamples.DEEPSEEK)
            check(text(R.id.providerHelp) == form.getString(R.string.byok_deepseek_help))
            field(R.id.credentialToken).setText("different-fixture")
        }
        click(R.id.providerCustom)
        ui {
            check(field(R.id.credentialToken).text.isEmpty())
            check(!view(R.id.openKeyPage).isShown && view(R.id.credentialEndpoint).isShown)
            field(R.id.credentialEndpoint).setText("https://example.invalid/v1")
            field(R.id.credentialToken).setText("fixture-only-placeholder")
            field(R.id.credentialEndpoint).setText("https://different.invalid/v1")
            check(field(R.id.credentialToken).text.isEmpty())
            field(R.id.credentialEndpoint).setText("http://wrong.invalid/v1")
        }
        click(R.id.credentialSave)
        ui { check(field(R.id.credentialEndpoint).error != null) }
        assertNull(store.entry())
        assertTrue(calls.isEmpty())
    }

    @Test fun sampleIsOneShotAndCompletingTheGuideStartsAnEmptyExercise() = setupFlow { home ->
        saveFixture()
        click(R.id.advancedToggle)
        readable(R.id.assistantProtocol)
        click(R.id.tabService)
        readable(R.id.credentialEdit, R.id.credentialDelete)
        click(R.id.tabChat)
        readable(R.id.assistantEnable)
        click(R.id.tabTyping)
        readable(R.id.modelTest, R.id.smartEnable)
        click(R.id.modelTest)
        confirm(false, SmartRequests.SAMPLE)
        assertTrue(calls.isEmpty())
        click(R.id.modelTest)
        confirm(true, SmartRequests.SAMPLE)
        until("completion preview") { text(R.id.modelResult).contains("the usual time.") }
        assertEquals(listOf("en/" + SmartRequests.SAMPLE), calls.toList())
        assertNull(smart.read())
        assertNull(chat.read())
        click(R.id.smartEnable)
        confirm(false, ImePreviewApplication.PREVIEW_ENDPOINT)
        assertNull(smart.read())
        click(R.id.smartEnable)
        confirm(true, "fixture-model")
        until("smart completion grant") { view(R.id.smartDisable).isShown }
        assertEquals("fixture-model", smart.read()?.model)
        assertNull(chat.read())
        click(R.id.tabModel)
        ui {
            field(R.id.assistantModel).setText("other-fixture")
            check(view(R.id.modelResult).visibility == View.GONE)
            form.findViewById<Spinner>(R.id.assistantProtocol).setSelection(ByokFormat.LOW.ordinal)
        }
        click(R.id.tabChat)
        click(R.id.assistantEnable)
        confirm(true, "other-fixture")
        until("independent assistant grant") { view(R.id.assistantDisable).isShown }
        assertEquals("other-fixture", chat.read()?.model)
        assertEquals("chat-completions-low", chat.read()?.protocol)
        assertEquals("fixture-model", smart.read()?.model)
        click(R.id.assistantDisable)
        until("assistant disabled") { !view(R.id.assistantDisable).isShown && view(R.id.assistantEnable).isEnabled }
        assertNull(chat.read())
        assertNotNull(smart.read())
        click(R.id.credentialDone)
        until("empty practice with the smart keyboard and no generation") {
            val editor = home.findViewById<EditText>(R.id.assistantPractice)
            home.hasWindowFocus() && editor.isShown && editor.isFocused && editor.text.isEmpty() &&
                WindowInspector.getGlobalWindowViews().any {
                    it.findViewById<View>(R.id.smartAction)?.isShown == true
                }
        }
        assertEquals(1, calls.size)
    }

    @Test fun voiceSetupIsExplicitEvenWithAnApprovedChatAndNeedsNoMicToTurnOff() = setupFlow { home ->
        saveFixture()
        click(R.id.tabChat)
        click(R.id.assistantEnable)
        confirm(true, "fixture-model")
        until("chat ready") { view(R.id.assistantDisable).isShown }
        val manual = checkNotNull(chat.read())
        check(!manual.directVoice)
        // Simulate returning to the launcher with an old opt-in after the
        // system permission is gone. This never grants or uses a microphone.
        chat.setDirectVoice(manual, true)
        val enabled = checkNotNull(chat.read())
        ui { form.finish() }
        until("voice launcher") { home.hasWindowFocus() }
        val toggle = home.findViewById<android.widget.CompoundButton>(R.id.directVoice)
        val button = home.findViewById<Button>(R.id.voiceSetup)
        ui {
            check(home.findViewById<Button>(R.id.panelTabTyping).performClick())
            check(button.isShown)
            check(!toggle.isShown)
            check(button.performClick())
        }
        until("old opt-in can always be revoked") { toggle.isShown && toggle.isEnabled && toggle.isChecked }
        ui { check(toggle.performClick()) }
        until("review first") { !toggle.isChecked && chat.read()?.directVoice == false }
        check(enabled.epoch != chat.read()?.epoch)
        ui {
            if (!home.canUseMicrophone() || !SuzakuVoiceRecognizer.available(home)) check(!toggle.isEnabled)
            check(button.performClick() && !toggle.isShown)
        }
        check(calls.isEmpty() && smart.read() == null)
    }

    @Test fun customServiceKeepsItsWireAndGrantsWhenEditingAdvancedOptions() = setupFlow {
        saveFixture()
        click(R.id.goToTyping)
        readable(R.id.levelQuick, R.id.levelBalanced, R.id.levelDeep, R.id.tuneSummary, R.id.advancedToggle)
        ui {
            check(view(R.id.levelBalanced).isSelected && !view(R.id.advancedPanel).isShown)
        }
        click(R.id.levelDeep)
        click(R.id.advancedToggle)
        click(R.id.tabModel)
        readable(R.id.assistantProtocol)
        click(R.id.tabTyping)
        readable(R.id.waitShort, R.id.waitNormal, R.id.waitLong,
            R.id.limitOne, R.id.limitTwo, R.id.limitThree, R.id.triggerAuto, R.id.triggerTap)
        ui {
            check(view(R.id.waitLong).isSelected && view(R.id.limitThree).isSelected)
            check(form.findViewById<Spinner>(R.id.assistantProtocol).selectedItemPosition == ByokFormat.COMPATIBLE.ordinal)
            check(field(R.id.assistantModel).text.toString() == "fixture-model")
        }
        click(R.id.triggerTap)
        click(R.id.limitOne)
        click(R.id.simpleToggle)
        readable(R.id.tuneSummary)
        ui {
            val summary = text(R.id.tuneSummary)
            when (form.resources.configuration.locales[0].language) {
                "en" -> check("1 suggestion max" in summary)
                "zh" -> check("最多 1 条" in summary)
            }
            check(form.getString(R.string.tune_tap) in summary)
        }
        click(R.id.advancedToggle)
        ui { check(view(R.id.limitOne).isSelected && view(R.id.triggerTap).isSelected) }
        click(R.id.smartEnable)
        confirm(true, form.getString(R.string.tune_tap))
        until("manual grant") { view(R.id.smartDisable).isShown && !view(R.id.smartEnable).isShown }
        val manual = checkNotNull(AssistantAccess.smart(app).read())
        assertEquals("openai-compatible", manual.protocol)
        assertEquals(TypingOptions(12_000, 1, false), manual.typing)
        click(R.id.tabModel)
        ui { form.findViewById<Spinner>(R.id.assistantProtocol).setSelection(ByokFormat.MEDIUM.ordinal) }
        click(R.id.tabTyping)
        click(R.id.levelQuick)
        ui {
            check(view(R.id.triggerTap).isSelected && view(R.id.waitShort).isSelected && view(R.id.limitTwo).isSelected)
            check(form.findViewById<Spinner>(R.id.assistantProtocol).selectedItemPosition == ByokFormat.LOW.ordinal)
        }
        click(R.id.levelDeep)
        click(R.id.tabChat)
        click(R.id.assistantEnable)
        confirm(true, form.getString(R.string.byok_high))
        until("separate chat effort") { view(R.id.assistantDisable).isShown && !view(R.id.assistantEnable).isShown }
        assertEquals(ByokFormat.HIGH.id, chat.read()?.protocol)
        assertEquals(TypingOptions(), chat.read()?.typing)
        assertEquals(manual, smart.read())
        click(R.id.tabTyping)
        click(R.id.triggerAuto)
        click(R.id.waitNormal)
        click(R.id.tabChat)
        ui { check(!view(R.id.assistantEnable).isShown) }
        click(R.id.tabTyping)
        click(R.id.smartEnable)
        confirm(false, form.getString(R.string.tune_auto))
        assertEquals(manual, smart.read())
        assertTrue(calls.isEmpty())
    }

    @Test fun revokedSmartAccessDoesNotLeaveAStaleSetupPreviewOrEnableChat() = setupFlow {
        saveFixture()
        click(R.id.tabTyping)
        click(R.id.smartEnable)
        confirm(true, "fixture-model")
        until("completion enabled") { view(R.id.smartDisable).isShown }
        click(R.id.smartDisable)
        until("completion disabled") { !view(R.id.smartDisable).isShown && view(R.id.smartEnable).isEnabled }
        assertNull(smart.read())
        click(R.id.advancedToggle)
        click(R.id.tabService)
        click(R.id.credentialDelete)
        confirm(true, form.getString(R.string.credential_delete_warning))
        until("empty setup") { view(R.id.credentialForm).isShown && !view(R.id.grantCard).isShown }
        assertNull(store.entry())
        assertNull(smart.read())
        assertNull(chat.read())
        assertTrue(calls.isEmpty())
    }

    @Test fun generalAndAdvancedPreserveTheDraftAndNeverSilentlyMoveATask() = setupFlow {
        val second = ModelCredentialStore(app, 1)
        check(second.entry() == null)
        try {
            saveFixture()
            ui {
                check(!view(R.id.credentialDelete).isShown && !view(R.id.assistantProtocol).isShown)
                check(!view(R.id.pairingTools).isShown && !view(R.id.serviceAdd).isShown)
            }
            click(R.id.advancedToggle)
            click(R.id.tabTyping)
            click(R.id.triggerTap)
            click(R.id.levelQuick)
            click(R.id.simpleToggle)
            ui {
                check(!view(R.id.triggerTap).isShown && !view(R.id.advancedPanel).isShown)
                check(view(R.id.levelQuick).isSelected && text(R.id.tuneSummary).contains(form.getString(R.string.tune_tap)))
            }
            click(R.id.smartEnable)
            confirm(true, "fixture-model")
            until("typing on the first service") { view(R.id.smartDisable).isShown }
            val first = checkNotNull(smart.read())
            check(first.slot == 0 && first.typing == TypingOptions(3_000, 2, false))
            click(R.id.advancedToggle)
            click(R.id.tabService)
            click(R.id.serviceAdd)
            until("new service") { view(R.id.providerCustom).isShown && view(R.id.providerCustom).isEnabled }
            click(R.id.providerCustom)
            ui {
                check(field(R.id.credentialToken).text.isEmpty() && field(R.id.credentialEndpoint).text.isEmpty())
                field(R.id.credentialEndpoint).setText(ImePreviewApplication.CHAT_ENDPOINT)
                field(R.id.credentialToken).setText("fixture-chat-only")
            }
            click(R.id.credentialSave)
            until("independent model") { view(R.id.modelForm).isShown && view(R.id.assistantModel).isEnabled }
            ui {
                check(text(R.id.savedEndpoint) == ImePreviewApplication.CHAT_ENDPOINT)
                check(field(R.id.assistantModel).text.isEmpty() && view(R.id.triggerTap).isSelected)
                check(view(R.id.smartDisable).visibility == View.GONE)
                field(R.id.assistantModel).setText("second-model")
            }
            click(R.id.tabChat)
            click(R.id.assistantEnable)
            confirm(true, ImePreviewApplication.CHAT_ENDPOINT)
            until("chat on the second service") { view(R.id.assistantDisable).isShown }
            val assigned = checkNotNull(chat.read())
            check(assigned.slot == 1 && assigned.model == "second-model")
            click(R.id.tabTyping)
            click(R.id.smartEnable)
            confirm(false, form.getString(R.string.service_confirm_move, form.getString(R.string.service_typing), 1, 2))
            assertEquals(first, smart.read())
            click(R.id.tabService)
            click(R.id.servicePicker)
            until("stored services") {
                val window = WindowInspector.getGlobalWindowViews().singleOrNull {
                    it.findViewById<android.widget.ListView>(R.id.serviceChoices) != null
                } ?: return@until false
                check((window.layoutParams as WindowManager.LayoutParams).flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
                val services = window.findViewById<android.widget.ListView>(R.id.serviceChoices)
                if (services.childCount == 0) return@until false
                check(services.count == 2 && services.getItemAtPosition(0).toString().contains(ImePreviewApplication.PREVIEW_ENDPOINT))
                services.performItemClick(services.getChildAt(0), 0, services.getItemIdAtPosition(0))
            }
            click(R.id.tabTyping)
            until("first service restored") { view(R.id.smartDisable).isShown && view(R.id.triggerTap).isSelected }
            ui {
                check(text(R.id.assistantModel) == first.model && view(R.id.levelQuick).isSelected)
                check(view(R.id.assistantDisable).visibility == View.GONE)
            }
            assertEquals(assigned, chat.read())
            assertEquals(first, smart.read())
            click(R.id.tabService)
            click(R.id.credentialDelete)
            confirm(true, form.getString(R.string.credential_delete_warning))
            click(R.id.tabChat)
            until("remaining service") { view(R.id.assistantDisable).isShown && text(R.id.assistantModel) == "second-model" }
            assertNull(smart.read())
            assertEquals(assigned, chat.read())
            check(calls.isEmpty())
        } finally {
            second.entry()?.takeIf { it.endpoint == ImePreviewApplication.CHAT_ENDPOINT }?.let { second.clear(it) }
        }
    }
}
