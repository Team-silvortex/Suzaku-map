package dev.suzaku.android.ime

import android.content.Context
import android.view.View
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.Spinner
import android.widget.TextView

internal fun Context.describeTyping(profile: ByokProfile, technical: Boolean = false): String {
    val options = profile.typing
    val format = if (technical) getString(checkNotNull(profile.format).label) else getString(profile.level?.label ?: R.string.tune_user)
    val trigger = getString(if (options.automatic) R.string.tune_auto else R.string.tune_tap)
    val seconds = options.waitMs / 1_000
    return if (technical) getString(R.string.tune_summary, format, seconds, options.choices, trigger)
        else resources.getQuantityString(R.plurals.tune_plain, options.choices, format, seconds, options.choices, trigger)
}

/** Only the proposal changes here. Saving, consent and dispatch are separate. */
internal class ByokTuning(
    private val screen: ModelCredentialActivity,
    private val changed: () -> Unit,
) {
    private fun <T : View> view(id: Int): T = screen.findViewById(id)
    private fun buttons(vararg ids: Int) = ids.map { view<Button>(it) }
    private val levels = buttons(R.id.levelQuick, R.id.levelBalanced, R.id.levelDeep)
    private val waits = buttons(R.id.waitShort, R.id.waitNormal, R.id.waitLong)
    private val counts = buttons(R.id.limitOne, R.id.limitTwo, R.id.limitThree)
    private val triggers = buttons(R.id.triggerAuto, R.id.triggerTap)
    private val panel = view<View>(R.id.advancedPanel)
    private val summary = view<TextView>(R.id.tuneSummary)
    private val protocol = view<Spinner>(R.id.assistantProtocol)
    private var options = TypingOptions()
    val controls = levels + waits + counts + triggers + protocol

    init {
        val formats = ByokFormat.entries.map { screen.getString(it.label) }
        // A single-line system spinner clips long names at larger font sizes.
        protocol.adapter = ArrayAdapter(screen, R.layout.byok_format, formats)
        protocol.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(parent: AdapterView<*>?, view: View?, position: Int, id: Long) = changed()
            override fun onNothingSelected(parent: AdapterView<*>?) = Unit
        }
        levels.forEachIndexed { i, button ->
            button.setOnClickListener {
                select(profile("").tune(SmartLevel.entries[i]))
            }
        }
        waits.forEachIndexed { i, button ->
            val time = TypingOptions.waits[i]
            button.text = screen.getString(R.string.tune_seconds, time / 1_000)
            button.setOnClickListener { update(options.copy(waitMs = time)) }
        }
        counts.forEachIndexed { i, button ->
            button.text = screen.getString(R.string.tune_count, i + 1)
            button.contentDescription = screen.getString(R.string.tune_max_count, i + 1)
            button.setOnClickListener { update(options.copy(choices = i + 1)) }
        }
        triggers.forEachIndexed { i, button ->
            button.setOnClickListener { update(options.copy(automatic = i == 0)) }
        }
    }

    private fun update(next: TypingOptions) {
        options = next
        changed()
    }

    fun select(profile: ByokProfile) {
        protocol.setSelection(checkNotNull(profile.format).ordinal)
        update(profile.typing)
    }

    fun profile(model: String) = ByokProfile(
        model, ByokFormat.entries.getOrNull(protocol.selectedItemPosition)?.id.orEmpty(), options,
    )

    fun render(profile: ByokProfile, advanced: Boolean) {
        panel.visible(advanced)
        val format = profile.format ?: return
        val active = profile.level?.ordinal ?: -1
        fun mark(buttons: List<Button>, selected: Int) {
            buttons.forEachIndexed { i, button -> button.markChoice(i == selected) }
        }
        mark(levels, active)
        mark(waits, TypingOptions.waits.indexOf(options.waitMs))
        mark(counts, options.choices - 1)
        mark(triggers, if (options.automatic) 0 else 1)
        val note = when {
            !advanced && !format.adjustable -> R.string.tune_no_effort
            !advanced -> R.string.tune_guidance
            !format.adjustable -> R.string.tune_fixed
            active < 0 -> R.string.tune_custom
            format.family == ByokFormat.Family.COMPAT -> R.string.tune_compat
            else -> R.string.tune_adjustable
        }
        val caption = screen.describeTyping(profile, advanced) + "\n" + screen.getString(note)
        if (summary.text != caption) summary.text = caption
    }
}
