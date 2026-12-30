package dev.suzaku.android.ime

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import java.util.concurrent.ArrayBlockingQueue
import java.util.concurrent.Executors
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicLong

/** The debug application can supply a local fixture. It never receives a key. */
internal interface SmartPreview {
    fun preview(endpoint: String, language: String, spelling: String, before: String, full: Boolean): Array<String>?
    fun chatPreview(endpoint: String, turns: Array<String>): Array<String>?
}

/** Android has independent chat and completion authorizations. The only way
 * to use this worker without a persistent completion grant is the constant
 * sample below. Neither operation is enqueued behind a second generation. */
internal object SmartRequests {
    const val SAMPLE = "Could you send me the"
    private val ids = AtomicLong()
    private val revision = AtomicLong()
    private val main = Handler(Looper.getMainLooper())
    private val io = Executors.newSingleThreadExecutor { Thread(it, "SuzakuPrediction") }
    private val settings = ThreadPoolExecutor(
        1, 1, 10, TimeUnit.SECONDS, ArrayBlockingQueue(4),
        { task -> Thread(task, "SuzakuPredictionSettings") },
        ThreadPoolExecutor.DiscardOldestPolicy(),
    ).apply { allowCoreThreadTimeOut(true) }
    private val flight = AssistantFlight(SystemClock::elapsedRealtime, SuzakuNativeBridge::nativeSmartCancel)

    // A keyboard-wide source preference, independent of grants, secrets,
    // themes and the assistant. Never persist a spelling or a model result.
    private fun sources(context: Context) = context.applicationContext
        .createDeviceProtectedStorageContext()
        .getSharedPreferences("suzaku_candidate_source", Context.MODE_PRIVATE)

    fun localSelected(context: Context) = sources(context).getBoolean("local", false)

    // This only changes how already-authorized results are presented.
    // Pausing and the provider's typing grant remain independent.
    fun hybridSelected(context: Context) = sources(context).getBoolean("hybrid", false)

    fun selectHybrid(context: Context, hybrid: Boolean) {
        if (hybridSelected(context) == hybrid) return
        sources(context).edit().putBoolean("hybrid", hybrid).apply()
        notifyStatus()
    }

    fun selectLocal(context: Context, local: Boolean) {
        if (localSelected(context) == local) return
        sources(context).edit().putBoolean("local", local).apply()
        notifyStatus()
    }

    private val observers = mutableSetOf<() -> Unit>()
    fun observeStatus(observer: () -> Unit) { observers.add(observer) }
    fun removeStatus(observer: () -> Unit) { observers.remove(observer) }
    private fun notifyStatus() = observers.toList().forEach { it() }

    // The foreground IME owns this observer only while it has an input view.
    var onAccessChanged: ((TypingRetune?, Long) -> Unit)? = null
    var onWorkerReturned: (() -> Unit)? = null
    val version get() = revision.get()

    fun changeAccess(tuning: TypingRetune?, update: () -> Unit) {
        revision.incrementAndGet()
        flight.cancel()
        var applied = false
        try {
            update()
            applied = true
        } finally {
            val generation = revision.incrementAndGet()
            main.post {
                if (version == generation) {
                    onAccessChanged?.invoke(tuning.takeIf { applied }, generation)
                    notifyStatus()
                }
            }
        }
    }

    fun configured(context: Context, done: (AssistantAccess.Grant?, Long) -> Unit) {
        if (!BuildConfig.ASSISTANT_ONLINE) return
        val app = context.applicationContext
        val generation = version
        settings.execute {
            val grant = runCatching { AssistantAccess.smart(app).read() }.getOrNull()
            main.post {
                if (generation == version && generation % 2L == 0L) done(grant, generation)
            }
        }
    }

    fun cancel(id: Long) {
        if (id > 0L) flight.cancel(id)
    }

    fun sample(context: Context, entry: ModelCredentialStore.Entry, profile: ByokProfile,
               done: (Long, Array<String>) -> Unit): Long =
        request(context, entry.slot, entry.binding(), profile, null, SmartDraft(0, "en", SAMPLE), done)

    fun send(context: Context, grant: AssistantAccess.Grant, draft: SmartDraft,
             done: (Long, Array<String>) -> Unit): Long =
        request(context, grant.slot, grant.binding, ByokProfile.from(grant), grant, draft, done)

    private fun request(
        context: Context, slot: Int, binding: String, profile: ByokProfile,
        grant: AssistantAccess.Grant?, draft: SmartDraft, done: (Long, Array<String>) -> Unit,
    ): Long {
        if (!BuildConfig.ASSISTANT_ONLINE || !profile.valid ||
            !draft.allowed() || !SuzakuNativeBridge.loaded
        ) return 0L
        val generation = version
        if (generation % 2L != 0L) return 0L
        val workspace = draft.workspace
        val full = workspace?.fullFor != null
        if (workspace != null && (grant == null || (full && workspace.fullFor != generation))) return 0L
        val before = workspace?.before.orEmpty()
        val id = ids.incrementAndGet()
        val options = profile.typing
        val started = flight.begin(id, options.waitMs) {
            SuzakuNativeBridge.nativeSmartStart(it, options.waitMs, options.choices)
        }
        if (!started) return 0L
        val app = context.applicationContext
        fun report(response: Array<String>?) {
            val outcome = flight.poll(id, response != null)
            // A timeout can already have retired this result. The physical
            // worker returning still frees the slot for a future explicit tap.
            if (response != null) onWorkerReturned?.invoke()
            val result = when (outcome) {
                AssistantFlight.Outcome.IGNORE -> return
                AssistantFlight.Outcome.STOPPED -> arrayOf("cancelled")
                AssistantFlight.Outcome.TIMEOUT -> arrayOf("timeout")
                AssistantFlight.Outcome.RESULT -> checkNotNull(response)
            }
            done(id, if (version == generation) result else arrayOf("cancelled"))
        }
        val deadline = Runnable { report(null) }
        main.postDelayed(deadline, options.waitMs)
        io.execute {
            val response = runCatching {
                val access = AssistantAccess.smart(app)
                val store = ModelCredentialStore(app, slot)
                fun live() = generation == version && flight.current(id) &&
                    (grant == null || access.read() == grant)
                check(live())
                val entry = checkNotNull(store.entry())
                check(entry.binding() == binding)
                val bytes = store.copyForRequest(entry)
                val result = try {
                    check(live())
                    val preview = if (BuildConfig.DEBUG && app is SmartPreview) {
                        app.preview(entry.endpoint, draft.language, draft.spelling, before, full)
                    } else null
                    preview ?: SuzakuNativeBridge.nativeSmartSend(
                        id, entry.endpoint, profile.model, profile.protocol, bytes, draft.language, draft.spelling,
                        before, full,
                    )
                } finally {
                    bytes.fill(0)
                }
                check(live() && store.entry() == entry)
                result ?: arrayOf("unavailable")
            }.getOrElse { arrayOf("config") }
            main.post {
                main.removeCallbacks(deadline)
                report(response)
            }
        }
        return id
    }
}
