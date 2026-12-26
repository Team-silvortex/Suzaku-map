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

/** A consent is scoped to a task, sealed record, protocol and model. There
 * is no chat history, bearer or endpoint in these preferences. Worker only. */
internal class AssistantAccess(context: Context, private val task: Task = Task.CHAT) {
    enum class Task(val file: String) {
        CHAT("assistant-access-v1"), SMART("smart-access-v1"),
    }

    private val app = context.applicationContext
    private val prefs get() = app.getSharedPreferences(task.file, Context.MODE_PRIVATE)

    data class Grant(
        val binding: String, val model: String, val protocol: String, val epoch: String,
        val typing: TypingOptions = TypingOptions(), val slot: Int = 0,
        val directVoice: Boolean = false,
    ) {
        fun matches(entry: ModelCredentialStore.Entry?) =
            entry != null && entry.slot == slot && entry.binding() == binding
    }

    fun read(): Grant? {
        if (!BuildConfig.ASSISTANT_ONLINE || app.isDeviceProtectedStorage) return null
        val saved = prefs.all
        val model = saved["model"] as? String ?: return null
        val protocol = saved["protocol"] as? String ?: return null
        if (!validModel(model) || ByokFormat.find(protocol) == null) return null
        val options = if (task == Task.SMART) TypingOptions.from(saved) ?: return null else TypingOptions()
        val slot = if ("slot" in saved) saved["slot"] as? Int ?: return null else 0
        if (slot !in ModelCredentialStore.slots) return null
        val epoch = saved["epoch"] as? String ?: return null
        return Grant(saved["binding"] as? String ?: return null, model, protocol, epoch, options, slot,
            directVoice = task == Task.CHAT && epoch.isNotBlank() && saved["voice_epoch"] == epoch)
    }

    // This opt-in cannot travel with a service template, shared credential,
    // smart typing approval or even a new chat approval for the same model.
    fun setDirectVoice(previous: Grant, enabled: Boolean) {
        require(task == Task.CHAT && BuildConfig.ASSISTANT_ONLINE)
        val entry = checkNotNull(ModelCredentialStore(app, previous.slot).entry())
        check(previous.matches(entry))
        ModelCredentialStore(app, entry.slot).withCurrent(entry) {
            synchronized(lock) {
                check(read() == previous)
                update {
                    val epoch = UUID.randomUUID().toString()
                    val edit = prefs.edit().putString("epoch", epoch)
                    if (enabled) edit.putString("voice_epoch", epoch) else edit.remove("voice_epoch")
                    check(edit.commit())
                }
            }
        }
    }

    fun enable(
        entry: ModelCredentialStore.Entry, model: String, protocol: String, previous: Grant?,
        options: TypingOptions = TypingOptions(),
    ) {
        require(BuildConfig.ASSISTANT_ONLINE && ByokProfile(model, protocol, options).valid)
        require(task == Task.SMART || options == TypingOptions())
        save(entry, ByokProfile(model, protocol, options), previous, null)
    }

    /** The keyboard can only retune an already-authorized typing grant.
     * Build the new values here, never from a model-supplied profile. */
    fun tune(previous: Grant, level: SmartLevel, proposedBy: Grant?) {
        require(task == Task.SMART && BuildConfig.ASSISTANT_ONLINE)
        val entry = checkNotNull(ModelCredentialStore(app, previous.slot).entry())
        check(previous.matches(entry))
        val profile = ByokProfile.from(previous)
        val next = profile.tune(level)
        check(next.valid && next != profile)
        save(entry, next, previous, proposedBy, tuning = true)
    }

    private fun save(
        entry: ModelCredentialStore.Entry, profile: ByokProfile, previous: Grant?, proposedBy: Grant?,
        tuning: Boolean = false,
    ) {
        ModelCredentialStore(app, entry.slot).withCurrent(entry) {
            synchronized(lock) {
                check(read() == previous)
                if (proposedBy != null) check(AssistantAccess(app).read() == proposedBy)
                val next = Grant(entry.binding(), profile.model, profile.protocol,
                    UUID.randomUUID().toString(), profile.typing, entry.slot)
                val change = if (tuning) TypingRetune(checkNotNull(previous), next) else null
                update(change) {
                    val edit = prefs.edit().clear().putString("binding", next.binding).putString("model", profile.model)
                        .putInt("slot", entry.slot)
                        .putString("protocol", profile.protocol).putString("epoch", next.epoch)
                    if (task == Task.SMART) edit.putTypingOptions(profile.typing)
                    check(edit.commit())
                    ByokDefaults(app, entry.slot).remember(entry, profile, task)
                }
            }
        }
    }

