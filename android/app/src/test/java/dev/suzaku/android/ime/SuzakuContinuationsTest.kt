package dev.suzaku.android.ime

import kotlin.math.cos
import kotlin.math.sin
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuContinuationsTest {
    private fun page(vararg labels: String) =
        CandidateRenderState(CandidateRenderMode.NATIVE, 42, "zh", labels.toList(), "mingtianxiawu", 0, 0, 2)

    @Test fun sharesOnlyTheLongEndingsAndPreservesInterleavedTargets() {
        val p = page("明天下午", "明天下午的会议改到三点，你方便吗？", "明年",
            "明天下午的会议照常进行，我会提前到。", "明天下午的会议先取消，时间另约。", "mingtianxiawu")
        assertEquals(listOf("明天下午", "明天下午的会议", "明年", "mingtianxiawu"), p.items.map { it.label })
        assertFalse(p.items.first().preview)
        val fan = p.items[1]
        assertTrue(fan.grouped && fan.preview)
        assertEquals(listOf(1, 3, 4), fan.slots)
        val expanded = ExpandedChoice.local(p)
        assertEquals(p.labels, expanded.map { it.label })
        assertEquals(p.labels.indices.toList(), expanded.map { it.slot })
        assertEquals(fan.slots, expanded.filter { it.preview }.map { it.slot })
        assertTrue(expanded.all { it.source === p && it.step == null })
        assertEquals(listOf("改到三点，你方便吗？", "照常进行，我会提前到。", "先取消，时间另约。"),
            SuzakuContinuations.cues(fan, p.labels))
        assertEquals("明天下午的会议照常进行，我会提前到。", p.choose(fan.slots[1])?.text)
        assertEquals("明年", p.choose(p.items[2].slots.single())?.text)
        assertEquals(p.labels.indices.toList(), p.items.flatMap { it.slots }.sorted())
        assertTrue(p.showPager && p.hasNext)
    }

    @Test fun sharedWordsAndLateDifferencesUseTheOriginalUnicode() {
        val p = page("please send me the address.", "please send me a message.",
            "please send me the tracking number.", "please send me your number.")
        val item = p.items.single()
        assertEquals("please send me ", item.label)
        assertEquals(listOf("address.", "a message.", "tracking number.", "your number."),
            SuzakuContinuations.cues(item, p.labels))
        val japanese = page("日本語を勉強しています。", "日本語で入力できます。")
        assertEquals("日本語", japanese.items.single().label)
        val emoji = page("明天下午我们一起🧑🏾‍💻写代码", "明天下午我们一起🧑🏾‍🍳做晚饭")
        assertEquals("明天下午我们一起", emoji.items.single().label)
        assertTrue(SuzakuContinuations.cues(emoji.items.single(), emoji.labels)[1].startsWith("🧑🏾‍🍳"))
        val numbers = page("会议改到下午14点可以吗？", "会议改到下午16点可以吗？")
        assertEquals("会议改到下午", numbers.items.single().label)
        val mark = page("明天下午去か\u3099っこう集合", "明天下午去か\u309aーく集合")
        assertEquals("明天下午去", mark.items.single().label)
    }

    @Test fun differentMinutesAndPricesKeepTheWholeNumberInEachCue() {
        for ((topic, a, b) in listOf(
            Triple("集合时间", "14:15", "14:45"), Triple("集合时间", "１４：１５", "１４：４５"),
            Triple("单程票价", "8.50 元", "8.90 元"), Triple("往返票价", "３，１００ 円", "３，２００ 円"),
            Triple("地铁出口", "13 号", "15 号"),
        )) {
            val start = "周六见，${topic}："
            val first = "$a，记得带票。"
            val second = "$b，记得带票。"
            val third = "先去駅前のカフェ。"
            val p = page(start + first, "周六", start + second, "周六见，$third")
            val item = p.items.single { it.grouped }
            assertEquals(listOf(0, 2, 3), item.slots)
            assertEquals(listOf(first, second, third), SuzakuContinuations.cues(item, p.labels))
            val pair = listOf(start + first, start + second)
            val choices = SuzakuContinuations.alternatives(pair)
            assertEquals(start, choices.label)
            assertEquals(listOf(first, second), SuzakuContinuations.cues(choices, pair))
        }
    }

    @Test fun shortCompletionsAndWholeSpellingsStayDirect() {
        val p = page("he", "her", "hello", "help", "hello, how are you?", "hello, nice to meet you.")
        assertEquals(p.labels, p.items.map { it.label })
        assertTrue(p.items.none { it.preview })
        val a = "Please confirm the new meeting time before leaving this afternoon."
        val b = "Please confirm the new meeting time before lunch today."
        val own = page(a, b).copy(spelling = a)
        assertFalse(own.items[0].preview)
        assertTrue(own.items[1].preview && !own.items[1].grouped)
        assertEquals(listOf(1), own.items[1].slots)
        val full = page(a, b)
        assertEquals(2, full.items.single().slots.size)
        for (mode in CandidateRenderMode.entries.filterNot { it == CandidateRenderMode.NATIVE }) {
            assertTrue(full.copy(mode = mode).items.isEmpty())
        }
    }

    @Test fun onlyCollapseRepeatedClausesWithDistinctNumbers() {
        val later = "14:45，别忘了带票。"
        val early = "14:15，别忘了带票。"
        assertEquals(listOf("14:15", null, "14:45"),
            SuzakuContinuations.sectorNumbers(listOf(early, "先喝咖啡。", later)))
        assertEquals(listOf(null, null),
            SuzakuContinuations.sectorNumbers(listOf(early, "14:45，改在东门见。")))
        assertEquals(listOf(null, null),
            SuzakuContinuations.sectorNumbers(listOf("3A，别忘了带票。", "4A，别忘了带票。")))
        assertEquals(listOf(null, "14:45", null),
            SuzakuContinuations.sectorNumbers(listOf(early, later, "14:15，在车站见。")))
        assertEquals(listOf("14:15", "14:45"),
            SuzakuContinuations.sectorNumbers(listOf("14:15", "14:45")))
    }

    @Test fun mixedPagesNeverLoseOrInventSlots() {
        val rows = listOf("明天上午一起来试试看。", "明天上午一起讨论吧。", "明天上午",
            "日本語で話せますか？", "日本語でお願いします。", "好")
        for (i in rows.indices) {
            val labels = rows.drop(i) + rows.take(i)
            val state = page(*labels.toTypedArray())
            val items = state.items
            assertEquals(labels.indices.toList(), items.flatMap { it.slots }.sorted())
            assertEquals(items.map { it.slots.first() }.sorted(), items.map { it.slots.first() })
            assertEquals(2, items.count { it.grouped })
            for (item in items) for (slot in item.slots) {
                assertTrue(labels[slot].startsWith(item.label))
                assertEquals(labels[slot], state.choose(slot)?.text)
            }
        }
    }

    @Test fun innerRailFollowsTheSameStopsWithoutStealingTheHubOrChattering() {
        for (count in 2..6) {
            val ring = FanArc(150f, 96f, count).apply { railWidth = 24f }
            assertEquals(84f, ring.track, 0f)
            assertNull(ring.slot(0f, -71f))
            assertNull(ring.slot(0f, 83f))
            fun along(sectors: Double, hold: Int? = null): Int? {
                val a = Math.PI * sectors / count
                return ring.slot((-ring.track * cos(a)).toFloat(), (-ring.track * sin(a)).toFloat(), hold)
            }
            for (i in 0 until count) assertEquals(i, along(i + 0.5))
            assertEquals(1, along(1.01))
            assertEquals(0, along(1.01, 0))
            assertEquals(1, along(0.99, 1))
            assertEquals(1, along(1.10, 0))
            assertEquals(0, along(0.90, 1))
        }
    }

    @Test fun theThumbMayScrubOnlyTheUpperRing() {
        for (n in 2..6) {
            val ring = FanArc(150f, 90f, n)
            assertNull(ring.slot(0f, 0f))
            assertNull(ring.slot(0f, 110f))
            assertNull(ring.slot(0f, -155f))
            assertNull(ring.slot(Float.NaN, 0f))
            assertEquals(0, ring.slot(-120f, 0f))
            assertEquals(n - 1, ring.slot(120f, 0f))
            for (i in 0 until n) {
                val x = (-120 * cos(ring.angle(i))).toFloat()
                val y = (-120 * sin(ring.angle(i))).toFloat()
                assertEquals(i, ring.slot(x, y))
            }
        }
    }
}
