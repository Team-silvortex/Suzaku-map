package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuImeSetupStatusTest {
    private val serviceId =
        "dev.suzaku.android.ime/dev.suzaku.android.ime.SuzakuInputMethodService"

    @Test
    fun onlyTheKeyboardThatWasActiveBeforeQuickSwitchMayBeRestored() {
        val original = "other.package/other.package.Original"
        val unrelated = "other.package/other.package.Alternate"
        val trip = QuickReturn(original)
        val enabled = listOf(unrelated, serviceId, original)
        assertEquals(original, trip.target(serviceId, enabled))
        assertEquals(null, trip.target(serviceId, listOf(unrelated, serviceId)))
        assertEquals(null, QuickReturn(serviceId).target(serviceId, enabled))
        assertEquals(null, QuickReturn(null).target(serviceId, enabled))
    }

    @Test
    fun reportsDisabledWhenExactServiceIdIsNotEnabled() {
        val status = SuzakuImeSetupStatus.resolve(
            serviceId = serviceId,
            enabledServiceIds = listOf("dev.suzaku.android.ime/.OtherService"),
            selectedServiceId = null,
        )

        assertEquals(SuzakuImeSetupState.DISABLED, status.state)
        assertFalse(status.enabled)
        assertFalse(status.selected)
        assertEquals(KeyboardAction.SETUP, status.action(true))
        assertEquals(KeyboardAction.SETUP, status.action(false))
    }

    @Test
    fun distinguishesEnabledFromActive() {
        val enabled = SuzakuImeSetupStatus.resolve(
            serviceId = serviceId,
            enabledServiceIds = listOf(serviceId),
            selectedServiceId = "other.package/.Keyboard",
        )
        assertEquals(SuzakuImeSetupState.ENABLED, enabled.state)
        assertTrue(enabled.enabled)
        assertFalse(enabled.selected)
        assertEquals(KeyboardAction.PICK, enabled.action(false))
        assertEquals(KeyboardAction.ACTIVATE, enabled.action(true))

        val active = SuzakuImeSetupStatus.resolve(
            serviceId = serviceId,
            enabledServiceIds = listOf(serviceId),
            selectedServiceId = serviceId,
        )
        assertEquals(SuzakuImeSetupState.ACTIVE, active.state)
        assertTrue(active.enabled)
        assertTrue(active.selected)
        assertEquals(KeyboardAction.PREVIOUS, active.action(false))
        assertEquals(KeyboardAction.PREVIOUS, active.action(true))
    }

    @Test
    fun selectedServiceRemainsActiveDuringTransientEnabledListRefresh() {
        val status = SuzakuImeSetupStatus.resolve(
            serviceId = serviceId,
            enabledServiceIds = emptyList(),
            selectedServiceId = serviceId,
        )

        assertEquals(SuzakuImeSetupState.ACTIVE, status.state)
        assertFalse(status.enabled)
        assertTrue(status.selected)
    }
}
