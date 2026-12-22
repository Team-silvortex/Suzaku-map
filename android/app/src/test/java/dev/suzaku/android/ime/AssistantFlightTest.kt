package dev.suzaku.android.ime

import dev.suzaku.android.ime.AssistantFlight.Outcome
import org.junit.Assert.*
import org.junit.Test

class AssistantFlightTest {
    private var now = 7L
    private val stops = mutableListOf<Long>()
    private val starts = mutableListOf<Long>()
    private val flight = AssistantFlight({ now }, { starts.add(it) }, { stops.add(it) })

    @Test fun editingRetiresResultsWithoutQueueingBehindTheOldWorker() {
        assertTrue(flight.begin(1))
        flight.cancel(1)
        flight.cancel(1)
        assertFalse(flight.current(1))
        assertFalse(flight.begin(2))
        assertEquals(Outcome.STOPPED, flight.poll(1, true))
        assertTrue(flight.begin(3))
        flight.cancel(1)
        assertEquals(Outcome.IGNORE, flight.poll(1, true))
        assertEquals(Outcome.IGNORE, flight.poll(1, false))
        assertTrue(flight.current(3))
        assertEquals(Outcome.RESULT, flight.poll(3, true))
        assertEquals(listOf(1L, 3L), starts)
        assertEquals(starts, stops)
    }

    @Test fun deadlineReportsOnceEvenWhenTheWorkerIsBlocked() {
        assertTrue(flight.begin(1))
        now += AssistantFlight.TIMEOUT_MS - 1
        assertEquals(Outcome.IGNORE, flight.poll(1, false))
        assertTrue(flight.current(1))
        now++
        assertFalse(flight.current(1))
        assertEquals(Outcome.TIMEOUT, flight.poll(1, false))
        assertEquals(Outcome.IGNORE, flight.poll(1, false))
        assertFalse(flight.begin(2))
        assertEquals(Outcome.IGNORE, flight.poll(1, true))
        assertEquals(listOf(1L), stops)
        assertTrue(flight.begin(3))
    }

    @Test fun aLateDeliveryOrRevokedGrantCannotWinAQueuedRace() {
        assertTrue(flight.begin(1))
        now += AssistantFlight.TIMEOUT_MS
        assertEquals(Outcome.TIMEOUT, flight.poll(1, true))
        assertEquals(Outcome.IGNORE, flight.poll(1, false))
        assertTrue(flight.begin(2))
        flight.cancel()
        now += AssistantFlight.TIMEOUT_MS
        assertEquals(Outcome.STOPPED, flight.poll(2, false))
        assertEquals(Outcome.IGNORE, flight.poll(2, true))
        assertFalse(flight.current(0))
        assertEquals(listOf(1L, 2L), stops)
    }
}
