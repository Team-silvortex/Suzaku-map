package dev.suzaku.android.ime

/** What survives Back from Write in a single editor. A language choice alone
 * must not pin the old spelling, undo history or model context. */
internal class WritingReturn private constructor(
    val field: Long,
    val languages: SuzakuLanguagePair,
    val draft: WritingDraft? = null,
    val preview: SmartKeyboard.Bookmark? = null,
) {
    // Only after the owner has verified the same editor during a view rebuild.
    fun rebound(generation: Long): WritingReturn {
        draft?.rebind(generation)
        return WritingReturn(generation, languages, draft)
    }

    companion object {
        fun capture(
            draft: WritingDraft,
            quickLanguages: SuzakuLanguagePair,
            mark: SmartKeyboard.Bookmark?,
        ): WritingReturn? {
            val current = mark?.takeIf { it.draft === draft.seed }
            // Keep a displayed answer even before adoption, never a pending call.
            if (draft.canInsert && (draft.dirty || current?.preview?.labels != null)) {
                return WritingReturn(draft.field, draft.languages, draft, current)
            }
            return if (draft.languages != quickLanguages) WritingReturn(draft.field, draft.languages) else null
        }

        fun restored(draft: WritingDraft) = WritingReturn(draft.field, draft.languages, draft)
    }
}
