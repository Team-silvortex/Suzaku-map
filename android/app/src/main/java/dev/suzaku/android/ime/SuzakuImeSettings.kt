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
    var language: SuzakuInputLanguage
        get() = SuzakuInputLanguage.fromCode(preferences.getString(KEY_LANGUAGE, null))
        set(value) = preferences.edit().putString(KEY_LANGUAGE, value.code).apply()

    var hand: SuzakuHand
        get() = SuzakuHand.fromCode(preferences.getString(KEY_HAND, null))
        set(value) = preferences.edit().putString(KEY_HAND, value.code).apply()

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
        const val KEY_HAND = "keyboard_hand"
        const val KEY_LANGUAGE = "input_language"
        const val KEY_AUTO_CAPITALIZATION = "auto_capitalization"
        const val KEY_NUMBER_ROW = "number_row"
        const val KEY_HAPTIC_FEEDBACK = "haptic_feedback"
    }
}

internal enum class SuzakuInputLanguage(val code: String, val label: String) {
    ENGLISH("en", "EN"),
    CHINESE("zh", "中"),
    JAPANESE("ja", "日");

    fun next(): SuzakuInputLanguage = entries[(ordinal + 1) % entries.size]

    companion object {
        fun fromCode(code: String?) = entries.firstOrNull { it.code == code } ?: ENGLISH
    }
}
