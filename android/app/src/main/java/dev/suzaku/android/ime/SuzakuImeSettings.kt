package dev.suzaku.android.ime

import android.content.Context
import android.content.SharedPreferences

internal data class SuzakuImeSettings(
    val autoCapitalization: Boolean = true,
    val numberRow: Boolean = false,
    val hapticFeedback: Boolean = true,
)

internal class SuzakuImeSettingsStore(context: Context) {
    private val preferences: SharedPreferences = context
        .createDeviceProtectedStorageContext()
        .getSharedPreferences(PREFERENCES_NAME, Context.MODE_PRIVATE)

    // The launcher can save switches independently of the keyboard language.
    var languages: SuzakuLanguagePair
        get() = SuzakuLanguagePair.restore(
            preferences.getString(KEY_LANGUAGE, null),
            preferences.getString(KEY_PREVIOUS_LANGUAGE, null),
        )
        set(value) = preferences.edit()
            .putString(KEY_LANGUAGE, value.current.code)
            .putString(KEY_PREVIOUS_LANGUAGE, value.previous.code)
            .apply()

    var bubblePosition: BubblePosition?
        get() = BubblePosition.restore(
            preferences.getFloat(KEY_BUBBLE_X, -1f), preferences.getFloat(KEY_BUBBLE_Y, -1f),
        )
        set(value) {
            preferences.edit()
                .putFloat(KEY_BUBBLE_X, value?.x ?: -1f)
                .putFloat(KEY_BUBBLE_Y, value?.y ?: -1f)
                .apply()
        }

    fun watch(listener: SharedPreferences.OnSharedPreferenceChangeListener) =
        preferences.registerOnSharedPreferenceChangeListener(listener)

    fun unwatch(listener: SharedPreferences.OnSharedPreferenceChangeListener) =
        preferences.unregisterOnSharedPreferenceChangeListener(listener)

    fun affectsBubble(key: String?) = when (key) {
        null, KEY_FOLLOW_SYSTEM, KEY_MANUAL, KEY_LIGHT, KEY_DARK, KEY_BUBBLE_X, KEY_BUBBLE_Y -> true
        else -> false
    }

    var hand: SuzakuHand
        get() = SuzakuHand.fromCode(preferences.getString(KEY_HAND, null))
        set(value) = preferences.edit().putString(KEY_HAND, value.code).apply()

    var appearance: SuzakuAppearance
        get() {
            val defaults = SuzakuAppearance()
            fun skin(key: String, fallback: SuzakuSkin) =
                SuzakuSkin.fromCode(preferences.getString(key, null), fallback)
            return SuzakuAppearance(
                followSystem = preferences.getBoolean(KEY_FOLLOW_SYSTEM, defaults.followSystem),
                manual = skin(KEY_MANUAL, defaults.manual),
                light = skin(KEY_LIGHT, defaults.light),
                dark = skin(KEY_DARK, defaults.dark),
            )
        }
        set(value) {
            preferences.edit()
                .putBoolean(KEY_FOLLOW_SYSTEM, value.followSystem)
                .putString(KEY_MANUAL, value.manual.code)
                .putString(KEY_LIGHT, value.light.code)
                .putString(KEY_DARK, value.dark.code)
                .apply()
        }

    fun load(): SuzakuImeSettings = SuzakuImeSettings(
        autoCapitalization = preferences.getBoolean(KEY_AUTO_CAPITALIZATION, true),
        numberRow = preferences.getBoolean(KEY_NUMBER_ROW, false),
        hapticFeedback = preferences.getBoolean(KEY_HAPTIC_FEEDBACK, true),
    )

    fun save(settings: SuzakuImeSettings) {
        preferences.edit()
            .putBoolean(KEY_AUTO_CAPITALIZATION, settings.autoCapitalization)
            .putBoolean(KEY_NUMBER_ROW, settings.numberRow)
            .putBoolean(KEY_HAPTIC_FEEDBACK, settings.hapticFeedback)
            .apply()
    }

    fun reset(): SuzakuImeSettings {
        preferences.edit().clear().apply()
        return SuzakuImeSettings()
    }

    private companion object {
        const val PREFERENCES_NAME = "suzaku_ime_settings"
        const val KEY_FOLLOW_SYSTEM = "skin_follow_system"
        const val KEY_MANUAL = "skin_manual"
        const val KEY_LIGHT = "skin_light"
        const val KEY_DARK = "skin_dark"
        const val KEY_HAND = "keyboard_hand"
        const val KEY_BUBBLE_X = "bubble_x"
        const val KEY_BUBBLE_Y = "bubble_y"
        const val KEY_LANGUAGE = "input_language"
        const val KEY_PREVIOUS_LANGUAGE = "previous_input_language"
        const val KEY_AUTO_CAPITALIZATION = "auto_capitalization"
        const val KEY_NUMBER_ROW = "number_row"
        const val KEY_HAPTIC_FEEDBACK = "haptic_feedback"
    }
}

internal enum class SuzakuInputLanguage(val code: String, val label: String) {
    ENGLISH("en", "EN"),
    CHINESE("zh", "中"),
    JAPANESE("ja", "日");

    companion object {
        fun fromCode(code: String?) = entries.firstOrNull { it.code == code } ?: ENGLISH
    }
}

/** Immutable so a new assistant can borrow the pair without owning the user's preferences. */
internal data class SuzakuLanguagePair(
    val current: SuzakuInputLanguage = SuzakuInputLanguage.ENGLISH,
    val previous: SuzakuInputLanguage = if (current == SuzakuInputLanguage.ENGLISH)
        SuzakuInputLanguage.CHINESE else SuzakuInputLanguage.ENGLISH,
) {
    init {
        require(current != previous)
    }

    fun select(next: SuzakuInputLanguage) =
        if (next == current) this else SuzakuLanguagePair(next, current)

    companion object {
        // Older installs only recorded input_language. Keep that choice on upgrade.
        fun restore(currentCode: String?, previousCode: String?): SuzakuLanguagePair {
            val current = SuzakuInputLanguage.fromCode(currentCode)
            val previous = SuzakuInputLanguage.entries.firstOrNull { it.code == previousCode && it != current }
            return if (previous != null) SuzakuLanguagePair(current, previous) else SuzakuLanguagePair(current)
        }
    }
}
