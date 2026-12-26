package dev.suzaku.android.ime

import android.os.SystemClock
import android.text.Editable
import android.text.TextWatcher
import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.TextView

internal fun EditText.onInput(change: () -> Unit) = addTextChangedListener(object : TextWatcher {
    override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
    override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
    override fun afterTextChanged(s: Editable?) = change()
})

internal fun View.visible(show: Boolean) {
    visibility = if (show) View.VISIBLE else View.GONE
}

internal fun Button.markChoice(selected: Boolean) {
    isSelected = selected
    setBackgroundResource(if (selected) R.drawable.candidate_chip_primary else R.drawable.tool_button_bg)
}

/** No credential editor or bearer here. The configured model is only a
 * proposal until the user explicitly confirms one of the two tasks. */
internal class ByokTasks(private val screen: ModelCredentialActivity) {
    private fun <T : View> view(id: Int): T = screen.findViewById(id)
    private val model = view<EditText>(R.id.assistantModel)
    private val tuning = ByokTuning(screen, ::changed)
    private val tryButton = view<Button>(R.id.modelTest)
    private val result = view<TextView>(R.id.modelResult)
    private val smartStatus = view<TextView>(R.id.smartStatus)
    private val chatStatus = view<TextView>(R.id.assistantConfigStatus)
    private val enableSmart = view<Button>(R.id.smartEnable)
    private val disableSmart = view<Button>(R.id.smartDisable)
    private val enableChat = view<Button>(R.id.assistantEnable)
    private val disableChat = view<Button>(R.id.assistantDisable)
    private val examples = listOf(R.id.modelSol, R.id.modelAstra, R.id.modelTerra).map { view<Button>(it) }
    private val loadSmart = view<Button>(R.id.loadSmart)
    private val loadChat = view<Button>(R.id.loadChat)
    private val controls = listOf(model, enableSmart, disableSmart, enableChat, disableChat, loadSmart, loadChat) +
        examples + tuning.controls

    private var entry: ModelCredentialStore.Entry? = null
    private var smart: AssistantAccess.Grant? = null
    private var chat: AssistantAccess.Grant? = null
    private var calling = 0L
    private var sampleProfile: ByokProfile? = null
    private var busy = true
    private var advanced = false
    private var template = ByokTemplate.CUSTOM
    private val hereSmart get() = smart?.takeIf { it.matches(entry) }
    private val hereChat get() = chat?.takeIf { it.matches(entry) }
    val active get() = hereSmart != null

    init {
        examples.forEachIndexed { i, button ->
            button.setOnClickListener { template.models.getOrNull(i)?.let { model.setText(it) } }
        }
        loadSmart.setOnClickListener { hereSmart?.let { select(ByokProfile.from(it)) } }
        loadChat.setOnClickListener {
            hereChat?.let { select(ByokProfile.from(it).copy(typing = profile().typing)) }
        }
        model.onInput(::changed)
        tryButton.setOnClickListener { if (calling != 0L) stop() else test() }
        enableSmart.setOnClickListener { enable(AssistantAccess.Task.SMART) }
        enableChat.setOnClickListener { enable(AssistantAccess.Task.CHAT) }
        disableSmart.setOnClickListener { hereSmart?.let { screen.disable(AssistantAccess.Task.SMART, it) } }
        disableChat.setOnClickListener { hereChat?.let { screen.disable(AssistantAccess.Task.CHAT, it) } }
    }

    fun show(visible: Boolean) = view<View>(R.id.assistantConfig).visible(visible)

    fun mode(technical: Boolean) {
        advanced = technical
        changed()
    }

