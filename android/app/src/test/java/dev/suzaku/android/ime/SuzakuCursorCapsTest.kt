package dev.suzaku.android.ime

import java.util.ArrayDeque
import java.util.concurrent.Executor
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuCursorCapsTest {
    private val worker = ArrayDeque<Runnable>()
    private val ui = ArrayDeque<Runnable>()
    private val caps = SuzakuCursorCaps(Executor { worker.add(it) }, Executor { ui.add(it) })

    @Test
    fun longBurstKeepsOnlyTheLastReadingAndNeverBlocksTheEdit() {
        val reads = mutableListOf<Int>()
        val paints = mutableListOf<Boolean>()
        fun type(index: Int) = caps.request({
            reads.add(index)
            if (index == 200) 8192 else 0
        }, { paints.add(it) })
        type(0)
        for (i in 1..100) type(i)
        assertTrue(reads.isEmpty())
        assertEquals(1, worker.size)
        worker.remove().run()
        for (i in 101..200) type(i)
        ui.remove().run()
        assertTrue(paints.isEmpty())
        assertEquals(1, worker.size)
        worker.remove().run()
        assertTrue(paints.isEmpty())
        ui.remove().run()
        assertEquals(listOf(0, 200), reads)
        assertEquals(listOf(true), paints)
        assertTrue(worker.isEmpty() && ui.isEmpty())
    }

    @Test
    fun anEditorChangeRetiresBothTheOldAnswerAndThePendingRead() {
        caps.request({ 8192 }) { error("retired editor") }
        caps.request({ error("retired read") }) { error("retired editor") }
        caps.cancel()
        worker.remove().run()
        ui.remove().run()
        assertTrue(worker.isEmpty())
        caps.request({ throw IllegalStateException("closed connection") }) { error("closed connection") }
        worker.remove().run()
        ui.remove().run()
        val paints = mutableListOf<Boolean>()
        caps.request({ 8192 }) { error("replaced editor") }
        worker.remove().run()
        caps.cancel()
        caps.request({ 0 }) { paints.add(it) }
        ui.remove().run()
        worker.remove().run()
        ui.remove().run()
        assertEquals(listOf(false), paints)
    }
}
