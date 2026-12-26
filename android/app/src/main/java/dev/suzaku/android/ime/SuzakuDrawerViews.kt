package dev.suzaku.android.ime

import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView

/** Owned by one inflated keyboard. No references survive a configuration rebuild. */
internal class SuzakuDrawerViews(val root: View) {
    val voiceDrawer: View = root.findViewById(R.id.voiceDrawer)
    val stickerDrawer: LinearLayout = root.findViewById(R.id.stickerDrawer)
    val handwriteDrawer: View = root.findViewById(R.id.handwriteDrawer)
    val clipboardDrawer: View = root.findViewById(R.id.clipboardDrawer)
    val voiceStatus: TextView = root.findViewById(R.id.voiceStatus)
    val voiceLevelRow: LinearLayout = root.findViewById(R.id.voiceLevelRow)
    val voiceTranscriptInput: EditText = root.findViewById(R.id.voiceTranscriptInput)
    val handwriteStatus: TextView = root.findViewById(R.id.handwriteStatus)
    val handwriteCanvas: SuzakuHandwriteCanvasView = root.findViewById(R.id.handwriteCanvas)
    val handwriteCandidateStrip: LinearLayout = root.findViewById(R.id.handwriteCandidateStrip)
    val clipboardPreview: TextView = root.findViewById(R.id.clipboardPreview)
    val clipboardStatus: TextView = root.findViewById(R.id.clipboardStatus)
    val voiceListenButton: Button = root.findViewById(R.id.voiceListenButton)
    val voiceUseTranscriptButton: Button = root.findViewById(R.id.voiceUseTranscriptButton)
    val voiceCommitButton: Button = root.findViewById(R.id.voiceCommitButton)
    val voiceClearButton: Button = root.findViewById(R.id.voiceClearButton)
    val handwriteApplyButton: Button = root.findViewById(R.id.handwriteApplyButton)
    val handwriteClearButton: Button = root.findViewById(R.id.handwriteClearButton)
    val clipboardPasteButton: Button = root.findViewById(R.id.clipboardPasteButton)
    val clipboardRefreshButton: Button = root.findViewById(R.id.clipboardRefreshButton)
    val voiceLevelMeter = SuzakuVoiceLevelMeter(
        voiceLevelRow,
        listOf(
            root.findViewById(R.id.voiceLevelBar1),
            root.findViewById(R.id.voiceLevelBar2),
            root.findViewById(R.id.voiceLevelBar3),
            root.findViewById(R.id.voiceLevelBar4),
        ),
    )
}
