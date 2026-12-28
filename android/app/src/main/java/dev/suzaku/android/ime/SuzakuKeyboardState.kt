package dev.suzaku.android.ime

internal enum class SuzakuKeyboardLayout {
    LETTERS,
    NUMBERS,
    SYMBOLS,
}

internal enum class SuzakuKeyboardProfile {
    TEXT,
    EMAIL,
    URI,
    NUMBER,
    PHONE,
    DATETIME;

    val usesDedicatedNumberPad: Boolean
        get() = this == NUMBER || this == PHONE || this == DATETIME
}

internal enum class SuzakuEnterKey(
    val label: String,
    val accessibilityLabel: String,
) {
    ENTER("↵", "Enter"),
    GO("Go", "Go"),
    SEARCH("Search", "Search"),
    SEND("Send", "Send"),
    NEXT("Next", "Next"),
    DONE("Done", "Done"),
    PREVIOUS("Prev", "Previous"),
}

internal enum class SuzakuShiftState {
    OFF,
    ONCE,
    LOCKED,
}

internal enum class SuzakuSoftKeyAction {
    INSERT,
    COMMIT_LITERAL,
    SHIFT,
    BACKSPACE,
    ENTER,
    SPACE,
    SWITCH_INPUT_METHOD,
    SHOW_LETTERS,
    SHOW_NUMBERS,
    SHOW_SYMBOLS,
}

internal data class SuzakuSoftKey(
    val label: String,
    val action: SuzakuSoftKeyAction,
    val value: String = "",
    val weight: Float = 1f,
    val active: Boolean = false,
    val accessibilityLabel: String = label,
    val editorAction: SuzakuEnterKey? = null,
)

internal sealed class SuzakuKeyboardEffect {
    data class Insert(val text: String, val keysChanged: Boolean) : SuzakuKeyboardEffect()
    data class CommitLiteral(val text: String) : SuzakuKeyboardEffect()
    object Backspace : SuzakuKeyboardEffect()
    object Enter : SuzakuKeyboardEffect()
    object Space : SuzakuKeyboardEffect()
    object SwitchInputMethod : SuzakuKeyboardEffect()
    object KeysChanged : SuzakuKeyboardEffect()
}

internal class SuzakuKeyboardState {
    var layout: SuzakuKeyboardLayout = SuzakuKeyboardLayout.LETTERS
        private set
    var shift: SuzakuShiftState = SuzakuShiftState.OFF
        private set
    // An editor-supplied capital is not the first half of a double tap.
    // Unlocking also overrides the editor for one key, without arming Caps.
    private enum class ShiftTap { NONE, TOGGLED, UNLOCKED }
    private var shiftTap = ShiftTap.NONE
    val acceptsAutomaticShift get() = layout == SuzakuKeyboardLayout.LETTERS &&
        shift != SuzakuShiftState.LOCKED && shiftTap == ShiftTap.NONE
    var numberRowEnabled: Boolean = false
        private set
    var profile: SuzakuKeyboardProfile = SuzakuKeyboardProfile.TEXT
        private set
    var enterKey: SuzakuEnterKey = SuzakuEnterKey.ENTER
        private set
    private var signedNumbers: Boolean = false
    private var decimalNumbers: Boolean = false

    fun reset(
        profile: SuzakuKeyboardProfile = SuzakuKeyboardProfile.TEXT,
        capitalize: Boolean = false,
        signedNumbers: Boolean = false,
        decimalNumbers: Boolean = false,
        enterKey: SuzakuEnterKey = SuzakuEnterKey.ENTER,
    ) {
        this.profile = profile
        this.signedNumbers = signedNumbers
        this.decimalNumbers = decimalNumbers
        this.enterKey = enterKey
        clearShiftTap()
        layout = if (profile.usesDedicatedNumberPad) {
            SuzakuKeyboardLayout.NUMBERS
        } else {
            SuzakuKeyboardLayout.LETTERS
        }
        shift = if (layout == SuzakuKeyboardLayout.LETTERS && capitalize) {
            SuzakuShiftState.ONCE
        } else {
            SuzakuShiftState.OFF
        }
    }

