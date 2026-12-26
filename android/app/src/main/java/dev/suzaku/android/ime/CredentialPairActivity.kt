package dev.suzaku.android.ime

import android.Manifest
import android.app.Activity
import android.app.AlertDialog
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.drawable.BitmapDrawable
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.CheckBox
import android.widget.ImageView
import android.widget.TextView
import java.util.concurrent.Executors
import kotlin.math.sqrt

/** Foreground only. Closing or rotating this screen discards the pairing. */
class CredentialPairActivity : Activity() {
    private lateinit var title: TextView
    private lateinit var hint: TextView
    private lateinit var code: TextView
    private lateinit var timer: TextView
    private lateinit var image: ImageView
    private lateinit var next: Button
    private lateinit var close: Button
    private lateinit var store: ModelCredentialStore
    private val io = Executors.newSingleThreadExecutor { Thread(it, "SuzakuOfflinePair") }
    private val main = Handler(Looper.getMainLooper())
    private var previous: ModelCredentialStore.Entry? = null
    private var camera: PairingCamera? = null
    private var confirm: AlertDialog? = null
    private var sharing = false
    @Volatile private var stopped = false
    @Volatile private var invitation: String? = null
    private var deadline = 0L

    override fun onCreate(state: Bundle?) {
        setTheme(SuzakuImeSettingsStore(this).appearance.resolve(resources.configuration.uiMode).style)
        super.onCreate(state)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        if (state != null || !intent.hasExtra(SHARE)) return finish()
        setContentView(R.layout.activity_pairing)
        excludeContentCapture()
        title = findViewById(R.id.pairTitle)
        hint = findViewById(R.id.pairHint)
        code = findViewById(R.id.pairCode)
        timer = findViewById(R.id.pairTimer)
        image = findViewById(R.id.pairImage)
        next = findViewById(R.id.pairNext)
        close = findViewById(R.id.pairClose)
        close.setOnClickListener { finish() }
        next.setOnClickListener { startScanner() }
        val slot = intent.getIntExtra(SLOT, 0)
        if (slot !in ModelCredentialStore.slots) return finish()
        store = ModelCredentialStore(applicationContext, slot)
        sharing = intent.getBooleanExtra(SHARE, false)
        deadline = SystemClock.elapsedRealtime() + 180_000
        tick()
        work {
            previous = store.entry()
            if (sharing) {
                val entry = checkNotNull(previous)
                check(!entry.imported)
                // Check policy before asking for camera access.
                val allowed = OfflinePairing.targetPolicy(entry.endpoint)
                if (allowed < 0) return@work fail(R.string.pair_restricted)
                check(allowed > 0)
                ui { startScanner() }
            } else {
                val frame = checkNotNull(OfflinePairing.begin())
                invitation = frame
                display(frame, false)
            }
        }
    }

    private fun tick() {
        if (stopped || isFinishing) return
        val remaining = deadline - SystemClock.elapsedRealtime()
        if (remaining <= 0) return end(R.string.pair_expired)
        timer.text = getString(R.string.pair_time, (remaining + 999) / 1000)
        main.postDelayed(::tick, 500)
    }

    private fun startScanner() {
        next.visibility = View.GONE
        image.setImageDrawable(null)
        code.text = ""
        title.setText(if (sharing) R.string.pair_scan_invite else R.string.pair_scan_reply)
        hint.setText(R.string.pair_camera)
        if (checkSelfPermission(Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf(Manifest.permission.CAMERA), CAMERA)
            return
        }
        camera = PairingCamera(this, { if (!stopped) image.setImageBitmap(it) }) { frame ->
            if (!stopped && !isFinishing) {
                camera = null
                image.setImageDrawable(null)
                if (frame == null) end(R.string.pair_no_camera) else review(frame)
            }
        }.also { it.start() }
    }

