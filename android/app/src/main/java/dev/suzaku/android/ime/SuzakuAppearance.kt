package dev.suzaku.android.ime

import android.app.LocaleManager
import android.content.Context
import android.content.res.Configuration
import android.os.Build
import android.util.TypedValue
import android.view.ContextThemeWrapper

internal enum class SuzakuSkin(val code: String, val label: Int, val style: Int) {
    SUZAKU("suzaku", R.string.skin_suzaku, R.style.Theme_SuzakuIme),
    BAIHU("baihu", R.string.skin_baihu, R.style.Theme_SuzakuIme_Baihu),
    QINGLONG("qinglong", R.string.skin_qinglong, R.style.Theme_SuzakuIme_Qinglong),
    XUANWU("xuanwu", R.string.skin_xuanwu, R.style.Theme_SuzakuIme_Xuanwu);

    companion object {
        fun fromCode(code: String?, fallback: SuzakuSkin) = entries.firstOrNull { it.code == code } ?: fallback
    }
}

// Store choices, never the last resolved color. A system transition cannot
// overwrite the user's fixed skin or their preference for the opposite mode.
internal data class SuzakuAppearance(
    val followSystem: Boolean = false,
    val manual: SuzakuSkin = SuzakuSkin.SUZAKU,
    val light: SuzakuSkin = SuzakuSkin.SUZAKU,
    val dark: SuzakuSkin = SuzakuSkin.XUANWU,
) {
    fun resolve(uiMode: Int): SuzakuSkin = when {
        !followSystem -> manual
        uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES -> dark
        else -> light
    }
}

internal fun Context.skinColor(attribute: Int): Int {
    val value = TypedValue()
    check(theme.resolveAttribute(attribute, value, true))
    return value.data
}

/** Android may give IME and overlay windows the system locale even when
 * setup uses a per-app language. Keep their display, insets and density. */
internal fun Context.keyboardTheme(skin: SuzakuSkin): ContextThemeWrapper {
    val themed = ContextThemeWrapper(this, skin.style)
    if (Build.VERSION.SDK_INT >= 33) {
        val selected = getSystemService(LocaleManager::class.java)?.applicationLocales
        if (selected != null && !selected.isEmpty) {
            themed.applyOverrideConfiguration(Configuration().apply { setLocales(selected) })
        }
    }
    return themed
}