    fun disable(expected: Grant? = null) {
        if (!BuildConfig.ASSISTANT_ONLINE) return
        synchronized(lock) {
            if (expected != null) check(read() == expected)
            update { check(prefs.edit().clear().commit()) }
        }
    }

    private fun update(tuning: TypingRetune? = null, change: () -> Unit) {
        if (task == Task.CHAT) {
            AssistantRequests.stopActive()
            change()
        } else {
            SmartRequests.changeAccess(tuning, change)
        }
    }

    companion object {
        private val lock = Any()

        fun smart(context: Context) = AssistantAccess(context, Task.SMART)

        fun revokeSlot(context: Context, slot: Int) {
            if (!BuildConfig.ASSISTANT_ONLINE) return
            synchronized(lock) {
                for (task in Task.entries) {
                    val access = AssistantAccess(context, task)
                    if (access.read()?.slot == slot) access.disable()
                }
                ByokDefaults(context, slot).clear()
            }
        }

        fun validModel(model: String) = model != "auto" && model.length in 1..256 &&
            model.all { it.code in 33..126 } && !model.contains("://") &&
            !model.startsWith("sk-", ignoreCase = true) && !model.contains('?') && !model.contains('#')
    }
}

/** Send, or a single opt-in spoken question, can create a request. All Keystore and
 * HTTP work stays off the IME thread. A cancelled callback cannot reach a new
 * owner even if the user typed the same words again. */
internal object AssistantRequests {
    private val io = Executors.newSingleThreadExecutor { Thread(it, "SuzakuChat") }
    private val main = Handler(Looper.getMainLooper())
    private val ids = AtomicLong()
    private val flight = AssistantFlight(SystemClock::elapsedRealtime, SuzakuNativeBridge::nativeAssistantCancel)
    // A closed/reopened keyboard must not wait for an old HTTP call to
    // unwind to learn whether chat is configured. Only the latest lookup matters.
    private val settingsIo = ThreadPoolExecutor(
        1, 1, 10, TimeUnit.SECONDS, ArrayBlockingQueue(1),
        { task -> Thread(task, "SuzakuChatSettings") },
        ThreadPoolExecutor.DiscardOldestPolicy(),
    ).apply { allowCoreThreadTimeOut(true) }

    fun configured(context: Context, done: (AssistantAccess.Grant?, AssistantAccess.Grant?) -> Unit) {
        val app = context.applicationContext
        settingsIo.execute {
            val grant = runCatching { AssistantAccess(app).read() }.getOrNull()
            val smart = runCatching { AssistantAccess.smart(app).read() }.getOrNull()
            main.post { done(grant, smart) }
        }
    }

    fun stopActive() = flight.cancel()
    fun cancel(id: Long) = flight.cancel(id)

    fun send(context: Context, grant: AssistantAccess.Grant, turns: Array<String>, settingsOnly: Boolean = false,
             done: (Long, Array<String>) -> Unit): Long {
        if (!BuildConfig.ASSISTANT_ONLINE) return 0L
        val id = ids.incrementAndGet()
        if (!flight.begin(id, AssistantFlight.TIMEOUT_MS, SuzakuNativeBridge::nativeAssistantStart)) return 0L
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
                val store = ModelCredentialStore(app, grant.slot)
                check(flight.current(id) && settings.read() == grant)
                val entry = checkNotNull(store.entry())
                check(grant.matches(entry))
                val bytes = store.copyForRequest(entry)
                val answer = try {
                    check(flight.current(id) && settings.read() == grant)
                    val preview = if (BuildConfig.DEBUG && app is SmartPreview) {
                        app.chatPreview(entry.endpoint, turns)
                    } else null
                    preview ?: SuzakuNativeBridge.nativeAssistantSend(
                        id, entry.endpoint, grant.model, grant.protocol, bytes, turns, settingsOnly,
                    )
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