    fun setNumberRowEnabled(enabled: Boolean): Boolean {
        if (numberRowEnabled == enabled) {
            return false
        }
        numberRowEnabled = enabled
        return true
    }

    fun clearShiftTap() {
        shiftTap = ShiftTap.NONE
    }

    fun applyAutomaticShift(enabled: Boolean): Boolean {
        if (!acceptsAutomaticShift) return false
        val next = if (enabled) SuzakuShiftState.ONCE else SuzakuShiftState.OFF
        if (shift == next) {
            return false
        }
        shift = next
        return true
    }

    fun rows(): List<List<SuzakuSoftKey>> = when (layout) {
        SuzakuKeyboardLayout.LETTERS -> letterRows()
        SuzakuKeyboardLayout.NUMBERS -> if (profile.usesDedicatedNumberPad) {
            dedicatedNumberRows()
        } else {
            numberRows()
        }
        SuzakuKeyboardLayout.SYMBOLS -> symbolRows()
    }

    fun press(key: SuzakuSoftKey): SuzakuKeyboardEffect {
        if (key.action != SuzakuSoftKeyAction.SHIFT) clearShiftTap()
        return effect(key)
    }

    private fun effect(key: SuzakuSoftKey): SuzakuKeyboardEffect = when (key.action) {
        SuzakuSoftKeyAction.INSERT -> {
            val consumedOneShotShift = layout == SuzakuKeyboardLayout.LETTERS &&
                shift == SuzakuShiftState.ONCE
            if (consumedOneShotShift) {
                shift = SuzakuShiftState.OFF
            }
            SuzakuKeyboardEffect.Insert(key.value, consumedOneShotShift)
        }
        SuzakuSoftKeyAction.COMMIT_LITERAL -> SuzakuKeyboardEffect.CommitLiteral(key.value)
        SuzakuSoftKeyAction.SHIFT -> {
            val unlock = shift == SuzakuShiftState.LOCKED
            shift = when {
                unlock -> SuzakuShiftState.OFF
                shiftTap == ShiftTap.TOGGLED -> SuzakuShiftState.LOCKED
                shift == SuzakuShiftState.ONCE -> SuzakuShiftState.OFF
                else -> SuzakuShiftState.ONCE
            }
            shiftTap = if (unlock) ShiftTap.UNLOCKED else ShiftTap.TOGGLED
            SuzakuKeyboardEffect.KeysChanged
        }
        SuzakuSoftKeyAction.BACKSPACE -> SuzakuKeyboardEffect.Backspace
        SuzakuSoftKeyAction.ENTER -> SuzakuKeyboardEffect.Enter
        SuzakuSoftKeyAction.SPACE -> SuzakuKeyboardEffect.Space
        SuzakuSoftKeyAction.SWITCH_INPUT_METHOD -> SuzakuKeyboardEffect.SwitchInputMethod
        SuzakuSoftKeyAction.SHOW_LETTERS -> {
            layout = SuzakuKeyboardLayout.LETTERS
            shift = SuzakuShiftState.OFF
            SuzakuKeyboardEffect.KeysChanged
        }
        SuzakuSoftKeyAction.SHOW_NUMBERS -> {
            layout = SuzakuKeyboardLayout.NUMBERS
            shift = SuzakuShiftState.OFF
            SuzakuKeyboardEffect.KeysChanged
        }
        SuzakuSoftKeyAction.SHOW_SYMBOLS -> {
            layout = SuzakuKeyboardLayout.SYMBOLS
            shift = SuzakuShiftState.OFF
            SuzakuKeyboardEffect.KeysChanged
        }
    }

