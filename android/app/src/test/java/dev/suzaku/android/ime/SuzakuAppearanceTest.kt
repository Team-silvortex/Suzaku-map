package dev.suzaku.android.ime

import android.content.res.Configuration
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class SuzakuAppearanceTest {
    private val day = Configuration.UI_MODE_NIGHT_NO or Configuration.UI_MODE_TYPE_NORMAL
    private val night = Configuration.UI_MODE_NIGHT_YES or Configuration.UI_MODE_TYPE_DESK

    @Test fun onlyOptingInUsesTheDeviceMode() {
        val defaults = SuzakuAppearance()
        assertFalse(defaults.followSystem)
        assertEquals(SuzakuSkin.SUZAKU, defaults.resolve(night))
        val auto = defaults.copy(followSystem = true)
        assertEquals(SuzakuSkin.SUZAKU, auto.resolve(day))
        assertEquals(SuzakuSkin.XUANWU, auto.resolve(night))
        assertEquals(auto.light, auto.resolve(Configuration.UI_MODE_NIGHT_UNDEFINED))
    }

    @Test fun everyPairIsIndependentAndSwitchingBackRestoresTheFixedSkin() {
        for (light in SuzakuSkin.entries) for (dark in SuzakuSkin.entries) {
            val fixed = SuzakuAppearance(manual = SuzakuSkin.QINGLONG, light = light, dark = dark)
            val auto = fixed.copy(followSystem = true)
            repeat(3) {
                assertEquals(light, auto.resolve(day))
                assertEquals(dark, auto.resolve(night))
            }
            assertEquals(fixed, auto.copy(followSystem = false))
            assertEquals(SuzakuSkin.QINGLONG, fixed.resolve(day))
            assertEquals(SuzakuSkin.QINGLONG, fixed.resolve(night))
        }
    }

    @Test fun preferenceIdsAreUniqueAndUnknownValuesUseTheSlotDefault() {
        for (skin in SuzakuSkin.entries) {
            assertEquals(skin, SuzakuSkin.fromCode(skin.code, SuzakuSkin.BAIHU))
        }
        assertEquals(SuzakuSkin.SUZAKU, SuzakuSkin.fromCode("future", SuzakuSkin.SUZAKU))
        assertEquals(SuzakuSkin.XUANWU, SuzakuSkin.fromCode(null, SuzakuSkin.XUANWU))
    }
}
