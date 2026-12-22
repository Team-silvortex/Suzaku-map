package dev.suzaku.android.ime

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import java.util.UUID
import java.util.concurrent.ArrayBlockingQueue
import java.util.concurrent.Executors
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicLong

/** A consent is scoped to a specific sealed record, protocol and model. There
 * is no chat history, bearer or endpoint in these preferences. Worker only. */
internal class AssistantAccess(context: Context) {
    private val app = context.applicationContext
    private val prefs get() = app.getSharedPreferences("assistant-access-v1", Context.MODE_PRIVATE)

    data class Grant(val binding: String, val model: String, val protocol: String, val epoch: String)

    fun read(): Grant? {
        if (!BuildConfig.ASSISTANT_ONLINE || app.isDeviceProtectedStorage) return null
        val saved = prefs.all
        val model = saved["model"] as? String ?: return null
        val protocol = saved["protocol"] as? String ?: return null
        if (!validModel(model) || protocol !in protocols) return null
        return Grant(saved["binding"] as? String ?: return null, model, protocol,
            saved["epoch"] as? String ?: return null)
    }

    fun enable(entry: ModelCredentialStore.Entry, model: String, protocol: String, previous: Grant?) {
        require(BuildConfig.ASSISTANT_ONLINE && validModel(model) && protocol in protocols)
        ModelCredentialStore(app).withCurrent(entry) {
            synchronized(lock) {
                check(read() == previous)
                AssistantRequests.stopActive()
                check(prefs.edit().clear().putString("binding", entry.binding()).putString("model", model)
                    .putString("protocol", protocol).putString("epoch", UUID.randomUUID().toString()).commit())
            }
        }
    }

    fun disable() {
        if (!BuildConfig.ASSISTANT_ONLINE) return
        synchronized(lock) {
            AssistantRequests.stopActive()
            check(prefs.edit().clear().commit())
        }
    }

    companion object {
        private val lock = Any()
        val protocols = listOf("openai-compatible", "chat-completions", "chat-completions-low")

        fun validModel(model: String) = model != "auto" && model.length in 1..256 &&
            model.all { it.code in 33..126 } && !model.contains("://")
    }
}

/** Only the explicit chat Send gesture can create a request. All Keystore and
 * HTTP work stays off the IME thread. A cancelled callback cannot reach a new
 * owner even if the user typed the same words again. */
internal object AssistantRequests {
    private val io = Executors.newSingleThreadExecutor { Thread(it, "SuzakuChat") }
    private val main = Handler(Looper.getMainLooper())
    private val ids = AtomicLong()
    private val flight = AssistantFlight(SystemClock::elapsedRealtime,
        SuzakuNativeBridge::nativeAssistantStart, SuzakuNativeBridge::nativeAssistantCancel)
    // A closed/reopened keyboard must not wait for an old HTTP call to
    // unwind to learn whether chat is configured. Only the latest lookup matters.
    private val settingsIo = ThreadPoolExecutor(
        1, 1, 10, TimeUnit.SECONDS, ArrayBlockingQueue(1),
        { task -> Thread(task, "SuzakuChatSettings") },
        ThreadPoolExecutor.DiscardOldestPolicy(),
    ).apply { allowCoreThreadTimeOut(true) }

    fun configured(context: Context, done: (AssistantAccess.Grant?) -> Unit) {
        val app = context.applicationContext
        settingsIo.execute {
            val grant = runCatching { AssistantAccess(app).read() }.getOrNull()
            main.post { done(grant) }
        }
    }

    fun stopActive() = flight.cancel()
    fun cancel(id: Long) = flight.cancel(id)

    fun send(context: Context, grant: AssistantAccess.Grant, turns: Array<String>,
             done: (Long, Array<String>) -> Unit): Long {
        if (!BuildConfig.ASSISTANT_ONLINE) return 0L
        val id = ids.incrementAndGet()
        if (!flight.begin(id)) return 0L
        fun report(result: Array<String>?) {
            when (flight.poll(id, completed = result != null)) {
                AssistantFlight.Outcome.RESULT -> done(id, checkNotNull(result))
                AssistantFlight.Outcome.STOPPED -> done(id, arrayOf("cancelled"))
                AssistantFlight.Outcome.TIMEOUT -> done(id, arrayOf("timeout"))
                AssistantFlight.Outcome.IGNORE -> Unit
            }
        }
        val deadline = Runnable { report(null) }
        main.postDelayed(deadline, AssistantFlight.TIMEOUT_MS)
        val app = context.applicationContext
        io.execute {
            val result = runCatching {
                val settings = AssistantAccess(app)
                val store = ModelCredentialStore(app)
                check(flight.current(id) && settings.read() == grant)
                val entry = checkNotNull(store.entry())
                check(grant.binding == entry.binding())
                val bytes = store.copyForAssistant(entry)
                val answer = try {
                    check(flight.current(id) && settings.read() == grant)
                    SuzakuNativeBridge.nativeAssistantSend(id, entry.endpoint, grant.model, grant.protocol, bytes, turns)
                } finally {
                    bytes.fill(0)
                }
                check(flight.current(id) && settings.read() == grant && store.entry() == entry)
                answer ?: arrayOf("unavailable")
            }.getOrElse { arrayOf("config") }
            main.post {
                main.removeCallbacks(deadline)
                report(result)
            }
        }
        return id
    }
}
