package dev.suzaku.android.ime

import android.text.InputType
import android.view.inputmethod.EditorInfo
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuEditorPolicyTest {
    @Test
    fun recognizesAllTextPasswordVariations() {
        listOf(
            InputType.TYPE_TEXT_VARIATION_PASSWORD,
            InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
            InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD,
        ).forEach { variation ->
            val policy = SuzakuEditorPolicy.from(InputType.TYPE_CLASS_TEXT or variation)
            assertTrue(policy.secureInput)
            assertEquals(SuzakuKeyboardProfile.TEXT, policy.keyboardProfile)
            assertFalse(policy.suggestionsEnabled)
            assertFalse(policy.editorCompletionsEnabled)
        }
    }

    @Test
    fun recognizesNumericPasswordsAndKeepsNumericLayout() {
        val policy = SuzakuEditorPolicy.from(
            InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_VARIATION_PASSWORD
        )

        assertTrue(policy.secureInput)
        assertEquals(SuzakuKeyboardProfile.NUMBER, policy.keyboardProfile)
        assertEquals(InputType.TYPE_CLASS_NUMBER, policy.inputClass)
        assertFalse(policy.suggestionsEnabled)
    }

    @Test
    fun mapsOrdinaryTextPhoneAndDatetimeEditorsToProfiles() {
        val text = SuzakuEditorPolicy.from(InputType.TYPE_CLASS_TEXT)
        val phone = SuzakuEditorPolicy.from(InputType.TYPE_CLASS_PHONE)
        val datetime = SuzakuEditorPolicy.from(InputType.TYPE_CLASS_DATETIME)

        assertFalse(text.secureInput)
        assertEquals(SuzakuKeyboardProfile.TEXT, text.keyboardProfile)
        assertTrue(text.suggestionsEnabled)
        assertFalse(phone.secureInput)
        assertEquals(SuzakuKeyboardProfile.PHONE, phone.keyboardProfile)
        assertFalse(phone.suggestionsEnabled)
        assertEquals(SuzakuKeyboardProfile.DATETIME, datetime.keyboardProfile)
    }

    @Test
    fun preservesCapitalizationFlagsSeparatelyFromVariation() {
        val inputType = InputType.TYPE_CLASS_TEXT or
            InputType.TYPE_TEXT_VARIATION_LONG_MESSAGE or
            InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        val policy = SuzakuEditorPolicy.from(inputType)

        assertFalse(policy.secureInput)
        assertEquals(InputType.TYPE_TEXT_FLAG_CAP_SENTENCES, policy.capitalizationFlags)
    }

    @Test
    fun recognizesEmailAndUriTextVariations() {
        listOf(
            InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
            InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
        ).forEach { variation ->
            val policy = SuzakuEditorPolicy.from(InputType.TYPE_CLASS_TEXT or variation)
            assertEquals(SuzakuKeyboardProfile.EMAIL, policy.keyboardProfile)
            assertFalse(policy.suggestionsEnabled)
        }

        val uri = SuzakuEditorPolicy.from(
            InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
        )
        assertEquals(SuzakuKeyboardProfile.URI, uri.keyboardProfile)
        assertFalse(uri.suggestionsEnabled)
    }

    @Test
    fun carriesSignedAndDecimalNumberFlagsIntoPolicy() {
        val policy = SuzakuEditorPolicy.from(
            InputType.TYPE_CLASS_NUMBER or
                InputType.TYPE_NUMBER_FLAG_SIGNED or
                InputType.TYPE_NUMBER_FLAG_DECIMAL
        )

        assertEquals(SuzakuKeyboardProfile.NUMBER, policy.keyboardProfile)
        assertTrue(policy.signedNumbers)
        assertTrue(policy.decimalNumbers)
        assertEquals(0, policy.capitalizationFlags)
    }

    @Test
    fun onlyTextEditorsCanRequestCapitalization() {
        val flags = InputType.TYPE_TEXT_FLAG_CAP_WORDS or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        val text = InputType.TYPE_CLASS_TEXT or flags
        assertEquals(flags, SuzakuEditorPolicy.from(text).capitalizationFlags)
        assertEquals(0, SuzakuEditorPolicy.from(text or InputType.TYPE_TEXT_VARIATION_PASSWORD).capitalizationFlags)
        assertEquals(0, SuzakuEditorPolicy.from(InputType.TYPE_CLASS_PHONE or flags).capitalizationFlags)
    }

    @Test
    fun honorsNoSuggestionsAndAutoCompleteFlags() {
        val noSuggestions = SuzakuEditorPolicy.from(
            InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        )
        assertEquals(SuzakuKeyboardProfile.TEXT, noSuggestions.keyboardProfile)
        assertFalse(noSuggestions.suggestionsEnabled)
        assertFalse(noSuggestions.editorCompletionsEnabled)

        val autoComplete = SuzakuEditorPolicy.from(
            InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_AUTO_COMPLETE
        )
        assertEquals(SuzakuKeyboardProfile.TEXT, autoComplete.keyboardProfile)
        assertFalse(autoComplete.suggestionsEnabled)
        assertTrue(autoComplete.editorCompletionsEnabled)

        val secureAutoComplete = SuzakuEditorPolicy.from(
            InputType.TYPE_CLASS_TEXT or
                InputType.TYPE_TEXT_VARIATION_PASSWORD or
                InputType.TYPE_TEXT_FLAG_AUTO_COMPLETE
        )
        assertTrue(secureAutoComplete.secureInput)
        assertFalse(secureAutoComplete.editorCompletionsEnabled)
    }

    @Test
    fun ordinaryNoSuggestionsAllowsConversionWithoutPredictions() {
        // A multiline editor may supply AUTO_CORRECT and NO_SUGGESTIONS together.
        val type = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE or
            InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or InputType.TYPE_TEXT_FLAG_AUTO_CORRECT or
            InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        val options = EditorInfo.IME_ACTION_DONE or EditorInfo.IME_FLAG_NO_ENTER_ACTION
        assertEquals(0xac001, type)
        assertEquals(0x40000006, options)
        val limited = SuzakuEditorPolicy.from(type, options)
        assertTrue(limited.compositionEnabled)
        assertTrue(limited.conversionOnly)
        assertFalse(limited.suggestionsEnabled)
        assertFalse(limited.editorCompletionsEnabled)
        assertEquals(SuzakuEnterKey.ENTER, limited.enterKey)
        val normal = SuzakuEditorPolicy.from(type and InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS.inv(), options)
        assertTrue(normal.compositionEnabled)
        assertTrue(normal.suggestionsEnabled)
        assertFalse(normal.conversionOnly)
    }

    @Test
    fun conversionNeverTakesOverProtectedStructuredOrAppCompletedInput() {
        val text = InputType.TYPE_CLASS_TEXT
        listOf(
            InputType.TYPE_NULL, InputType.TYPE_CLASS_NUMBER, InputType.TYPE_CLASS_PHONE,
            InputType.TYPE_CLASS_DATETIME, text or InputType.TYPE_TEXT_VARIATION_URI,
            text or InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
            text or InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
            text or InputType.TYPE_TEXT_VARIATION_PASSWORD,
            text or InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD,
            text or InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
            text or InputType.TYPE_TEXT_FLAG_AUTO_COMPLETE,
            InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_VARIATION_PASSWORD,
        ).forEach { type ->
            val policy = SuzakuEditorPolicy.from(type or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS)
            assertFalse("type=$type", policy.compositionEnabled)
            assertFalse("type=$type", policy.conversionOnly)
        }
    }

    @Test
    fun mapsEditorActionsAndHonorsNoEnterActionFlag() {
        val actions = mapOf(
            EditorInfo.IME_ACTION_GO to SuzakuEnterKey.GO,
            EditorInfo.IME_ACTION_SEARCH to SuzakuEnterKey.SEARCH,
            EditorInfo.IME_ACTION_SEND to SuzakuEnterKey.SEND,
            EditorInfo.IME_ACTION_NEXT to SuzakuEnterKey.NEXT,
            EditorInfo.IME_ACTION_DONE to SuzakuEnterKey.DONE,
            EditorInfo.IME_ACTION_PREVIOUS to SuzakuEnterKey.PREVIOUS,
        )
        actions.forEach { (option, enterKey) ->
            val policy = SuzakuEditorPolicy.from(InputType.TYPE_CLASS_TEXT, option)
            assertEquals(option, policy.editorAction)
            assertEquals(enterKey, policy.enterKey)
        }

        val multiline = SuzakuEditorPolicy.from(
            InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE,
            EditorInfo.IME_ACTION_DONE or EditorInfo.IME_FLAG_NO_ENTER_ACTION,
        )
        assertEquals(EditorInfo.IME_ACTION_NONE, multiline.editorAction)
        assertEquals(SuzakuEnterKey.ENTER, multiline.enterKey)
    }
}
