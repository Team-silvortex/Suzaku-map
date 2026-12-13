package dev.suzaku.android.ime

import java.util.EnumSet
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/** One request per language per process. No service, editor or text crosses threads. */
internal object SuzakuLanguageWarmup {
    private val requested = EnumSet.noneOf(SuzakuInputLanguage::class.java)
    // Serial preparation bounds peak allocation on language switches. Retire the
    // worker when idle, keeping only the same shared indexes as normal typing.
    private val worker = ThreadPoolExecutor(
        0, 1, 5, TimeUnit.SECONDS, LinkedBlockingQueue(),
        { task -> Thread(task, "SuzakuVocabulary") },
    )

    @Synchronized
    fun request(language: SuzakuInputLanguage) {
        if (!requested.add(language)) return
        worker.execute {
            try {
                SuzakuNativeBridge.nativeWarmInputLanguage(language.code)
            } catch (_: UnsatisfiedLinkError) {
                // Older bridge. Normal candidate lookup can initialize its own caches.
            }
        }
    }
}
