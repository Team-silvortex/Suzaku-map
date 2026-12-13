package dev.suzaku.android.ime

object SuzakuNativeBridge {
    init {
        runCatching { System.loadLibrary("suzaku_map") }
    }

    external fun nativeDescribeImeHost(): String
    external fun nativeDescribeImeDispatch(): String
    external fun nativeDescribePanelCompanion(): String
    external fun nativeDescribeBootstrap(): String
    external fun nativeRegistrationHint(): String
    external fun nativeRegistrationTarget(): String
    external fun nativeRegistrationReady(): Boolean

    external fun nativeActivateSession(): Boolean
    external fun nativeDeactivateSession()
    external fun nativeSetInputLanguage(language: String): Boolean
    // Worker only. Uses fixed samples and never changes the active editor.
    external fun nativeWarmInputLanguage(language: String): Boolean
    external fun nativeReplaceMarkedText(text: String): Boolean
    external fun nativeClearMarkedText()
    external fun nativeMoveSelection(delta: Int)
    external fun nativeSelectCandidate(index: Int)
    // One tap on the exact rendered page. A rejected tap has no fallback.
    external fun nativeCommitCandidate(language: String, spelling: String, page: Int, index: Int, text: String): Boolean
    external fun nativeCommitSelected(force: Boolean): Boolean
    external fun nativeCandidateCount(): Int
    external fun nativeSelectedIndex(): Int
    external fun nativeCandidateLabel(index: Int): String
    external fun nativeDisplayText(): String
    external fun nativePageCandidates(delta: Int): Boolean
    external fun nativeRenderPage(): Array<String>
    external fun nativeRenderSnapshot(): Array<String>
    external fun nativeTakeLastCommittedText(): String
}
