package dev.suzaku.android.ime

import android.content.ClipDescription
import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import android.graphics.Bitmap
import android.graphics.Canvas
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.OpenableColumns
import android.util.AtomicFile
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputContentInfo
import java.io.File
import java.io.FileNotFoundException

/** Stable public names for original, built-in artwork only. This catalog
 * contains no imported images, filesystem paths, account or usage data. */
internal enum class SuzakuSticker(val key: String, val label: Int, val fallback: String) {
    WAVE("hello", R.string.sticker_wave, "(｡･ω･)ﾉﾞ"),
    HEART("love", R.string.sticker_heart, "(♡˙︶˙♡)"),
    CHEER("yay", R.string.sticker_cheer, "٩(ˊᗜˋ*)و"),
    THINK("hmm", R.string.sticker_think, "(・・?)"),
    TEARS("sob", R.string.sticker_tears, "(╥﹏╥)"),
    FIRE("fire", R.string.sticker_fire, "(ง •̀_•́)ง"),
    NAP("sleep", R.string.sticker_nap, "(－ω－) zzZ"),
    HOLIDAY("holiday", R.string.sticker_holiday, "☆*:.｡. Merry Christmas! .｡.:*☆");

    val filename get() = "suzaku-$key.png"
    val uri: Uri get() = Uri.parse("content://" + BuildConfig.APPLICATION_ID + ".stickers/v1/" + filename)

    fun insert(connection: InputConnection, description: String): Boolean = runCatching {
        val content = InputContentInfo(uri, ClipDescription(description, arrayOf(MIME)), null)
        connection.commitContent(content, InputConnection.INPUT_CONTENT_GRANT_READ_URI_PERMISSION, null)
    }.getOrDefault(false)

    companion object {
        const val MIME = "image/png"

        fun supported(info: EditorInfo?): Boolean = info?.contentMimeTypes?.any {
            !it.isNullOrEmpty() && ClipDescription.compareMimeTypes(MIME, it)
        } == true
    }
}

/** Android grants the receiving editor temporary, read-only access to one
 * specific PNG. No directory traversal or arbitrary path mapping is needed:
 * only an exact match to a bundled catalog URI can select an artwork. */
class StickerProvider : ContentProvider() {
    override fun onCreate() = true

    private fun sticker(uri: Uri) = SuzakuSticker.entries.firstOrNull { it.uri == uri }

    override fun getType(uri: Uri): String? = sticker(uri)?.let { SuzakuSticker.MIME }

    // Render lazily on the reader's provider call. The bounded, versioned
    // cache is seekable for editors which cannot decode a pipe.
    @Synchronized
    private fun image(item: SuzakuSticker): File {
        val folder = File(checkNotNull(context).cacheDir, "suzaku-stickers-v1")
        if (!folder.isDirectory && !folder.mkdirs()) throw FileNotFoundException()
        val file = File(folder, item.filename)
        if (file.isFile && file.length() > 0L) return file
        val output = AtomicFile(file)
        val bitmap = Bitmap.createBitmap(512, 512, Bitmap.Config.ARGB_8888)
        try {
            StickerArt.draw(Canvas(bitmap), item, 512f)
            val stream = output.startWrite()
            try {
                check(bitmap.compress(Bitmap.CompressFormat.PNG, 100, stream))
                output.finishWrite(stream)
            } catch (failure: Exception) {
                output.failWrite(stream)
                throw failure
            }
        } finally {
            bitmap.recycle()
        }
        return file
    }

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor {
        if (mode != "r") throw FileNotFoundException()
        val item = sticker(uri) ?: throw FileNotFoundException()
        return ParcelFileDescriptor.open(image(item), ParcelFileDescriptor.MODE_READ_ONLY)
    }

    override fun query(uri: Uri, projection: Array<out String>?, selection: String?,
                       selectionArgs: Array<out String>?, sortOrder: String?): Cursor? {
        val item = sticker(uri) ?: return null
        val supported = listOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE)
        val columns = projection?.filter { it in supported } ?: supported
        return MatrixCursor(columns.toTypedArray(), 1).apply {
            val row = newRow()
            for (name in columns) row.add(if (name == OpenableColumns.SIZE) image(item).length() else item.filename)
        }
    }

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?) = 0
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?) = 0
}
