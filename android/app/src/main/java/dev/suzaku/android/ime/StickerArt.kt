package dev.suzaku.android.ime

import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import dev.suzaku.android.ime.SuzakuSticker.*

/** A small vermilion bird. Thumbnails and the transparent PNG use exactly
 * the same vector paths. No fonts, remote assets or launcher icon required. */
internal class StickerArt private constructor(private val canvas: Canvas) {
    private val ink = 0xff562433.toInt()
    private val berry = 0xffbd2942.toInt()
    private val red = 0xfff44a3c.toInt()
    private val orange = 0xffff813d.toInt()
    private val gold = 0xffffc342.toInt()
    private val peach = 0xffff9e81.toInt()
    private val cream = 0xffffedba.toInt()
    private val face = 0xfffff8df.toInt()
    private val white = Color.WHITE
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        strokeJoin = Paint.Join.ROUND
        strokeCap = Paint.Cap.ROUND
    }

    private fun Path.m(x: Int, y: Int) = moveTo(x.toFloat(), y.toFloat())
    private fun Path.l(x: Int, y: Int) = lineTo(x.toFloat(), y.toFloat())
    private fun Path.q(a: Int, b: Int, x: Int, y: Int) = quadTo(a.toFloat(), b.toFloat(), x.toFloat(), y.toFloat())
    private fun Path.c(a: Int, b: Int, d: Int, e: Int, x: Int, y: Int) =
        cubicTo(a.toFloat(), b.toFloat(), d.toFloat(), e.toFloat(), x.toFloat(), y.toFloat())

    private fun draw(path: Path, color: Int, width: Float = 0f) {
        paint.style = if (width > 0) Paint.Style.STROKE else Paint.Style.FILL
        paint.color = color
        paint.strokeWidth = width
        canvas.drawPath(path, paint)
    }

    private fun shape(color: Int, outline: Float = 0f, sticker: Boolean = false, path: Path.() -> Unit) {
        val art = Path().apply(path).apply { close() }
        if (sticker) draw(art, white, 10f)
        draw(art, color)
        if (outline > 0f) draw(art, ink, outline)
    }

    private fun line(width: Float, color: Int = ink, path: Path.() -> Unit) = draw(Path().apply(path), color, width)
    private fun dot(color: Int, x: Int, y: Int, dx: Int, dy: Int = dx) {
        paint.style = Paint.Style.FILL
        paint.color = color
        canvas.drawOval((x - dx).toFloat(), (y - dy).toFloat(), (x + dx).toFloat(), (y + dy).toFloat(), paint)
    }

    private fun mirror(right: Boolean, block: () -> Unit) {
        canvas.save()
        if (right) canvas.scale(-1f, 1f, 80f, 80f)
        block()
        canvas.restore()
    }

    private fun star(x: Int, y: Int, r: Int) {
        shape(gold, 2.6f, true) {
            m(x, y - r); q(x + 1, y - 1, x + r, y); q(x + 1, y + 1, x, y + r)
            q(x - 1, y + 1, x - r, y); q(x - 1, y - 1, x, y - r)
        }
    }

    private fun heart(x: Int, y: Int, scale: Float) {
        canvas.save()
        canvas.translate(x.toFloat(), y.toFloat())
        canvas.scale(scale, scale)
        shape(0xfff73b64.toInt(), 3.4f) {
            m(0, -8); c(17, -29, 43, -2, 0, 23); c(-43, -2, -17, -29, 0, -8)
        }
        line(3.3f, 0xffffb9c2.toInt()) { m(-15, -3); q(-14, -8, -9, -8) }
        canvas.restore()
    }

    private fun wing(up: Boolean, snug: Boolean) {
        if (up) {
            shape(red, 3.7f, true) {
                m(42, 106); c(22, 109, 4, 80, 13, 68)
                q(16, 65, 21, 73); q(22, 60, 29, 70); q(32, 64, 39, 78); l(51, 102)
            }
            line(5f, orange) { m(18, 81); q(21, 92, 28, 95) }
        } else if (snug) {
            shape(red, 3.6f) {
                m(36, 105); q(42, 100, 52, 105); c(86, 109, 60, 137, 39, 123); q(33, 118, 36, 105)
            }
            line(4f, orange) { m(43, 108); l(53, 111) }
        } else {
            shape(red, 3.5f) {
                m(40, 100); c(51, 117, 34, 132, 26, 119)
                q(22, 119, 25, 112); q(21, 99, 33, 96)
            }
            line(4f, orange) { m(30, 105); q(29, 109, 32, 111) }
        }
    }

    private fun eye(mood: SuzakuSticker, right: Boolean) {
        when {
            mood == NAP -> line(4.3f) { m(46, 79); q(54, 86, 62, 79) }
            mood == CHEER || mood == HEART || mood == HOLIDAY || mood == WAVE && right ->
                line(4.4f) { m(46, 81); q(54, 67, 62, 81) }
            mood == TEARS -> {
                line(4f) { m(45, 78); l(62, 78) }
                shape(0xff60cfea.toInt(), 2f) { m(47, 80); l(60, 80); l(59, 104); q(53, 113, 46, 104) }
                line(2.8f, white) { m(50, 85); l(50, 98) }
                line(3f) { m(46, 67); q(54, 68, 60, 63) }
            }
            else -> {
                val x = if (mood == THINK) (if (right) 49 else 59) else 54
                val y = if (mood == THINK) 74 else 78
                dot(ink, x, y, 7, 9)
                dot(white, x - 2, y - 3, 3)
                dot(0xffffba73.toInt(), x + 2, y + 4, 2)
                if (mood == FIRE) line(4.5f) { m(44, 66); l(65, 74) }
            }
        }
    }

    private fun bird(mood: SuzakuSticker) {
        if (mood == FIRE) {
            shape(orange, 3.5f, true) {
                m(47, 133); q(1, 123, 13, 72); q(21, 84, 21, 79); q(10, 64, 24, 39)
                q(30, 65, 50, 57); q(119, 74, 123, 20); q(147, 40, 138, 71); l(149, 59)
                q(159, 124, 107, 136)
            }
        }
        val happy = mood == CHEER
        for (right in listOf(false, true)) mirror(right) {
            shape(gold, 3.4f, true) {
                m(56, 128); q(40, 141, 54, 147); q(77, 149, 69, 132)
            }
            if (happy || mood == WAVE && right) wing(true, false)
        }
        shape(red, 4f, true) {
            m(72, 37); c(7, 38, 5, 143, 79, 139); c(150, 144, 155, 40, 86, 37)
            q(86, 25, 106, 18); q(84, 11, 74, 28); q(66, 21, 68, 10)
            q(50, 18, 65, 35); q(50, 26, 42, 29); q(51, 39, 72, 37)
        }
        shape(berry) { m(30, 98); q(81, 128, 130, 98); c(126, 149, 33, 148, 30, 98) }
        shape(cream) { m(39, 96); l(121, 96); c(124, 149, 33, 149, 39, 96) }
        shape(face) { m(80, 65); c(20, 18, 2, 123, 80, 111); c(158, 123, 140, 18, 80, 65) }
        shape(gold) { m(74, 46); q(80, 49, 87, 45); l(80, 58) }
        for (right in listOf(false, true)) mirror(right) {
            dot(peach, 46, 91, 9, 5)
            line(1.8f, white) { m(42, 92); l(44, 89); m(47, 92); l(49, 89) }
            eye(mood, right)
        }
        if (happy || mood == TEARS || mood == WAVE) {
            shape(0xffda3645.toInt(), 3f) { m(68, 87); q(80, 116, 92, 87) }
            dot(peach, 80, 96, 4, 2)
        }
        shape(gold, 2.6f) { m(68, 86); q(80, 73, 92, 86); q(80, 98, 68, 86) }

        when (mood) {
            HOLIDAY -> {
                val green = 0xff1e987a.toInt()
                shape(green, 3.5f, true) { m(104, 110); l(126, 139); l(106, 153); l(89, 122) }
                line(5f, cream) { m(104, 136); l(115, 129); m(108, 143); l(119, 135) }
                shape(green, 3.5f) { m(32, 100); q(80, 122, 126, 100); l(122, 118); q(80, 138, 39, 117) }
                shape(berry, 3.8f, true) {
                    m(49, 42); q(89, -25, 143, 43); l(112, 36); l(117, 54)
                }
                shape(white, 3.5f) {
                    m(50, 32); q(89, 24, 117, 42); q(130, 59, 112, 60)
                    q(84, 43, 50, 50); q(33, 43, 50, 32)
                }
                dot(ink, 137, 45, 13); dot(white, 137, 45, 10)
                star(20, 61, 9)
            }
            THINK -> {
                line(13f, white) { m(119, 25); c(124, 5, 157, 22, 134, 35); l(131, 40) }
                line(6.5f) { m(119, 25); c(124, 5, 157, 22, 134, 35); l(131, 40) }
                dot(white, 129, 50, 7); dot(ink, 129, 50, 4)
            }
            HEART -> {
                heart(80, 119, 1.25f)
                heart(128, 29, 0.65f)
                heart(26, 45, 0.45f)
            }
            NAP -> {
                line(11f, white) { m(113, 37); l(126, 37); l(114, 50); l(127, 50) }
                line(4.5f) { m(113, 37); l(126, 37); l(114, 50); l(127, 50) }
                line(5f) { m(128, 12); l(145, 12); l(130, 28); l(146, 28) }
                star(29, 46, 8)
            }
            WAVE -> {
                line(5f) { m(137, 54); l(143, 46); m(128, 48); l(129, 39) }
                star(23, 49, 10)
            }
            CHEER -> { star(25, 42, 10); star(131, 37, 13); star(143, 110, 7) }
            TEARS -> for (right in listOf(false, true)) mirror(right) {
                shape(0xff54cdee.toInt(), 2.4f, true) { m(21, 82); c(0, 84, 14, 106, 21, 82) }
            }
            FIRE -> star(138, 35, 8)
        }
        if (!happy) {
            wing(false, mood == HEART || mood == NAP || mood == THINK)
            if (mood != WAVE) mirror(true) { wing(false, mood == HEART || mood == NAP) }
        }
    }

    companion object {
        fun draw(canvas: Canvas, sticker: SuzakuSticker, size: Float) {
            canvas.save()
            canvas.scale(size / 160f, size / 160f)
            StickerArt(canvas).bird(sticker)
            canvas.restore()
        }
    }
}
