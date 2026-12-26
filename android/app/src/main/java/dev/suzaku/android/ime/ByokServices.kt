package dev.suzaku.android.ime

import android.content.Context
import android.content.SharedPreferences
import java.util.concurrent.Executors

// Settings and approved keyboard changes survive view recreation in order.
internal val byokWorker = Executors.newSingleThreadExecutor { Thread(it, "SuzakuCredentials") }

/** Only a local form suggestion. This file holds no address, credential or
 * consent. Neither request worker ever consults it. The slot and sealed record
 * must still match before it can prefill a newly opened form. */
internal class ByokDefaults(private val app: Context, private val slot: Int) {
    private val prefs get() = app.getSharedPreferences("byok-defaults-v1-$slot", Context.MODE_PRIVATE)

    fun read(entry: ModelCredentialStore.Entry): ByokProfile? {
        val saved = prefs.all
        if (entry.slot != slot || saved["binding"] != entry.binding()) return null
        return ByokProfile(
            saved["model"] as? String ?: return null,
            saved["protocol"] as? String ?: return null,
            TypingOptions.from(saved) ?: return null,
        ).takeIf { it.valid }
    }

    fun remember(entry: ModelCredentialStore.Entry, profile: ByokProfile, task: AssistantAccess.Task) {
        require(entry.slot == slot && profile.valid)
        // Prefer the typing configuration on the general page when both
        // tasks share one service. Chat has no typing or trigger settings.
        if (task == AssistantAccess.Task.CHAT && prefs.all["typing"] == true) return
        prefs.edit().clear().putString("binding", entry.binding()).putString("model", profile.model)
            .putString("protocol", profile.protocol).putBoolean("typing", task == AssistantAccess.Task.SMART)
            .putTypingOptions(profile.typing).apply()
    }

    fun clear() {
        if (prefs.all.isNotEmpty()) check(prefs.edit().clear().commit())
    }
}

internal fun SharedPreferences.Editor.putTypingOptions(options: TypingOptions): SharedPreferences.Editor =
    putInt("typing_version", 1).putLong("wait_ms", options.waitMs)
        .putInt("choices", options.choices).putBoolean("automatic", options.automatic)

/** Read on the serial settings worker. A service can be stored without
 * either permission. Selecting it never writes the active task mappings. */
internal data class ByokServices(
    val slots: List<Int>,
    val smart: AssistantAccess.Grant?,
    val chat: AssistantAccess.Grant?,
) {
    val preferred get() = smart?.slot?.takeIf { it in slots } ?: chat?.slot?.takeIf { it in slots }
        ?: slots.firstOrNull() ?: 0
    val free get() = ModelCredentialStore.slots.firstOrNull { it !in slots }

    // The app and the keyboard must show the same proposal. Reading a
    // remembered profile (including a tap-only trigger) never grants access.
    fun typingProposal(entry: ModelCredentialStore.Entry, remembered: ByokProfile?): ByokProfile {
        val profile = smart?.takeIf { it.matches(entry) }?.let(ByokProfile::from)
            ?: remembered ?: chat?.takeIf { it.matches(entry) }?.let(ByokProfile::from)
            ?: ByokTemplate.forEndpoint(entry.endpoint).initial
        return if (smart?.typing?.automatic == false) profile.copy(typing = profile.typing.copy(automatic = false))
        else profile
    }

    fun role(slot: Int) = when {
        smart?.slot == slot && chat?.slot == slot -> R.string.service_both
        smart?.slot == slot -> R.string.service_typing
        chat?.slot == slot -> R.string.service_chat
        else -> R.string.service_unused
    }

    companion object {
        fun read(app: Context): ByokServices {
            val occupied = ModelCredentialStore.slots.filter {
                runCatching { ModelCredentialStore(app, it).occupied() }.getOrDefault(true)
            }
            return ByokServices(
                occupied,
                runCatching { AssistantAccess.smart(app).read() }.getOrNull(),
                runCatching { AssistantAccess(app).read() }.getOrNull(),
            )
        }
    }
}
