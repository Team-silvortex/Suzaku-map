//! Input tools share one strip. Each control owns its visible area and can
//! expand into the surrounding space, never across a neighbouring button.
use super::*;

pub(super) struct Toolbar {
    pub quads: Vec<CandidateQuad>,
    pub labels: Vec<TextLayout>,
    pub targets: Vec<InteractiveTarget>,
}

impl Toolbar {
    pub(super) fn build(
        chrome: &PanelChromeState,
        theme: &PanelTheme,
        metrics: &PanelSceneMetrics,
        top: f32,
        scale: f32,
    ) -> Self {
        let ui = chrome.ui_language;
        let expanded = chrome.input_modes_expanded;
        let mut strip = Self {
            quads: Vec::new(),
            labels: Vec::new(),
            targets: Vec::with_capacity(8),
        };
        let px = match chrome.text_scale {
            DisplayTextScale::Small => 1.8,
            DisplayTextScale::Medium => 2.0,
            DisplayTextScale::Large => 2.35,
        } * scale;
        let measure = |s: &str| measure_text_prefix_width(s, usize::MAX, px, 0.0).ceil();
        let gap = metrics.tool_gap;
        let h = metrics.tool_button_h;
        let y = top + (metrics.tools_header_h - h) * 0.5;
        let left = metrics.panel_x + 7.0 * scale;
        let right = metrics.panel_x + metrics.panel_width - 7.0 * scale;
        let span = (right - left).max(0.0);
        let help = expanded && chrome.quick_start.is_some();
        let count = if help {
            8
        } else if expanded {
            7
        } else {
            3
        };
        // Leave a draggable gap even at phone widths with the guide exposed.
        let usable = span - 28.0 * scale - (count - 1) as f32 * gap;
        let side = (h + 6.0 * scale).min((usable / count as f32).max(0.0));
        let icon = (22.0 * scale).min(side);
        let pad = 8.0 * scale;
        let icon_slot = icon + 4.0 * scale;
        let mut controls = Vec::with_capacity(count);
        let assistant = ui.tr("AI Assistant");
        let full_width = measure(assistant) + 2.0 * pad + icon_slot;
        let short_width = measure("AI") + 1.5 * pad;
        let budget = usable - (count - 1) as f32 * side;
        let (caption, ai_width, show_badge) =
            if full_width <= budget && (!expanded || span >= 500.0 * scale) {
                (assistant, full_width, true)
            } else if short_width + icon_slot <= budget {
                ("AI", short_width + icon_slot, true)
            } else {
                ("AI", short_width.min(budget).max(side), false)
            };
        controls.push((
            InteractionKind::OpenAssistant,
            [left, y, ai_width, h],
            Some(caption),
            show_badge,
            false,
        ));
        let tabs_left = left + ai_width + gap;
        let span = (right - tabs_left).max(0.0);
        if expanded {
            let modes = [
                (InputMode::VirtualKeyboard, ui.tr("Keyboard")),
                (InputMode::Dictation, ui.tr("Voice")),
                (InputMode::Handwriting, ui.tr("Handwriting")),
                (InputMode::Translation, ui.tr("Translate")),
            ];
            // Keep every tab stationary when switching tools. Drop decoration
            // before dropping labels, and never show half of a translated name.
            let widths = modes.map(|(_, name)| (measure(name) + 2.0 * pad).max(side));
            // Keep a drag gap even when the guide contracts to a question mark.
            let reserve = if help {
                let guide = measure(ui.tr("Quick start")) + 2.0 * pad;
                let permitted = span - 6.0 * (side + gap) - 28.0 * scale;
                if guide <= permitted {
                    guide + gap
                } else {
                    side + gap
                }
            } else {
                0.0
            };
            let available = span - 2.0 * side - 5.0 * gap - 28.0 * scale - reserve;
            let text_width = widths.iter().sum::<f32>();
            let labels_fit = text_width <= available;
            let icons_fit = text_width + 4.0 * icon_slot <= available;

            let mut x = tabs_left;
            for ((mode, name), width) in modes.into_iter().zip(widths) {
                let w = if icons_fit {
                    width + icon_slot
                } else if labels_fit {
                    width
                } else {
                    (available * 0.25).clamp(side, 56.0 * scale)
                };
                controls.push((
                    InteractionKind::InputModeButton(mode),
                    [x, y, w, h],
                    labels_fit.then_some(name),
                    icons_fit || !labels_fit,
                    chrome.active_input_mode == mode,
                ));
                x += w + gap;
            }
            if help {
                let caption = ui.tr("Quick start");
                let full = measure(caption) + 2.0 * pad;
                let end = right - 2.0 * (side + gap);
                let (caption, width) = if x + 28.0 * scale + full <= end {
                    (caption, full)
                } else {
                    ("?", side)
                };
                controls.push((
                    InteractionKind::OpenQuickStart,
                    [end - width, y, width, h],
                    Some(caption),
                    false,
                    false,
                ));
            }
        }
        let setting = ui.tr("Settings");
        let show = ui.tr("Show input methods");
        let folded_width = |s: &str| measure(s) + icon_slot + 2.0 * pad;
        let show_label = !expanded && folded_width(show) + side + gap + 24.0 * scale <= span;
        let toggle_w = if show_label { folded_width(show) } else { side };
        let settings_label =
            !expanded && folded_width(setting) + toggle_w + gap + 24.0 * scale <= span;
        let settings_w = if settings_label {
            folded_width(setting)
        } else {
            side
        };
        // Keep settings beside the fold control in both modes. In the folded
        // strip the gap to its left belongs to dragging and adjustable hit slop.
        controls.push((
            InteractionKind::SettingsToggle,
            [right - toggle_w - gap - settings_w, y, settings_w, h],
            settings_label.then_some(setting),
            true,
            chrome.settings_open,
        ));
        controls.push((
            InteractionKind::InputModesToggle,
            [right - toggle_w, y, toggle_w, h],
            show_label.then_some(show),
            true,
            false,
        ));

        let slop = chrome.pointer_target_slop_tenths as f32 / 10.0;
        let dx = scale + slop * 0.5;
        let dy = (0.5 + slop * 0.2).min(3.0) * scale;
        for (i, &(kind, rect, caption, draw_icon, selected)) in controls.iter().enumerate() {
            let [x, _, w, _] = rect;
            let start = if i == 0 {
                metrics.panel_x
            } else {
                let previous = controls[i - 1].1;
                (previous[0] + previous[2] + x) * 0.5 + 0.5 * scale
            };
            let end = controls
                .get(i + 1)
                .map_or(metrics.panel_x + metrics.panel_width, |next| {
                    (x + w + next.1[0]) * 0.5 - 0.5 * scale
                });
            let hit_x = (x - dx).max(start);
            strip.targets.push(InteractiveTarget {
                kind,
                rect: [
                    hit_x,
                    y - dy,
                    ((x + w + dx).min(end) - hit_x).max(0.0),
                    h + dy * 2.0,
                ],
            });
            let pressed = chrome.pressed_interaction == Some(kind);
            let hovered = chrome.hovered_interaction == Some(kind);
            let guide = kind == InteractionKind::OpenQuickStart;
            // The assistant is a primary action. A selected input tool
            // shows the current mode, also when only icons fit.
            let primary = kind == InteractionKind::OpenAssistant;
            let ink = if primary {
                theme.surface
            } else if selected || guide {
                theme.accent_text
            } else {
                theme.text_primary
            };
            let radius = 8.0 * scale;
            if primary || selected || hovered || pressed || guide {
                let fill = if primary {
                    theme.accent_text
                } else if pressed {
                    theme.surface_muted
                } else if guide || (selected && hovered) {
                    theme.accent_soft
                } else {
                    theme.surface
                };
                strip.quads.push(CandidateQuad::rounded(rect, fill, radius));
            }
            if selected || pressed || hovered {
                let border = if selected {
                    theme.accent_text
                } else {
                    theme.accent
                };
                strip
                    .quads
                    .push(CandidateQuad::outline(rect, border, radius, scale));
            }
            let mut label_rect = rect;
            if draw_icon {
                let icon_x = if caption.is_some() {
                    x + pad
                } else {
                    x + (w - icon) * 0.5
                };
                let bounds = [icon_x, y + (h - icon) * 0.5, icon, icon];
                let quads = &mut strip.quads;
                match kind {
                    InteractionKind::InputModeButton(InputMode::VirtualKeyboard) => {
                        append_keyboard_icon_quads(quads, bounds, ink)
                    }
                    InteractionKind::InputModeButton(InputMode::Dictation) => {
                        append_mic_icon_quads(quads, bounds, ink)
                    }
                    InteractionKind::InputModeButton(InputMode::Handwriting) => {
                        append_pen_icon_quads(quads, bounds, ink)
                    }
                    InteractionKind::InputModeButton(InputMode::Translation) => {
                        translation_icon(quads, bounds, ink)
                    }
                    InteractionKind::OpenAssistant => {
                        quads.push(CandidateQuad::rounded(bounds, theme.surface, icon * 0.5));
                        quads.extend(theme_badge_quads(
                            chrome.active_theme(),
                            [
                                icon_x + scale,
                                bounds[1] + scale,
                                icon - 2.0 * scale,
                                icon - 2.0 * scale,
                            ],
                            hovered,
                            pressed,
                        ));
                    }
                    InteractionKind::SettingsToggle => {
                        append_gear_icon_quads(quads, bounds, ink, theme.surface_alt)
                    }
                    InteractionKind::InputModesToggle => {
                        append_chevron_icon_quads(quads, bounds, ink, expanded)
                    }
                    _ => unreachable!("toolbar controls are defined above"),
                }
                label_rect[0] += icon_slot;
                label_rect[2] -= icon_slot;
            }
            if let Some(name) = caption {
                strip.labels.push(label(name, label_rect, px, ink));
            }
        }
        strip
    }
}

