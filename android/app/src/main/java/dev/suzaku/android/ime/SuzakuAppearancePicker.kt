package dev.suzaku.android.ime

import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.util.TypedValue
import android.view.ContextThemeWrapper
import android.view.Gravity
import android.view.View
import android.widget.CompoundButton
import android.widget.LinearLayout
import android.widget.RadioButton
import android.widget.RadioGroup
import android.widget.TextView
import kotlin.math.roundToInt

/** The full palette lives in the launcher. The keyboard only reviews a
 * proposed setting and reads the same saved colors. */
internal class SuzakuAppearancePicker(
    private val root: View,
    private val store: SuzakuImeSettingsStore,
    private val changed: () -> Unit,
) {
    private val follow = root.findViewById<CompoundButton>(R.id.skinFollowSystem)
    private val manual = root.findViewById<LinearLayout>(R.id.skinManual)
    private val light = root.findViewById<LinearLayout>(R.id.skinLight)
    private val dark = root.findViewById<LinearLayout>(R.id.skinDark)
    private val context = root.context
    private var syncing = false

    init {
        follow.setOnCheckedChangeListener { _, enabled ->
            if (!syncing) save(store.appearance.copy(followSystem = enabled))
        }
        sync()
    }

    private fun save(value: SuzakuAppearance) {
        if (!follow.isShown || !follow.isAttachedToWindow || value == store.appearance) return
        store.appearance = value
        sync()
        changed()
    }

    fun sync() {
        val value = store.appearance
        syncing = true
        follow.isChecked = value.followSystem
        manual.visibility = if (value.followSystem) View.GONE else View.VISIBLE
        light.visibility = if (value.followSystem) View.VISIBLE else View.GONE
        dark.visibility = light.visibility
        if (value.followSystem) {
            row(light, R.string.skin_light, value.light) { save(store.appearance.copy(light = it)) }
            row(dark, R.string.skin_dark, value.dark) { save(store.appearance.copy(dark = it)) }
        } else {
            row(manual, R.string.skin_manual, value.manual) { save(store.appearance.copy(manual = it)) }
        }
        syncing = false
    }

    private fun dp(value: Int) = (value * context.resources.displayMetrics.density).roundToInt()

    private fun row(parent: LinearLayout, title: Int, selected: SuzakuSkin, choose: (SuzakuSkin) -> Unit) {
        val options = parent.getChildAt(1) as? RadioGroup ?: RadioGroup(context).apply {
            parent.addView(TextView(context).apply {
                setText(title)
                textSize = 13f
                setTextColor(context.skinColor(R.attr.skinSecondary))
                setPadding(dp(2), dp(5), dp(2), dp(4))
                isAccessibilityHeading = true
            })
            orientation = RadioGroup.HORIZONTAL
            // Leave room for the typeface used by each script. Rounding the
            // emblem, spacing and CJK line separately can exceed a fixed row.
            parent.addView(this, LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT)
            for (skin in SuzakuSkin.entries) {
                val sample = ContextThemeWrapper(context, skin.style)
                val swatch = RadioButton(context).apply {
                    id = View.generateViewId()
                    buttonDrawable = null
                    val emblem = TypedValue()
                    check(sample.theme.resolveAttribute(R.attr.skinEmblemSmall, emblem, true))
                    setCompoundDrawablesWithIntrinsicBounds(null, sample.getDrawable(emblem.resourceId), null, null)
                    compoundDrawablePadding = dp(2)
                    gravity = Gravity.CENTER
                    isSaveEnabled = false
                    minWidth = 0
                    minHeight = dp(58)
                    textSize = 14f
                    setPadding(dp(2), dp(6), dp(2), dp(4))
                    // A singleLine TextView measures against a scrolling
                    // width. Fit the complete name within the actual tile.
                    maxLines = 1
                    val maximum = TypedValue.applyDimension(
                        TypedValue.COMPLEX_UNIT_SP, 14f, resources.displayMetrics,
                    ).roundToInt()
                    setAutoSizeTextTypeUniformWithConfiguration(
                        minOf(dp(12), maximum - 1), maximum, 1, TypedValue.COMPLEX_UNIT_PX,
                    )
                    setText(skin.label)
                    foregroundGravity = Gravity.TOP or Gravity.END
                    contentDescription = context.getString(R.string.skin_option,
                        context.getString(title), context.getString(skin.label))
                    fun paint(checked: Boolean) {
                        setTypeface(null, if (checked) Typeface.BOLD else Typeface.NORMAL)
                        setTextColor(sample.skinColor(if (checked) R.attr.skinOnAccent else R.attr.skinStrong))
                        foreground = if (checked) sample.getDrawable(R.drawable.ic_theme_selected)
                            ?.mutate()?.apply { setTint(currentTextColor) } else null
                        background = GradientDrawable().apply {
                            cornerRadius = dp(9).toFloat()
                            setColor(sample.skinColor(if (checked) R.attr.skinAccent else R.attr.skinSurface))
                            setStroke(dp(if (checked) 2 else 1),
                                sample.skinColor(if (checked) R.attr.skinStrong else R.attr.skinBorder))
                        }
                    }
                    paint(false)
                    setOnCheckedChangeListener { _, checked -> paint(checked) }
                    setOnClickListener { if (isShown && !syncing) choose(skin) }
                }
                addView(swatch, RadioGroup.LayoutParams(0, RadioGroup.LayoutParams.MATCH_PARENT, 1f).apply {
                    setMargins(dp(2), 0, dp(2), 0)
                })
            }
        }
        options.check(options.getChildAt(selected.ordinal).id)
    }
}
