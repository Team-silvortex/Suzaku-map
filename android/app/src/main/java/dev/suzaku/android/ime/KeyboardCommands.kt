package dev.suzaku.android.ime

import android.content.Context

/** A touch shortcut and a typed command take the same local Rust/JNI path. */
internal fun KeyboardChange.command(): String = when (this) {
    is KeyboardChange.Batch -> steps.joinToString("\n") { it.command() }
    is KeyboardChange.Hand -> "/hand " + value.code
    is KeyboardChange.Switch -> "/" + option.command + if (enabled) " on" else " off"
    is KeyboardChange.Theme -> "/theme " + (fixed?.code ?: "system")
    is KeyboardChange.DayNight -> "/themes " + light.code + " " + dark.code
}

private val SuzakuHand.caption get() = when (this) {
    SuzakuHand.FULL -> R.string.keyboard_hand_full
    SuzakuHand.LEFT -> R.string.keyboard_hand_left
    SuzakuHand.RIGHT -> R.string.keyboard_hand_right
}

private fun Context.onOff(on: Boolean) =
    getString(if (on) R.string.keyboard_value_on else R.string.keyboard_value_off)

private fun Context.describe(style: SuzakuAppearance) = if (style.followSystem) {
    getString(R.string.keyboard_theme_preview, getString(style.light.label), getString(style.dark.label))
} else getString(style.manual.label)

/** The text of a proposed preference change comes from the owner. A reply
 * claiming success cannot replace the review or its actual before/after. */
internal fun Context.keyboardReview(before: KeyboardPreferences, change: KeyboardChange): String {
    val after = change.preview(before)
    val (title, from, to) = when (change) {
        is KeyboardChange.Batch -> return change.steps.joinToString("\n") {
            keyboardReview(before, it).replace('\n', ' ')
        }
        is KeyboardChange.Hand -> Triple(R.string.keyboard_change_hand,
            getString(before.hand.caption), getString(after.hand.caption))
        is KeyboardChange.Switch -> Triple(change.option.label,
            onOff(change.option.read(before.settings)), onOff(change.enabled))
        is KeyboardChange.Theme, is KeyboardChange.DayNight -> Triple(R.string.panel_tab_theme,
            describe(before.appearance), describe(after.appearance))
    }
    return when {
        before == after -> getString(R.string.keyboard_change_current, getString(title), to)
        title == R.string.panel_tab_theme -> getString(R.string.keyboard_theme_review, from, to)
        else -> getString(R.string.keyboard_change_review, getString(title), from, to)
    }
}
