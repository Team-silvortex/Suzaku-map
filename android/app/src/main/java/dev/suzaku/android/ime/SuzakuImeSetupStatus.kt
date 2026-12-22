package dev.suzaku.android.ime

import android.content.ComponentName
import android.content.Context
import android.provider.Settings
import android.view.inputmethod.InputMethodManager

internal fun assistantBuildLabel() =
    if (BuildConfig.ASSISTANT_ONLINE) R.string.details_online else R.string.details_offline

internal fun Context.selectedKeyboard(): ComponentName? =
    Settings.Secure.getString(contentResolver, Settings.Secure.DEFAULT_INPUT_METHOD)
        ?.let(ComponentName::unflattenFromString)

internal fun Context.imeSetupStatus(): SuzakuImeSetupStatus {
    val target = ComponentName(this, SuzakuInputMethodService::class.java)
    val enabledIds = getSystemService(InputMethodManager::class.java)
        ?.enabledInputMethodList.orEmpty().map { it.component.flattenToString() }
    return SuzakuImeSetupStatus.resolve(target.flattenToString(), enabledIds, selectedKeyboard()?.flattenToString())
}

internal enum class SuzakuImeSetupState {
    DISABLED,
    ENABLED,
    ACTIVE,
}

internal enum class KeyboardAction(val label: Int) {
    SETUP(R.string.setup_open_system_settings),
    ACTIVATE(R.string.setup_activate),
    PREVIOUS(R.string.setup_restore_keyboard),
    PICK(R.string.setup_choose_keyboard),
}

internal data class SuzakuImeSetupStatus(
    val state: SuzakuImeSetupState,
    val enabled: Boolean,
    val selected: Boolean,
) {
    fun action(quickSwitch: Boolean) = when {
        selected -> KeyboardAction.PREVIOUS
        !enabled -> KeyboardAction.SETUP
        quickSwitch -> KeyboardAction.ACTIVATE
        else -> KeyboardAction.PICK
    }

    companion object {
        fun resolve(
            serviceId: String,
            enabledServiceIds: Collection<String>,
            selectedServiceId: String?,
        ): SuzakuImeSetupStatus {
            val enabled = serviceId in enabledServiceIds
            val selected = selectedServiceId == serviceId
            val state = when {
                selected -> SuzakuImeSetupState.ACTIVE
                enabled -> SuzakuImeSetupState.ENABLED
                else -> SuzakuImeSetupState.DISABLED
            }
            return SuzakuImeSetupStatus(
                state = state,
                enabled = enabled,
                selected = selected,
            )
        }
    }
}
