package dev.suzaku.android.ime

import android.app.AlertDialog
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.TextView
import java.util.concurrent.Executor

/** A local navigator. Neither a tab change nor selecting a stored service
 * changes which credential is used by the keyboard. */
internal class ByokServicePanel(
    private val screen: ModelCredentialActivity,
    private val worker: Executor,
    advancedInitially: Boolean,
    private val changeMode: (Boolean) -> Unit,
    private val select: (Int) -> Unit,
) {
    private fun <T : View> view(id: Int): T = screen.findViewById(id)
    private val basic = view<Button>(R.id.simpleToggle)
    private val details = view<Button>(R.id.advancedToggle)
    private val add = view<Button>(R.id.serviceAdd)
    private val choose = view<Button>(R.id.servicePicker)
    private var directory = ByokServices(emptyList(), null, null)
    private var selected = 0
    private var dialog: AlertDialog? = null
    private var revision = 0L
    var advanced = advancedInitially
        private set

    init {
        basic.visible(true)
        details.visible(true)
        basic.setOnClickListener { mode(false) }
        details.setOnClickListener { mode(true) }
        choose.setOnClickListener { picker() }
        add.setOnClickListener { directory.free?.let(select) }
        mode(advanced)
    }

    fun lock(busy: Boolean) {
        listOf(basic, details, add, choose).forEach { it.isEnabled = !busy }
    }

    fun display(slot: Int, services: ByokServices) {
        selected = slot
        directory = services
        showServices()
    }

    private fun mode(more: Boolean) {
        advanced = more
        basic.isSelected = !more
        details.isSelected = more
        view<TextView>(R.id.credentialIntro).setText(if (more) R.string.byok_advanced_help else R.string.byok_subtitle)
        view<View>(R.id.pairingTools).visible(more)
        showServices()
        changeMode(more)
    }

    private fun name(slot: Int) =
        screen.getString(R.string.byok_service, slot + 1, screen.getString(directory.role(slot)))

    private fun showServices() {
        val hasSaved = directory.slots.isNotEmpty()
        val adding = selected !in directory.slots
        view<View>(R.id.serviceManager).visible(hasSaved && (advanced || directory.slots.size > 1 || adding))
        val full = advanced && directory.free == null
        view<TextView>(R.id.serviceSummary).text = if (adding) screen.getString(R.string.byok_fresh) else {
            name(selected) + if (full) "\n" + screen.getString(R.string.byok_full, directory.slots.size) else ""
        }
        add.visible(advanced && !adding && !full)
        choose.visible(directory.slots.size > 1 || adding)
    }

    fun stop() {
        revision++
        dialog?.dismiss()
        dialog = null
    }

    fun chooseForTyping() = picker(acceptCurrent = true)

    private fun picker(acceptCurrent: Boolean = false) {
        val ticket = ++revision
        val app = screen.applicationContext
        val slots = directory.slots
        choose.isEnabled = false
        worker.execute {
            // Only open the other sealed records if the user requests the
            // picker. No secrets or addresses go into an Intent or preference.
            val urls = slots.map { runCatching { ModelCredentialStore(app, it).entry()?.endpoint }.getOrNull() }
            screen.runOnUiThread {
                if (revision != ticket || screen.isFinishing || screen.isDestroyed) return@runOnUiThread
                choose.isEnabled = true
                val items = slots.mapIndexed { i, n ->
                    name(n) + "\n" + (urls[i] ?: screen.getString(R.string.credential_unavailable))
                }.toTypedArray()
                val builder = AlertDialog.Builder(screen)
                val adapter = android.widget.ArrayAdapter(builder.context, R.layout.byok_service_item, items)
                dialog = builder
                    .setTitle(R.string.byok_picker)
                    .setAdapter(adapter) { _, i ->
                        if (ticket == revision && (acceptCurrent || slots[i] != selected)) select(slots[i])
                    }
                    .setNegativeButton(android.R.string.cancel, null)
                    .create().apply {
                        window?.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
                        show()
                        listView.id = R.id.serviceChoices
                        listView.filterTouchesWhenObscured = true
                    }
            }
        }
    }
}
