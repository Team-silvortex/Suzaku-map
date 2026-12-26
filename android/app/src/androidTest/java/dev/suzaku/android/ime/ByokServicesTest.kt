package dev.suzaku.android.ime

import android.content.Context
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.*
import org.junit.Test

/** Synthetic entries in an empty, disposable test package only. */
class ByokServicesTest {
    private val app = InstrumentationRegistry.getInstrumentation().targetContext
    private val typing = AssistantAccess.smart(app)
    private val chat = AssistantAccess(app)
    private val a = ModelCredentialStore(app)
    private val b = ModelCredentialStore(app, 1)
    private val url = ImePreviewApplication.PREVIEW_ENDPOINT
    private val manual = TypingOptions(3_000, 1, false)

    private fun pair(block: (ModelCredentialStore.Entry, ModelCredentialStore.Entry) -> Unit) {
        check(BuildConfig.DEBUG && ByokServices.read(app).slots.isEmpty())
        check(typing.read() == null && chat.read() == null)
        try {
            a.save(url, "placeholder-alpha".toByteArray(), null)
            b.save(url, "placeholder-beta".toByteArray(), null, imported = true)
            val first = checkNotNull(a.entry())
            val second = checkNotNull(b.entry())
            typing.enable(first, "first", "chat-completions-medium", null, manual)
            chat.enable(second, "second", "compatible-high", null)
            block(first, second)
        } finally {
            a.entry()?.let { a.clear(it) }
            b.entry()?.let { b.clear(it) }
        }
        check(ByokServices.read(app).slots.isEmpty())
        assertNull(typing.read())
        assertNull(chat.read())
    }

    @Test fun sameHostServicesNeverReuseKeysGrantsOrImportRights() = pair { first, second ->
        val one = checkNotNull(typing.read())
        val two = checkNotNull(chat.read())
        assertEquals(listOf(0, 1), ByokServices.read(app).slots)
        assertEquals(0, ByokServices.read(app).preferred)
        assertTrue(one.matches(first) && two.matches(second))
        assertFalse(one.matches(second) || two.matches(first))
        assertFalse(one.copy(slot = 1).matches(first))
        assertTrue(runCatching { a.copyForRequest(second) }.isFailure)
        assertTrue(runCatching { b.copyForRequest(first) }.isFailure)
        assertTrue(runCatching { b.withOwnedTokenFor(second) {} }.isFailure)
        assertTrue(runCatching { ModelCredentialStore(app, -1) }.isFailure)
        assertTrue(runCatching { ModelCredentialStore(app, ModelCredentialStore.slots.last + 1) }.isFailure)
        a.save(url, "replacement-alpha".toByteArray(), first)
        assertNull(typing.read())
        assertEquals(two, chat.read())
        assertNull(ByokDefaults(app, 0).read(first))
        assertEquals(1, ByokServices.read(app).preferred)
        assertTrue(runCatching { typing.tune(one, SmartLevel.QUICK, two) }.isFailure)
        a.clear(a.entry())
        assertEquals(two, chat.read())
        val copy = ModelCredentialStore(app, 1).copyForRequest(second)
        try {
            assertArrayEquals("placeholder-beta".toByteArray(), copy)
        } finally {
            copy.fill(0)
        }
    }

    @Test fun tuningRejectsStaleThinkingAndNeverChangesTaskRouting() = pair { first, second ->
        val one = checkNotNull(typing.read())
        val two = checkNotNull(chat.read())
        assertTrue(runCatching { chat.tune(two, SmartLevel.QUICK, null) }.isFailure)
        typing.tune(one, SmartLevel.DEEP, two)
        val changed = checkNotNull(typing.read())
        assertNotEquals(one.epoch, changed.epoch)
        assertTrue(changed.matches(first))
        assertEquals(one.model, changed.model)
        assertEquals("chat-completions-high", changed.protocol)
        assertEquals(TypingOptions(12_000, 3, false), changed.typing)
        assertEquals(two, chat.read())
        assertTrue(runCatching { typing.disable(one) }.isFailure)
        assertTrue(runCatching { typing.tune(one, SmartLevel.QUICK, two) }.isFailure)
        assertTrue(runCatching { typing.tune(changed, SmartLevel.DEEP, two) }.isFailure)
        chat.disable(two)
        assertTrue(runCatching { typing.tune(changed, SmartLevel.QUICK, two) }.isFailure)
        assertEquals(changed, typing.read())
        typing.enable(second, "next", "compatible-none", changed, manual)
        assertTrue(runCatching { typing.tune(changed, SmartLevel.BALANCED, null) }.isFailure)
        assertEquals(ByokProfile.from(changed), ByokDefaults(app, 0).read(first))
        assertEquals(1, typing.read()?.slot)
        assertNull(chat.read())
    }

    @Test fun handsFreeConsentOnlyFollowsTheExactChatApproval() = pair { first, second ->
        val original = checkNotNull(chat.read())
        val otherTask = checkNotNull(typing.read())
        assertFalse(original.directVoice)
        assertTrue(runCatching { typing.setDirectVoice(otherTask, true) }.isFailure)
        chat.setDirectVoice(original, true)
        val enabled = checkNotNull(chat.read())
        assertTrue(enabled.directVoice && enabled.epoch != original.epoch)
        assertTrue(runCatching { chat.setDirectVoice(original, false) }.isFailure)
        chat.setDirectVoice(enabled, false)
        val disabled = checkNotNull(chat.read())
        assertFalse(disabled.directVoice)
        assertNotEquals(enabled.epoch, disabled.epoch)
        chat.setDirectVoice(disabled, true)
        val approved = checkNotNull(chat.read())
        chat.enable(second, approved.model, approved.protocol, approved)
        assertFalse(checkNotNull(chat.read()).directVoice)
        chat.setDirectVoice(checkNotNull(chat.read()), true)
        chat.enable(first, approved.model, approved.protocol, chat.read())
        assertFalse(checkNotNull(chat.read()).directVoice)
        assertTrue(runCatching { chat.setDirectVoice(approved, true) }.isFailure)
        assertEquals(otherTask, typing.read())
    }

    @Test fun preServiceGrantsUseTheOriginalSlotAndUnknownSlotsFailClosed() = pair { first, _ ->
        val old = checkNotNull(typing.read())
        val prefs = app.getSharedPreferences(AssistantAccess.Task.SMART.file, Context.MODE_PRIVATE)
        check(prefs.edit().remove("slot").commit())
        assertEquals(old, typing.read())
        assertTrue(old.matches(first))
        for (bad in listOf(-1, 8, Int.MAX_VALUE)) {
            check(prefs.edit().putInt("slot", bad).commit())
            assertNull(typing.read())
        }
        check(prefs.edit().putString("slot", "0").commit())
        assertNull(typing.read())
        assertNotNull(chat.read())
        typing.disable()
    }
}