    fun display(saved: ModelCredentialStore.Entry?, services: ByokServices, remembered: ByokProfile?) {
        val newBinding = entry != saved
        entry = saved
        smart = services.smart
        chat = services.chat
        template = ByokTemplate.forEndpoint(saved?.endpoint)
        view<View>(R.id.modelForm).visible(saved != null)
        if (newBinding) {
            resetSample()
            val profile = hereSmart?.let(ByokProfile::from) ?: remembered
                ?: hereChat?.let(ByokProfile::from) ?: template.initial
            // Moving tasks should never upgrade a tap-only trigger by default.
            val manual = smart?.typing?.automatic == false
            select(if (manual) profile.copy(typing = profile.typing.copy(automatic = false)) else profile)
        }
        changed()
        lock(false)
    }

    private fun assignments(proposed: ByokProfile) {
        val localSmart = hereSmart
        val localChat = hereChat
        smartStatus.text = when (val grant = smart) {
            null -> screen.getString(R.string.byok_smart_off)
            localSmart -> screen.getString(R.string.byok_smart_on, grant.model) + "\n" +
                screen.describeTyping(ByokProfile.from(grant), advanced)
            else -> screen.getString(R.string.service_other_smart, grant.slot + 1, grant.model)
        }
        chatStatus.text = when (val grant = chat) {
            null -> screen.getString(R.string.assistant_inactive)
            localChat -> screen.getString(R.string.assistant_active, grant.model) +
                if (advanced) "\n" + screen.getString(checkNotNull(ByokFormat.find(grant.protocol)).label) else ""
            else -> screen.getString(R.string.service_other_chat, grant.slot + 1, grant.model)
        }
        enableSmart.setText(when {
            smart == null -> R.string.byok_smart_enable
            localSmart != null -> R.string.byok_smart_update
            else -> R.string.service_move_smart
        })
        enableChat.setText(when {
            chat == null -> R.string.assistant_enable
            localChat != null -> R.string.assistant_update
            else -> R.string.service_move_chat
        })
        disableSmart.visible(localSmart != null)
        disableChat.visible(localChat != null)
        enableSmart.visible(localSmart?.let(ByokProfile::from) != proposed)
        enableChat.visible((advanced || chat == null) &&
            localChat?.let(ByokProfile::from) != template.proposeChat(proposed, advanced))
        loadSmart.visible(localSmart != null)
        loadChat.visible(localChat != null)
        view<View>(R.id.loadTask).visible(advanced && (localChat != null || localSmart != null))
        view<View>(R.id.assignmentHelp).visible(advanced)
        view<View>(R.id.chatHelp).visible(advanced || chat == null)
    }

    fun lock(working: Boolean) {
        busy = working
        view<View>(R.id.goToTyping).isEnabled = !working && calling == 0L
        controls.forEach { it.isEnabled = !working && calling == 0L }
        tryButton.isEnabled = !working
        tryButton.setText(if (calling == 0L) R.string.byok_try else R.string.byok_try_stop)
    }

    private fun select(profile: ByokProfile) {
        model.setText(profile.model)
        tuning.select(profile)
    }

    private fun profile() = tuning.profile(model.text.toString().trim())

    private fun checked(): ByokProfile? {
        val proposal = profile()
        if (busy || entry == null || calling != 0L) return null
        if (!proposal.valid) {
            screen.editModel()
            model.error = screen.getString(R.string.assistant_model_invalid)
            model.requestFocus()
            return null
        }
        return proposal
    }

    private fun changed() {
        val proposed = profile()
        tuning.render(proposed, advanced)
        view<View>(R.id.protocolPanel).visible(advanced)
        view<TextView>(R.id.taskModel).text = if (proposed.valid)
            screen.getString(R.string.byok_simple_model, proposed.model)
        else screen.getString(R.string.byok_pick_model)
        val named = template.models.isNotEmpty()
        val form = advanced || !named || !AssistantAccess.validModel(proposed.model)
        view<TextView>(R.id.modelLabel).apply {
            setText(if (advanced) R.string.byok_model_label else R.string.byok_model_from_service)
            visible(form)
        }
        model.visible(form)
        view<TextView>(R.id.simpleModel).apply {
            visible(!form)
            text = screen.getString(R.string.byok_simple_model, proposed.model)
        }
        view<View>(R.id.openAIModels).visible(named && advanced)
        view<View>(R.id.modelExampleHelp).visible(named && advanced)
        for ((i, button) in examples.withIndex()) {
            val name = template.models.getOrNull(i)
            button.visible(name != null)
            if (name != null) {
                button.text = name.substringAfterLast('-').replaceFirstChar { it.uppercaseChar() }
                button.contentDescription = name
                button.markChoice(name == proposed.model)
            }
        }
        if (sampleProfile != proposed && sampleProfile != null) resetSample()
        assignments(proposed)
        view<TextView>(R.id.smartGrantIntro).setText(
            if (proposed.typing.automatic) R.string.byok_smart_intro else R.string.tune_tap_intro,
        )
    }

