package dev.suzaku.android.ime

/** Page reading and commit preparation for the app's local editor.
 * Calls run on the IME thread. Only the service can deliver text to a field.
 * A new instance does not load JNI until the first call. */
internal class SuzakuNativeCandidates(private val api: Api = Jni) {
    interface Api {
        fun page(): Array<String>
        fun all(): Array<String>?
        fun legacySnapshot(): Array<String>
        fun move(delta: Int): Boolean
        fun prepare(choice: CandidateIntent.Choose): Boolean
        fun select(slot: Int)
        fun prepareSelected(force: Boolean): Boolean
        fun take(): String
    }

    private object Jni : Api {
        override fun page() = SuzakuNativeBridge.nativeRenderPage()
        override fun all() = SuzakuNativeBridge.nativeRenderCandidates()
        override fun legacySnapshot() = SuzakuNativeBridge.nativeRenderSnapshot()
        override fun move(delta: Int) = SuzakuNativeBridge.nativePageCandidates(delta)
        override fun prepare(choice: CandidateIntent.Choose) = with(choice.target) {
            SuzakuNativeBridge.nativeCommitCandidate(language, spelling, page, choice.slot, choice.text)
        }
        override fun select(slot: Int) = SuzakuNativeBridge.nativeSelectCandidate(slot)
        override fun prepareSelected(force: Boolean) = SuzakuNativeBridge.nativeCommitSelected(force)
        override fun take() = SuzakuNativeBridge.nativeTakeLastCommittedText()
    }

    private var paging = true
    private var checkedCommit = true

    fun snapshot(): SuzakuImeRenderSnapshot {
        if (paging) {
            try {
                return SuzakuImeRenderSnapshot.fromPage(api.page())
            } catch (_: UnsatisfiedLinkError) {
                paging = false
            }
        }
        return SuzakuImeRenderSnapshot.fromNativePayload(api.legacySnapshot())
    }

    fun turn(intent: CandidateIntent.TurnPage) =
        intent.target.canTurn(intent.delta) && intent.target.matches(snapshot()) && move(intent.delta)

    /** Only read the full list on demand. Keep the real page object for live
     * taps. A partial bridge can still expand the visible page by itself. */
    fun expanded(visible: CandidateRenderState): List<CandidateRenderState> {
        if (!visible.matches(snapshot())) return emptyList()
        if (visible.pages != 2 || !paging) return listOf(visible)
        val payload = try {
            api.all()
        } catch (_: UnsatisfiedLinkError) {
            return listOf(visible)
        } ?: return emptyList()
        if (payload.size !in 9..14 || payload[0] != visible.spelling ||
            payload[1] != visible.page.toString()
        ) return emptyList()
        val pages = payload.drop(2).chunked(6)
        if (pages[visible.page] != visible.labels) return emptyList()
        return pages.mapIndexed { index, labels ->
            if (index == visible.page) visible
            else visible.copy(page = index, labels = labels, selectedIndex = -1)
        }
    }

    // Assistant plans and restored drafts validate their own starting state.
    fun move(delta: Int): Boolean {
        if (!paging) return false
        return try {
            api.move(delta)
        } catch (_: UnsatisfiedLinkError) {
            // A partial bridge may describe a page without a move entry point.
            // Stop advertising navigation on the next read. Never commit.
            paging = false
            false
        }
    }

    // Null means no commit was prepared. Never read the native output slot
    // after a refusal, or treat a refused tap as an implicit first choice.
    fun take(force: Boolean, choice: CandidateIntent.Choose?): String? {
        val prepared = if (choice == null) api.prepareSelected(force) else prepare(choice)
        return if (prepared) api.take() else null
    }

    private fun prepare(choice: CandidateIntent.Choose): Boolean {
        if (choice.target.mode != CandidateRenderMode.NATIVE || choice.slot !in choice.target.labels.indices) {
            return false
        }
        if (checkedCommit) {
            try {
                return api.prepare(choice)
            } catch (_: UnsatisfiedLinkError) {
                checkedCommit = false
            }
        }
        // Older libraries lack checked commits. Compare the complete visible
        // page immediately before the two legacy operations, on the same thread.
        if (!choice.target.matches(snapshot())) return false
        api.select(choice.slot)
        return api.prepareSelected(true)
    }
}
