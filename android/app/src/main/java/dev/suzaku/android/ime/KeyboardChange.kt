package dev.suzaku.android.ime

/** The IME owns this snapshot. None of its values go into the chat request. */
internal data class KeyboardPreferences(
    val settings: SuzakuImeSettings = SuzakuImeSettings(),
    val hand: SuzakuHand = SuzakuHand.FULL,
    val appearance: SuzakuAppearance = SuzakuAppearance(),
    val revision: Long = 0,
)

/** The JNI pair carries only closed enum values. Reject unknowns rather than
 * using the tolerant defaults intended for restoring older preferences. */
internal sealed class KeyboardChange : ChatPlan.Settings {
    class Hand(val value: SuzakuHand) : KeyboardChange()
    class Switch(val option: Option, val enabled: Boolean) : KeyboardChange()
    class Theme(val fixed: SuzakuSkin?) : KeyboardChange()
    class DayNight(val light: SuzakuSkin, val dark: SuzakuSkin) : KeyboardChange()
    class Batch private constructor(val steps: List<KeyboardChange>) : KeyboardChange() {
        companion object {
            // One setting per row. Treat the two ways to change the active
            // palette as one control. A malformed row rejects the entire card.
            fun parse(payload: Array<String>): Batch? {
                if (payload.size !in 5..11 || payload.size % 2 != 1 || payload[0] != "settings") return null
                val steps = (1 until payload.size step 2).map {
                    KeyboardChange.parse(payload[it], payload[it + 1]) ?: return null
                }
                val keys = steps.map {
                    when (it) {
                        is Hand -> "hand"
                        is Switch -> it.option.command
                        is Theme, is DayNight -> "theme"
                        is Batch -> return null
                    }
                }
                if (keys.toSet().size != steps.size) return null
                return Batch(steps)
            }
        }
    }

    enum class Option(val command: String, val label: Int) {
        NUMBERS("numbers", R.string.settings_number_short),
        HAPTICS("haptics", R.string.settings_haptic_short),
        AUTO_CAPS("autocap", R.string.keyboard_caps_short);

        fun read(source: SuzakuImeSettings) = when (this) {
            NUMBERS -> source.numberRow
            HAPTICS -> source.hapticFeedback
            AUTO_CAPS -> source.autoCapitalization
        }
    }

    fun preview(before: KeyboardPreferences): KeyboardPreferences {
        val style = before.appearance
        val settings = before.settings
        return when (this) {
            is Batch -> steps.fold(before) { state, change -> change.preview(state) }
            is Hand -> before.copy(hand = value)
            is Switch -> before.copy(settings = when (option) {
                Option.NUMBERS -> settings.copy(numberRow = enabled)
                Option.HAPTICS -> settings.copy(hapticFeedback = enabled)
                Option.AUTO_CAPS -> settings.copy(autoCapitalization = enabled)
            })
            is Theme -> before.copy(appearance = if (fixed == null) style.copy(followSystem = true)
                else style.copy(followSystem = false, manual = fixed))
            is DayNight -> before.copy(appearance = style.copy(followSystem = true, light = light, dark = dark))
        }
    }

    companion object {
        fun parse(action: String, value: String): KeyboardChange? {
            fun skin(code: String) = SuzakuSkin.entries.firstOrNull { it.code == code }
            return when (action) {
                "hand" -> SuzakuHand.entries.firstOrNull { it.code == value }?.let(::Hand)
                "theme" -> if (value == "system") Theme(null) else skin(value)?.let(::Theme)
                "themes" -> {
                    val parts = value.split(' ', limit = 3)
                    if (parts.size != 2) return null
                    DayNight(skin(parts[0]) ?: return null, skin(parts[1]) ?: return null)
                }
                else -> {
                    val option = Option.entries.firstOrNull { it.command == action } ?: return null
                    Switch(option, when (value) {
                        "on" -> true
                        "off" -> false
                        else -> return null
                    })
                }
            }
        }
    }
}