    private fun enable(task: AssistantAccess.Task) {
        val proposed = checked() ?: return
        val saved = entry ?: return
        val isSmart = task == AssistantAccess.Task.SMART
        val approved = if (isSmart) proposed else template.proposeChat(proposed, advanced)
        val previous = if (isSmart) smart else chat
        val message = when {
            !isSmart -> R.string.assistant_warning
            proposed.typing.automatic -> R.string.byok_smart_warning
            else -> R.string.tune_tap_warning
        }
        val label = if (isSmart) R.string.byok_smart_enable else R.string.assistant_enable
        val summary = if (isSmart) screen.describeTyping(proposed, advanced)
            else screen.getString(checkNotNull(approved.format).label)
        val move = if (previous != null && !previous.matches(saved)) {
            val role = screen.getString(if (isSmart) R.string.service_typing else R.string.service_chat)
            screen.getString(R.string.service_confirm_move, role, previous.slot + 1, saved.slot + 1) + "\n\n"
        } else ""
        screen.confirm(label, move + screen.getString(message, saved.endpoint, proposed.model, summary)) {
            if (saved == entry && proposed == checked()) {
                screen.authorize(task, saved, approved, previous)
            }
        }
    }

    private fun test() {
        val saved = entry ?: return
        val proposed = checked() ?: return
        val warning = screen.getString(R.string.byok_test_warning,
            SmartRequests.SAMPLE, saved.endpoint, proposed.model, screen.describeTyping(proposed, advanced))
        screen.confirm(R.string.byok_try, warning) {
            if (saved != entry || proposed != checked()) return@confirm
            sampleProfile = proposed
            val started = SystemClock.elapsedRealtime()
            calling = SmartRequests.sample(screen, saved, proposed) { id, response ->
                if (id != calling || saved != entry || screen.isFinishing || screen.isDestroyed) return@sample
                calling = 0L
                lock(false)
                val code = response.firstOrNull()
                val elapsed = SystemClock.elapsedRealtime() - started
                val preview = response.getOrNull(1)
                result.text = when {
                    code == "ok" && !preview.isNullOrBlank() ->
                        screen.getString(R.string.byok_test_ok, elapsed, preview)
                    code == "timeout" || code == "cancelled" -> stoppedMessage(code)
                    else -> screen.getString(smartError(code))
                }
                screen.reveal(result)
            }
            lock(false)
            result.visible(true)
            result.text = if (calling != 0L) screen.getString(R.string.byok_testing, SmartRequests.SAMPLE)
                else screen.getString(R.string.smart_busy)
            screen.reveal(result)
        }
    }

    private fun stoppedMessage(code: String): String {
        val help = if (code != "timeout") R.string.smart_cancelled
            else if (template == ByokTemplate.OPENAI && sampleProfile?.model == ByokExamples.models.first())
                R.string.byok_timeout_openai
            else R.string.byok_timeout
        return screen.getString(help) + "\n" + screen.getString(R.string.byok_test_timing)
    }

    fun stop() {
        if (calling == 0L) return
        SmartRequests.cancel(calling)
        calling = 0L
        lock(false)
        result.text = stoppedMessage("cancelled")
    }

    private fun resetSample() {
        stop()
        sampleProfile = null
        result.text = ""
        result.visible(false)
    }
}
