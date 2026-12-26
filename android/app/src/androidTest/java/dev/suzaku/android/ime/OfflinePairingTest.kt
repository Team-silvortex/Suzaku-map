package dev.suzaku.android.ime

import android.content.Intent
import android.view.WindowManager
import android.widget.Button
import android.widget.EditText
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import kotlin.math.sqrt
import org.junit.Assert.*
import org.junit.Test

/** Disposable test application only. Refuse to touch a pre-existing slot or history. */
class OfflinePairingTest {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val context = instrumentation.targetContext
    private val store = ModelCredentialStore(context)
    private val url = "https://device.example.invalid/v1/chat/completions"

    private fun ensureEmpty() {
        check(!File(context.noBackupFilesDir, "model-credential.v1").exists() && store.entry() == null)
        check(!File(context.noBackupFilesDir, "pairing-history.v1").exists())
    }

    private fun scan(frame: String): String {
        val qr = checkNotNull(OfflinePairing.modules(frame))
        val side = sqrt(qr.size.toDouble()).toInt()
        val n = side * 5
        val camera = ByteArray(n * n) { i -> qr[i / n / 5 * side + (i % n) / 5] }
        return checkNotNull(OfflinePairing.scan(n, n, camera))
    }

    @Test fun bothQrScansPersistAHiddenNonTransferableCopy() {
        ensureEmpty()
        val history = PairingHistory(context)
        val sample = "pairing-fixture-only"
        val invite = checkNotNull(OfflinePairing.begin())
        try {
            store.save(url, sample.toByteArray(), null)
            val previous = checkNotNull(store.entry())
            val seen = scan(invite)
            assertEquals(OfflinePairing.code(invite), OfflinePairing.code(seen))
            assertTrue(OfflinePairing.expiry(seen, url) > 0)
            assertEquals(-1L, OfflinePairing.expiry(seen, "https://api.deepseek.com/v1/chat/completions"))
            assertEquals(-1L, OfflinePairing.expiry(seen, "https://api.openai.com/v1/chat/completions"))
            val reply = OfflinePairing.issue(store, previous, seen)
            assertFalse(reply.contains(sample) || reply.contains(url))
            val frame = scan(reply)
            assertEquals(url, OfflinePairing.review(invite, frame))
            assertEquals(previous, store.entry())
            val pairCode = OfflinePairing.code(invite)
            val replyCode = OfflinePairing.code(frame)
            history.record(pairCode, replyCode)
            val rows = PairingHistory(context).display()
            assertTrue(rows.contains(pairCode) && rows.contains(replyCode))
            assertFalse(rows.contains(url) || rows.contains(sample) || rows.contains(reply))
            OfflinePairing.save(store, previous, invite, url)
            val imported = checkNotNull(ModelCredentialStore(context).entry())
            assertTrue(imported.imported)
            assertNotEquals(imported, previous)
            store.withTokenFor(url) { assertTrue(it.contentEquals(sample.toByteArray())) }
            assertTrue(runCatching { OfflinePairing.issue(store, imported, invite) }.isFailure)
            assertTrue(runCatching { OfflinePairing.save(store, imported, invite, url) }.isFailure)
        } finally {
            OfflinePairing.cancel(invite)
            store.clear(store.entry())
            history.clear()
        }
        assertTrue(history.display().isEmpty())
    }

    @Test fun canceledOrSupersededPairingCannotChangeTheExistingSlot() {
        ensureEmpty()
        val first = checkNotNull(OfflinePairing.begin())
        val second = checkNotNull(OfflinePairing.begin())
        try {
            store.save(url, "fixture".toByteArray(), null)
            val entry = checkNotNull(store.entry())
            val reply = OfflinePairing.issue(store, entry, first)
            assertNull(OfflinePairing.review(first, reply))
            OfflinePairing.cancel(first)
            assertEquals(url, OfflinePairing.review(second, OfflinePairing.issue(store, entry, second)))
            OfflinePairing.cancel(second)
            assertTrue(runCatching { OfflinePairing.save(store, entry, second, url) }.isFailure)
            assertEquals(entry, store.entry())
            assertTrue(PairingHistory(context).display().isEmpty())
        } finally {
            OfflinePairing.cancel(second)
            store.clear(store.entry())
        }
    }

    @Test fun receivingRequiresExplicitWarningAndCanBeCanceledWithoutMutation() {
        ensureEmpty()
        assertWarning(R.id.credentialReceive, R.string.pair_import_warning)
        ensureEmpty()
    }

    @Test fun sharingRequiresExplicitWarningAndCancelPreservesTheEntry() {
        ensureEmpty()
        val fixture = "synthetic-local-owner".toByteArray()
        try {
            store.save(url, fixture, null)
            val saved = store.entry()
            assertWarning(R.id.credentialShare, R.string.pair_share_warning)
            assertEquals(saved, store.entry())
            assertTrue(PairingHistory(context).display().isEmpty())
        } finally {
            store.clear(store.entry())
        }
    }

    private fun assertWarning(buttonId: Int, warningId: Int) {
        val view = instrumentation.startActivitySync(
            Intent(context, ModelCredentialActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        ) as ModelCredentialActivity
        try {
            val receive = view.findViewById<Button>(R.id.credentialReceive)
            val end = android.os.SystemClock.elapsedRealtime() + 10_000
            while (!receive.isEnabled && android.os.SystemClock.elapsedRealtime() < end) {
                instrumentation.waitForIdleSync()
                android.os.SystemClock.sleep(25)
            }
            instrumentation.runOnMainSync {
                if (BuildConfig.ASSISTANT_ONLINE) {
                    assertFalse(receive.isShown)
                    assertTrue(view.findViewById<Button>(R.id.advancedToggle).performClick())
                }
                assertTrue(receive.isShown && receive.isEnabled)
                assertEquals(buttonId == R.id.credentialShare, view.findViewById<Button>(R.id.credentialShare).isEnabled)
                assertTrue(view.findViewById<EditText>(R.id.credentialToken).text.isEmpty())
                view.findViewById<Button>(buttonId).performClick()
            }
            instrumentation.waitForIdleSync()
            instrumentation.runOnMainSync {
                val windows = android.view.inspector.WindowInspector.getGlobalWindowViews()
                val dialog = windows.single { it.findViewById<Button>(android.R.id.button1) != null }
                val params = dialog.layoutParams as WindowManager.LayoutParams
                assertTrue(params.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
                val warning = dialog.findViewById<android.widget.TextView>(android.R.id.message)
                assertEquals(view.getString(warningId), warning.text.toString())
                dialog.findViewById<Button>(android.R.id.button2).performClick()
            }
            instrumentation.waitForIdleSync()
        } finally {
            instrumentation.runOnMainSync { view.finish() }
        }
    }
}