    private fun letterRows(): List<List<SuzakuSoftKey>> = buildList {
        if (numberRowEnabled) {
            add(characterKeys(listOf("1", "2", "3", "4", "5", "6", "7", "8", "9", "0")))
        }
        add(characterRow("qwertyuiop"))
        add(characterRow("asdfghjkl", staggered = true))
        add(listOf(shiftKey()) + characterRow("zxcvbnm") + backspaceKey())
        add(
            when (profile) {
                SuzakuKeyboardProfile.EMAIL -> listOf(
                    numbersKey(),
                    switchInputMethodKey(),
                    literalKey("@"),
                    literalKey(".com", weight = 2.8f),
                    literalKey("."),
                    enterKey(),
                )
                SuzakuKeyboardProfile.URI -> listOf(
                    numbersKey(),
                    switchInputMethodKey(),
                    literalKey("/"),
                    literalKey(".com", weight = 2.8f),
                    literalKey("."),
                    enterKey(),
                )
                else -> listOf(
                    numbersKey(),
                    switchInputMethodKey(),
                    literalKey(","),
                    spaceKey(),
                    literalKey("."),
                    enterKey(),
                )
            }
        )
    }

    private fun dedicatedNumberRows(): List<List<SuzakuSoftKey>> {
        val digitRows = listOf(
            literalKeys(listOf("1", "2", "3")),
            literalKeys(listOf("4", "5", "6")),
            literalKeys(listOf("7", "8", "9")),
        )
        return when (profile) {
            SuzakuKeyboardProfile.NUMBER -> digitRows + listOf(
                buildList {
                    add(switchInputMethodKey())
                    if (signedNumbers) add(literalKey("-"))
                    add(literalKey("0"))
                    if (decimalNumbers) add(literalKey("."))
                    add(backspaceKey())
                    add(enterKey())
                }
            )
            SuzakuKeyboardProfile.PHONE -> digitRows + listOf(
                literalKeys(listOf("*", "0", "#")),
                listOf(switchInputMethodKey(), literalKey("+"), backspaceKey(), enterKey()),
            )
            SuzakuKeyboardProfile.DATETIME -> digitRows + listOf(
                literalKeys(listOf("/", "0", ":")),
                listOf(switchInputMethodKey(), literalKey("-"), backspaceKey(), enterKey()),
            )
            else -> digitRows
        }
    }

    private fun numberRows(): List<List<SuzakuSoftKey>> = listOf(
        literalKeys(listOf("1", "2", "3", "4", "5", "6", "7", "8", "9", "0")),
        literalKeys(listOf("@", "#", "\$", "%", "&", "-", "+", "(", ")", "/")),
        listOf(controlKey("#+=", SuzakuSoftKeyAction.SHOW_SYMBOLS, 1.5f, "Show symbols")) +
            literalKeys(listOf("*", "\"", "'", ":", ";", "!", "?")) + backspaceKey(),
        navigationRow(),
    )

    private fun symbolRows(): List<List<SuzakuSoftKey>> = listOf(
        literalKeys(listOf("[", "]", "{", "}", "#", "%", "^", "*", "+", "=")),
        literalKeys(listOf("_", "\\", "|", "~", "<", ">", "€", "£", "¥", "•")),
        listOf(controlKey("123", SuzakuSoftKeyAction.SHOW_NUMBERS, 1.5f, "Show numbers")) +
            literalKeys(listOf("@", "&", "-", "+", "(", ")", "/")) + backspaceKey(),
        navigationRow(),
    )

    private fun numbersKey() = controlKey("?123", SuzakuSoftKeyAction.SHOW_NUMBERS, 1.55f, "Show numbers")

    private fun navigationRow(): List<SuzakuSoftKey> = listOf(
        controlKey("ABC", SuzakuSoftKeyAction.SHOW_LETTERS, 1.55f, "Show letters"),
        switchInputMethodKey(),
        literalKey(","),
        spaceKey(),
        literalKey("."),
        enterKey(),
    )

