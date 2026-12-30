package dev.suzaku.android.ime

object SuzakuNativeBridge {
    internal val loaded = runCatching { System.loadLibrary("suzaku_map") }.isSuccess

    external fun nativeDescribeImeHost(): String
    external fun nativeDescribeImeDispatch(): String
    external fun nativeDescribePanelCompanion(): String
    external fun nativeDescribeBootstrap(): String
    external fun nativeRegistrationHint(): String
    external fun nativeRegistrationTarget(): String
    external fun nativeRegistrationReady(): Boolean

    external fun nativeActivateSession(): Boolean
    external fun nativeActivateConversionSession(): Boolean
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
    external fun nativeRenderCandidates(): Array<String>?
    // Pairs of verified output prefixes and exact unconsumed spellings.
    // Null requests completed dictionary words for a local literal-only page.
    external fun nativePinyinSegments(reading: String, conversion: String?): Array<String>?
    external fun nativeRenderSnapshot(): Array<String>
    external fun nativeTakeLastCommittedText(): String

    // A separate slot for an explicitly authorized composition or one fixed sample.
    external fun nativeSmartStart(id: Long, waitMs: Long, choices: Int): Boolean
    external fun nativeSmartCancel(id: Long)
    external fun nativeSmartSend(
        id: Long, endpoint: String, model: String, protocol: String, token: ByteArray,
        language: String, spelling: String, workspaceBefore: String, wholeDraft: Boolean,
    ): Array<String>?

    // The inline composer uses a separate offline editor and a short-lived
    // network ticket. The live app session never supplies chat messages.
    external fun nativeAssistantPage(language: String, spelling: String, page: Int): Array<String>?
    external fun nativeAssistantCommand(line: String): Array<String>?
    external fun nativeAssistantStart(id: Long): Boolean
    external fun nativeAssistantCancel(id: Long)
    external fun nativeAssistantSend(
        id: Long, endpoint: String, model: String, protocol: String, token: ByteArray, turns: Array<String>,
        settingsOnly: Boolean,
    ): Array<String>?
}
