package dev.suzaku.android.ime

import android.app.Activity
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.inputmethodservice.InputMethodService
import android.os.Bundle
import android.provider.Settings
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import java.lang.ref.WeakReference

/** A quick switch can leave Android's previous IME pointing to us. Never
 * substitute another keyboard if the one we came from has been disabled. */
internal class QuickReturn(private val origin: String?) {
    fun target(self: String, enabled: Collection<String>): String? =
        origin?.takeIf { it != self && it in enabled }
}

/** The launcher and the IME share the main thread, never an editor.
 * Only a successful one-tap activation gets a memory-only return address. */
internal object SuzakuImeHandoff {
    private var active: WeakReference<InputMethodService>? = null
    private var quickReturn: QuickReturn? = null

    fun attach(service: InputMethodService) {
        active = WeakReference(service)
    }

    fun detach(service: InputMethodService) {
        if (active?.get() !== service) return
        active = null
        quickReturn = null
    }

    private fun activate(context: Context): Boolean {
        val origin = context.selectedKeyboard()
        if (origin == ComponentName(context, SuzakuInputMethodService::class.java)) return true
        quickReturn = null
        if (!SuzakuShortcutService.activateOwnKeyboard()) return false
        quickReturn = QuickReturn(origin?.flattenToString())
        return true
    }

    private fun InputMethodService.returnFromQuickSwitch(trip: QuickReturn): Boolean {
        val self = ComponentName(this, SuzakuInputMethodService::class.java)
        val enabled = getSystemService(InputMethodManager::class.java)
            ?.enabledInputMethodList.orEmpty().associateBy { it.component.flattenToString() }
        val target = trip.target(self.flattenToString(), enabled.keys) ?: return false
        switchInputMethod(enabled.getValue(target).id)
        return true
    }

    fun previous(context: Context, showPicker: () -> Unit = { picker(context) }) {
        val service = active?.get()
        if (context is InputMethodService && context !== service) return
        val trip = quickReturn
        quickReturn = null
        if (context.selectedKeyboard() != ComponentName(context, SuzakuInputMethodService::class.java)) return
        val switched = try {
            when {
                service == null -> false
                trip == null -> service.switchToPreviousInputMethod()
                else -> service.returnFromQuickSwitch(trip)
            }
        } catch (_: IllegalArgumentException) {
            // The target disappeared or Android filtered it during the switch.
            false
        } catch (_: SecurityException) {
            false
        } catch (_: IllegalStateException) {
            false
        }
        if (!switched) showPicker()
    }

    fun picker(context: Context) {
        if (context !is InputMethodService && context !is Activity) {
            // A non-focusable overlay cannot act as a foreground IME client.
            context.startActivity(Intent(context, KeyboardPickerActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            return
        }
        context.getSystemService(InputMethodManager::class.java)?.showInputMethodPicker()
    }

    fun perform(context: Context, requested: KeyboardAction) {
        // Never turn a delayed Activate click into a Return click or vice versa.
        val status = context.imeSetupStatus()
        when (requested) {
            KeyboardAction.SETUP -> if (!status.enabled && !status.selected) {
                context.startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            }
            KeyboardAction.PREVIOUS -> if (status.selected) previous(context)
            KeyboardAction.ACTIVATE -> if (!status.selected && !activate(context)) {
                picker(context)
            }
            KeyboardAction.PICK -> picker(context)
        }
    }
}

/** Focus exists only to show Android's own chooser, never an editor. */
class KeyboardPickerActivity : Activity() {
    private var opened = false
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(Button(this).apply {
            setText(R.string.setup_choose_keyboard)
            setOnClickListener { SuzakuImeHandoff.picker(this@KeyboardPickerActivity) }
        })
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (!hasFocus || isFinishing) return
        if (opened) return finish()
        opened = true
        SuzakuImeHandoff.picker(this)
    }
}