    @Deprecated("Activity permission callback for API 29")
    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, results: IntArray) {
        if (requestCode != CAMERA || stopped || isFinishing) return
        if (results.firstOrNull() == PackageManager.PERMISSION_GRANTED) startScanner()
        else end(R.string.pair_no_camera)
    }

    private fun review(frame: String) = work {
        val id = if (sharing) frame else checkNotNull(invitation)
        val target = if (sharing) checkNotNull(previous).endpoint
            else checkNotNull(OfflinePairing.review(id, frame))
        check(ModelCredential.validEndpoint(target))
        val remaining = OfflinePairing.expiry(id, target) * 1000 - System.currentTimeMillis()
        check(remaining > 0)
        val shortCode = OfflinePairing.code(frame)
        ui {
            deadline = minOf(deadline, SystemClock.elapsedRealtime() + remaining)
            confirmTransfer(target, shortCode) {
                work issue@{
                    if (sharing) {
                        val response = OfflinePairing.issue(store, checkNotNull(previous), id)
                        if (response == "oversize") return@issue fail(R.string.pair_large)
                        display(response, true, shortCode)
                    } else {
                        OfflinePairing.save(store, previous, id, target)
                        ui { end(R.string.pair_imported) }
                    }
                }
            }
        }
    }

    private fun confirmTransfer(target: String, shortCode: String, action: () -> Unit) {
        val check = CheckBox(this).apply {
            setText(R.string.pair_checked)
            filterTouchesWhenObscured = true
            isSaveEnabled = false
            isChecked = false
        }
        val prompt = when {
            sharing -> R.string.pair_share_warning
            previous != null -> R.string.pair_overwrite
            else -> R.string.pair_import_warning
        }
        val approve = if (sharing) R.string.pair_issue else R.string.pair_accept
        confirm = AlertDialog.Builder(this)
            .setTitle(R.string.pair_verify)
            .setMessage("$shortCode\n\n$target\n\n" + getString(prompt))
            .setView(check)
            .setNegativeButton(android.R.string.cancel) { _, _ -> finish() }
            .setOnCancelListener { finish() }
            .setPositiveButton(approve) { _, _ ->
                if (check.isChecked && !stopped && SystemClock.elapsedRealtime() < deadline) action()
                else finish()
            }.create().apply {
                window?.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
                show()
                val positive = getButton(AlertDialog.BUTTON_POSITIVE)
                positive.filterTouchesWhenObscured = true
                positive.isEnabled = false
                check.setOnCheckedChangeListener { _, enabled -> positive.isEnabled = enabled }
                getButton(AlertDialog.BUTTON_NEGATIVE).requestFocus()
            }
    }

    private fun display(frame: String, sealed: Boolean, receiver: String = "") {
        val modules = checkNotNull(OfflinePairing.modules(frame))
        val side = sqrt(modules.size.toDouble()).toInt()
        val pixels = IntArray(modules.size) { if (modules[it] == 0.toByte()) -0x1000000 else -1 }
        val bitmap = Bitmap.createBitmap(pixels, side, side, Bitmap.Config.ARGB_8888)
        val comparison = OfflinePairing.code(frame)
        if (sealed && !stopped) {
            try {
                PairingHistory(applicationContext).record(receiver, comparison)
            } catch (_: Exception) {
                return fail(R.string.pair_history_error)
            }
        }
        ui {
            title.setText(if (sealed) R.string.pair_result else R.string.pair_invite)
            hint.setText(if (sealed) R.string.pair_result_hint else R.string.pair_invite_hint)
            code.text = comparison
            image.setImageDrawable(BitmapDrawable(resources, bitmap).apply { isFilterBitmap = false })
            if (sealed) close.setText(android.R.string.ok) else next.visibility = View.VISIBLE
        }
    }

    private fun ui(action: () -> Unit) = runOnUiThread {
        if (!stopped && !isFinishing) action()
    }

    private fun work(task: () -> Unit) {
        hint.setText(R.string.credential_busy)
        io.execute {
            if (!stopped) try {
                task()
            } catch (_: Exception) {
                fail(R.string.pair_error)
            } catch (_: LinkageError) {
                fail(R.string.pair_error)
            }
        }
    }

    private fun fail(message: Int) = ui { end(message) }

    private fun end(message: Int) {
        stopPairing()
        title.setText(R.string.pair_title)
        hint.setText(message)
        timer.text = ""
        next.visibility = View.GONE
        close.setText(android.R.string.ok)
    }

    private fun stopPairing() {
        if (stopped) return
        stopped = true
        main.removeCallbacksAndMessages(null)
        camera?.close()
        confirm?.dismiss()
        if (::image.isInitialized) {
            image.setImageDrawable(null)
            code.text = ""
        }
        io.execute { invitation?.let { OfflinePairing.cancel(it) } }
        io.shutdown()
    }

    override fun onStart() {
        super.onStart()
        SuzakuBubbleService.privateScreen(this, true)
    }

    override fun onStop() {
        SuzakuBubbleService.privateScreen(this, false)
        stopPairing()
        if (!isFinishing) finish()
        super.onStop()
    }

    companion object {
        const val SHARE = "dev.suzaku.android.ime.SHARE"
        const val SLOT = "dev.suzaku.android.ime.SLOT"
        private const val CAMERA = 818
    }
}