// Keep the 文 mark aligned with the other icons on systems without CJK fonts.
fn translation_icon(quads: &mut Vec<CandidateQuad>, rect: [f32; 4], ink: [f32; 4]) {
    use crate::ime::{icon_curve, icon_line};
    const STROKE: f32 = 0.064;
    icon_line(quads, rect, [0.46, 0.14], [0.52, 0.25], ink, STROKE);
    icon_line(quads, rect, [0.16, 0.32], [0.84, 0.32], ink, STROKE);
    for curve in [
        [[0.68, 0.34], [0.61, 0.59], [0.46, 0.73], [0.17, 0.84]],
        [[0.32, 0.39], [0.42, 0.62], [0.58, 0.76], [0.83, 0.84]],
    ] {
        icon_curve(quads, rect, curve, ink, STROKE);
    }
}

fn label(text: &str, rect: [f32; 4], px: f32, color: [f32; 4]) -> TextLayout {
    TextBlock {
        text: text.to_owned(),
        origin: [0.0; 2],
        max_width: rect[2],
        pixel_size: px,
        letter_spacing: 0.0,
        line_gap: 0.0,
        max_lines: 1,
        color,
        align: TextAlign::Center,
        role: TextRole::ToolButton,
    }
    .layout_in_rect(rect, [0.0; 2])
}