    private fun characterRow(characters: String, staggered: Boolean = false): List<SuzakuSoftKey> =
        characters.mapIndexed { index, character ->
            // A and L own the outer half-key as well as their painted cap.
            val outer = staggered && (index == 0 || index == characters.lastIndex)
            characterKey(character.toString(), if (outer) 1.5f else 1f, shiftable = true)
        }

    private fun characterKeys(values: List<String>): List<SuzakuSoftKey> = values.map(::characterKey)

    private fun literalKeys(values: List<String>): List<SuzakuSoftKey> = values.map(::literalKey)

    private fun literalKey(value: String, weight: Float = 1f): SuzakuSoftKey = SuzakuSoftKey(
        label = value,
        action = SuzakuSoftKeyAction.COMMIT_LITERAL,
        value = value,
        weight = weight,
        accessibilityLabel = value,
    )

    private fun characterKey(
        value: String,
        weight: Float = 1f,
        shiftable: Boolean = false,
    ): SuzakuSoftKey {
        val displayed = if (
            shiftable &&
            layout == SuzakuKeyboardLayout.LETTERS &&
            shift != SuzakuShiftState.OFF
        ) {
            value.uppercase()
        } else {
            value
        }
        return SuzakuSoftKey(
            label = displayed,
            action = SuzakuSoftKeyAction.INSERT,
            value = displayed,
            weight = weight,
            accessibilityLabel = displayed,
        )
    }

    private fun shiftKey(): SuzakuSoftKey = SuzakuSoftKey(
        label = if (shift == SuzakuShiftState.LOCKED) "⇪" else "⇧",
        action = SuzakuSoftKeyAction.SHIFT,
        weight = 1.5f,
        active = shift != SuzakuShiftState.OFF,
        accessibilityLabel = when (shift) {
            SuzakuShiftState.OFF -> "Shift"
            SuzakuShiftState.ONCE -> "Shift once"
            SuzakuShiftState.LOCKED -> "Caps lock"
        },
    )

    private fun backspaceKey(): SuzakuSoftKey = controlKey(
        label = "⌫",
        action = SuzakuSoftKeyAction.BACKSPACE,
        weight = 1.5f,
        accessibilityLabel = "Backspace",
    )

    private fun enterKey(): SuzakuSoftKey = SuzakuSoftKey(
        label = enterKey.label,
        action = SuzakuSoftKeyAction.ENTER,
        editorAction = enterKey,
        // Space and period must stay put when Done changes to Send or Go.
        weight = 1.65f,
        accessibilityLabel = enterKey.accessibilityLabel,
    )

    private fun spaceKey(): SuzakuSoftKey = controlKey(
        label = "space",
        action = SuzakuSoftKeyAction.SPACE,
        weight = 4.2f,
        accessibilityLabel = "Space",
    )

    private fun switchInputMethodKey(): SuzakuSoftKey = controlKey(
        label = "🌐",
        action = SuzakuSoftKeyAction.SWITCH_INPUT_METHOD,
        weight = 1.15f,
        accessibilityLabel = "Switch keyboard",
    )

    private fun controlKey(
        label: String,
        action: SuzakuSoftKeyAction,
        weight: Float,
        accessibilityLabel: String,
    ): SuzakuSoftKey = SuzakuSoftKey(
        label = label,
        action = action,
        weight = weight,
        accessibilityLabel = accessibilityLabel,
    )
}

internal fun dropLastTextElement(text: String): String {
    if (text.length < 2) return ""
    // The common two-ASCII tail has a guaranteed boundary before the last
    // printable character. A preceding non-ASCII prepend mark needs Unicode.
    if (text.last() in ' '..'~' && text[text.length - 2].code < 128) return text.dropLast(1)
    return text.substring(0, SuzakuTextElements(text).lastStart())
}
