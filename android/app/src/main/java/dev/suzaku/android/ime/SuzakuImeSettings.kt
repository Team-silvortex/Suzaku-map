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

    // The launcher, IME and command reviews share a single main-thread
    // settings owner. Include the revision in the same edit as its values
    // so changing a preference back or resetting also retires a review.
    // Typing in another language and moving the bubble are independent.
    private val revision get() = preferences.getLong(KEY_REVISION, 0L)
    private fun editKeyboard() = preferences.edit().putLong(KEY_REVISION, revision + 1)
    fun snapshot() = KeyboardPreferences(load(), hand, appearance, revision)

    fun applyReviewed(original: KeyboardPreferences, change: KeyboardChange): Boolean {
        if (snapshot() != original) return false
        val next = change.preview(original)
        if (next == original) return false
        // One review, one edit and one revision. The IME must never see the
        // number row change before the other steps on the same card.
        val edit = editKeyboard()
        if (next.hand != original.hand) edit.putString(KEY_HAND, next.hand.code)
        if (next.settings != original.settings) edit.putTyping(next.settings)
        if (next.appearance != original.appearance) edit.putAppearance(next.appearance)
        edit.apply()
        return snapshot() == next.copy(revision = original.revision + 1)
    }

    var hand: SuzakuHand
        get() = SuzakuHand.fromCode(preferences.getString(KEY_HAND, null))
        set(value) = editKeyboard().putString(KEY_HAND, value.code).apply()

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
        set(value) = editKeyboard().putAppearance(value).apply()

    private fun SharedPreferences.Editor.putAppearance(value: SuzakuAppearance) =
        putBoolean(KEY_FOLLOW_SYSTEM, value.followSystem)
            .putString(KEY_MANUAL, value.manual.code)
            .putString(KEY_LIGHT, value.light.code)
            .putString(KEY_DARK, value.dark.code)

    fun load(): SuzakuImeSettings = SuzakuImeSettings(
        autoCapitalization = preferences.getBoolean(KEY_AUTO_CAPITALIZATION, true),
        numberRow = preferences.getBoolean(KEY_NUMBER_ROW, false),
        hapticFeedback = preferences.getBoolean(KEY_HAPTIC_FEEDBACK, true),
    )

    private fun SharedPreferences.Editor.putTyping(settings: SuzakuImeSettings) =
        putBoolean(KEY_AUTO_CAPITALIZATION, settings.autoCapitalization)
            .putBoolean(KEY_NUMBER_ROW, settings.numberRow)
            .putBoolean(KEY_HAPTIC_FEEDBACK, settings.hapticFeedback)

    fun save(settings: SuzakuImeSettings) = editKeyboard().putTyping(settings).apply()

    fun resetTyping(): SuzakuImeSettings {
        // This page owns the hand and the three switches. Theme, language
        // pair and bubble location share the file but have their own owners.
        editKeyboard()
            .remove(KEY_HAND)
            .remove(KEY_NUMBER_ROW)
            .remove(KEY_HAPTIC_FEEDBACK)
            .remove(KEY_AUTO_CAPITALIZATION)
            .apply()
        return load()
    }

    private companion object {
        const val PREFERENCES_NAME = "suzaku_ime_settings"
        const val KEY_REVISION = "keyboard_revision"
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
