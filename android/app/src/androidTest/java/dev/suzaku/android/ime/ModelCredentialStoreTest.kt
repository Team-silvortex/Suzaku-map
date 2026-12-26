package dev.suzaku.android.ime

import android.content.Intent
import android.view.WindowManager
import android.widget.EditText
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.security.KeyStore
import org.junit.Assert.*
import org.junit.Test

/** Use only an empty, disposable instrumentation app. Never replace a real credential. */
class ModelCredentialStoreTest {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val context = instrumentation.targetContext
    private val url = "https://example.invalid/v1/chat/completions"
    private val slot = File(context.noBackupFilesDir, "model-credential.v1")

    @Test fun keystorePersistsAndDamagedRecordsAreNeverReplacedSilently() {
        val store = ModelCredentialStore(context)
        check(!slot.exists() && store.entry() == null)
        val fake = "synthetic-phone-test-only"
        val initial = fake.toByteArray()
        try {
            store.save(url, initial, null)
            assertTrue(initial.all { it == 0.toByte() })
            val reopened = ModelCredentialStore(context)
            val original = checkNotNull(reopened.entry())
            assertEquals(url, original.endpoint)
            val copy = reopened.copyForRequest(original)
            assertArrayEquals(fake.toByteArray(), copy)
            copy.fill(0)
            val access = AssistantAccess(context)
            val smart = AssistantAccess.smart(context)
            assertNull(smart.read())
            if (!BuildConfig.ASSISTANT_ONLINE) {
                assertTrue(runCatching { access.enable(original, "fixture", "chat-completions", null) }.isFailure)
                assertTrue(runCatching { smart.enable(original, "fixture", "chat-completions", null) }.isFailure)
                assertNull(access.read())
            } else {
                access.enable(original, "conversation", "openai-compatible", null)
                assertNull(smart.read())
                smart.enable(original, "completion", "chat-completions", null)
                assertEquals("conversation", access.read()?.model)
                assertEquals("completion", smart.read()?.model)
                assertTrue(runCatching { smart.enable(original, "conflict", "chat-completions", null) }.isFailure)
                access.disable()
                assertNotNull(smart.read())
                access.enable(original, "conversation", "openai-compatible", null)
            }
            val record = slot.readBytes()
            assertFalse(String(record).contains(fake))
            assertFalse(String(record).contains(url))
            assertFalse(File(context.createDeviceProtectedStorageContext().noBackupFilesDir, slot.name).exists())
            var used = 0
            reopened.withTokenFor(url) { assertArrayEquals(fake.toByteArray(), it); used++ }
            assertEquals(1, used)
            assertTrue(runCatching { reopened.withTokenFor("$url/elsewhere") { used++ } }.isFailure)
            assertEquals(1, used)
            assertTrue(runCatching { reopened.save(url, fake.toByteArray(), null) }.isFailure)
            reopened.save(url, "fixture-replacement".toByteArray(), original)
            assertNull(smart.read())
            assertNull(access.read())
            assertTrue(runCatching { store.save(url, fake.toByteArray(), original) }.isFailure)
            assertTrue(runCatching { store.clear(original) }.isFailure)
            assertTrue(runCatching { store.copyForRequest(original) }.isFailure)
            var invoked = false
            assertTrue(runCatching { store.withCurrent(original) { invoked = true } }.isFailure)
            assertFalse(invoked)
            assertNotEquals(original.binding(), checkNotNull(store.entry()).binding())
            assertFalse(record.contentEquals(slot.readBytes()))
            store.withTokenFor(url) { assertArrayEquals("fixture-replacement".toByteArray(), it) }
            val invalid = slot.readBytes()
            invalid[invalid.lastIndex] = (invalid.last().toInt() xor 1).toByte()
            slot.writeBytes(invalid)
            assertTrue(runCatching { store.entry() }.isFailure)
            assertTrue(runCatching { store.save(url, fake.toByteArray(), original) }.isFailure)
            assertArrayEquals(invalid, slot.readBytes())
        } finally {
            store.clear(runCatching { store.entry() }.getOrNull())
        }
        assertFalse(slot.exists())
        assertNull(store.entry())
        assertFalse(KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
            .containsAlias("suzaku.model.credential.v1"))
    }

    @Test fun passwordEditorDoesNotSaveOrExposeText() {
        val view = instrumentation.startActivitySync(
            Intent(context, ModelCredentialActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        ) as ModelCredentialActivity
        try {
            val field = view.findViewById<EditText>(R.id.credentialToken)
            assertFalse(field.isSaveEnabled)
            assertTrue(view.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
            assertTrue(SuzakuEditorPolicy.from(field.inputType).secureInput)
        } finally {
            instrumentation.runOnMainSync { view.finish() }
        }
    }
}
