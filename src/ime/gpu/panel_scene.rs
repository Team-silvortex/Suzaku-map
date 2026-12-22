use super::*;
use crate::platform::voice_host::voice_transcript_placeholder;
use std::time::Instant;

/// The native projection is a contiguous slice of at most six host candidates.
/// Keep the slot range intact as the header narrows, even on a partial last page.
fn native_action_hint(
    chrome: &PanelChromeState,
    page: NativeCandidatePage,
    visible: usize,
    fits: impl Fn(&str) -> bool,
) -> String {
    let ui = chrome.ui_language;
    if page.busy {
        let waiting = ui.tr("Waiting for input method");
        return if fits(waiting) {
            waiting
        } else {
            ui.tr("Waiting")
        }
        .to_owned();
    }
    let slots = if visible == 1 {
        "1".to_owned()
    } else {
        format!("1–{visible}")
    };
    let actions = ui.tr("{} to adopt · Click to commit").replace("{}", &slots);
    if !fits(&actions) {
        let short = format!("{slots} · {}", ui.tr("Adopt"));
        return if fits(&short) { short } else { slots };
    }
    let mut keys = [false, true]
        .into_iter()
        .filter(|&forward| page.target(forward).is_some())
        .map(|forward| chrome.native_page_key(forward));
    let Some(first) = keys.next() else {
        return actions;
    };
    let mut full = format!("{actions} · {first}");
    if let Some(next) = keys.next() {
        full.push_str(" / ");
        full.push_str(&next);
    }
    if fits(&full) { full } else { actions }
}

impl WgpuCandidateRenderer {
    pub fn build_panel_scene(
        &self,
        snapshot: &Snapshot,
        chrome: &PanelChromeState,
        sentence_candidate_scroll: Option<(usize, Instant)>,
        next_token_candidate_scroll: Option<(usize, Instant)>,
        handwriting_candidate_scroll: Option<(usize, Instant)>,
        settings_option_text_scroll: Option<(InteractionKind, Instant)>,
    ) -> RenderScene {
        if chrome.compact_mode {
            return self.build_compact_scene(snapshot, chrome, false, false);
        }
        let ui = chrome.ui_language;
        let bottom_dock = chrome.effective_panel_layout() == PanelLayoutMode::BottomDock;
        let theme = PanelTheme::for_preset(chrome.active_theme());
        let page_bg = theme.page_bg;
        let shell = theme.shell;
        let shell_border = theme.shell_border;
        let surface = theme.surface;
        let surface_alt = theme.surface_alt;
        let accent = theme.accent;
        let surface_muted = theme.surface_muted;
        let accent_soft = theme.accent_soft;
        let accent_text = theme.accent_text;
        let text_primary = theme.text_primary;
        let text_secondary = theme.text_secondary;
        let text_muted = theme.text_muted;
        let keyboard_surface = theme.keyboard_surface;
        let keyboard_special_surface = theme.keyboard_special_surface;
        let keyboard_text = theme.keyboard_text;
        let keyboard_secondary_text = theme.keyboard_secondary_text;
        let border_dark = theme.border_dark;
        let soft_shadow = theme.soft_shadow;
        let surface_bright = [
            (surface[0] + (1.0 - surface[0]) * 0.04).min(1.0),
            (surface[1] + (1.0 - surface[1]) * 0.03).min(1.0),
            (surface[2] + (1.0 - surface[2]) * 0.01).min(1.0),
            1.0,
        ];
        let input_surface = keyboard_surface;
        let input_focus_surface = [
            (input_surface[0] + (1.0 - input_surface[0]) * 0.06).min(1.0),
            (input_surface[1] + (1.0 - input_surface[1]) * 0.06).min(1.0),
            (input_surface[2] + (1.0 - input_surface[2]) * 0.05).min(1.0),
            1.0,
        ];
        let voice_success_text = match chrome.active_theme() {
            ThemePreset::Suzaku | ThemePreset::Baihu | ThemePreset::Qinglong => {
                srgb_color(0x386747)
            }
            ThemePreset::Xuanwu => srgb_color(0xB0DEC9),
            ThemePreset::Daylight => [0.20, 0.44, 0.24, 1.0],
            ThemePreset::Solarized => [0.24, 0.44, 0.24, 1.0],
            ThemePreset::DeviceDark => [0.84, 0.96, 0.86, 1.0],
            ThemePreset::HighContrast => [0.62, 1.0, 0.60, 1.0],
        };
        let voice_error_text = match chrome.active_theme() {
            ThemePreset::Suzaku | ThemePreset::Baihu | ThemePreset::Qinglong => {
                srgb_color(0xA12F38)
            }
            ThemePreset::Xuanwu => srgb_color(0xFFB7C7),
            ThemePreset::Daylight => [0.86, 0.38, 0.38, 1.0],
            ThemePreset::Solarized => [0.77, 0.31, 0.31, 1.0],
            ThemePreset::DeviceDark => [1.0, 0.74, 0.74, 1.0],
            ThemePreset::HighContrast => [1.0, 0.52, 0.52, 1.0],
        };
        let voice_hint_fill = match chrome.active_theme() {
            ThemePreset::Suzaku => srgb_color(0xF6EDDF),
            ThemePreset::Baihu | ThemePreset::Qinglong | ThemePreset::Xuanwu => accent_soft,
            ThemePreset::Daylight => [0.92, 0.96, 1.0, 1.0],
            ThemePreset::Solarized => [0.95, 0.89, 0.73, 1.0],
            ThemePreset::DeviceDark => [0.27, 0.35, 0.48, 1.0],
            ThemePreset::HighContrast => [0.12, 0.17, 0.26, 1.0],
        };
        let voice_hint_border = match chrome.active_theme() {
            ThemePreset::Suzaku => srgb_color(0xC7A57A),
            ThemePreset::Baihu | ThemePreset::Qinglong | ThemePreset::Xuanwu => {
                chrome.active_theme().secondary_accent()
            }
            ThemePreset::Daylight => [0.53, 0.68, 0.86, 1.0],
            ThemePreset::Solarized => [0.66, 0.52, 0.30, 1.0],
            ThemePreset::DeviceDark => [0.54, 0.72, 0.96, 1.0],
            ThemePreset::HighContrast => [0.52, 0.84, 1.0, 1.0],
        };
        let voice_listening_fill = match chrome.active_theme() {
            ThemePreset::Suzaku | ThemePreset::Baihu | ThemePreset::Qinglong => {
                srgb_color(0xE5EEE2)
            }
            ThemePreset::Xuanwu => srgb_color(0x253E45),
            ThemePreset::Daylight => [0.84, 0.95, 0.87, 1.0],
            ThemePreset::Solarized => [0.81, 0.93, 0.74, 1.0],
            ThemePreset::DeviceDark => [0.23, 0.39, 0.28, 1.0],
            ThemePreset::HighContrast => [0.18, 0.48, 0.22, 1.0],
        };
        let voice_listening_border = match chrome.active_theme() {
            ThemePreset::Suzaku | ThemePreset::Baihu | ThemePreset::Qinglong => {
                srgb_color(0x719273)
            }
            ThemePreset::Xuanwu => srgb_color(0x76B8B1),
            ThemePreset::Daylight => [0.32, 0.62, 0.38, 1.0],
            ThemePreset::Solarized => [0.51, 0.73, 0.47, 1.0],
            ThemePreset::DeviceDark => [0.47, 0.80, 0.54, 1.0],
            ThemePreset::HighContrast => [0.38, 0.98, 0.55, 1.0],
        };
        let voice_visual_bar = match chrome.active_theme() {
            ThemePreset::Suzaku | ThemePreset::Baihu | ThemePreset::Qinglong => {
                srgb_color(0x628462)
            }
            ThemePreset::Xuanwu => srgb_color(0x9AD3CC),
            ThemePreset::Daylight => [0.36, 0.72, 0.43, 0.95],
            ThemePreset::Solarized => [0.36, 0.72, 0.43, 0.95],
            ThemePreset::DeviceDark => [0.58, 0.90, 0.64, 0.95],
            ThemePreset::HighContrast => [0.28, 1.0, 0.55, 0.95],
        };
        let hover_surface = [
            (surface[0] + (1.0 - surface[0]) * 0.02).min(1.0),
            (surface[1] + (1.0 - surface[1]) * 0.02).min(1.0),
            (surface[2] + (1.0 - surface[2]) * 0.02).min(1.0),
            1.0,
        ];
        let press_surface = [
            (surface[0] * 0.78 + accent[0] * 0.22),
            (surface[1] * 0.82 + accent[1] * 0.18),
            (surface[2] * 0.88 + accent[2] * 0.12),
            1.0,
        ];
        let hover_border = [
            (border_dark[0] * 0.34 + accent[0] * 0.66),
            (border_dark[1] * 0.34 + accent[1] * 0.66),
            (border_dark[2] * 0.34 + accent[2] * 0.66),
            1.0,
        ];
        // The window dimensions already include `window_scale`. Applying it again here made
        // controls and text grow quadratically, which squeezed the candidate stack out of view.
        let responsive_scale = (self.responsive_scale() * 1.12).clamp(0.9, 2.4);
        let label_px = chrome.text_scale.label_pixel_size() * responsive_scale;
        let tracking = match chrome.text_spacing {
            TextSpacing::Tight => -0.41,
            TextSpacing::Normal => -0.32,
            TextSpacing::Relaxed => 0.08,
        } * responsive_scale;
        let base_line_gap = match chrome.text_spacing {
            TextSpacing::Tight => 4.2,
            TextSpacing::Normal => 5.2,
            TextSpacing::Relaxed => 7.2,
        } * responsive_scale;
        let separator_divider = [
            (text_primary[0] * 0.84 + text_secondary[0] * 0.16),
            (text_primary[1] * 0.84 + text_secondary[1] * 0.16),
            (text_primary[2] * 0.84 + text_secondary[2] * 0.16),
            0.14,
        ];
        let compact_divider = [
            separator_divider[0],
            separator_divider[1],
            separator_divider[2],
            0.12,
        ];
        let panel_glass_divider = [
            separator_divider[0],
            separator_divider[1],
            separator_divider[2],
            if chrome.active_theme() == ThemePreset::DeviceDark {
                0.08
            } else if chrome.active_theme() == ThemePreset::HighContrast {
                0.18
            } else {
                0.16
            },
        ];
        let panel_glass_layer_alpha =
            |is_hovered: bool, is_focused: bool, is_pressed: bool| -> f32 {
                if chrome.active_theme().is_guardian() {
                    return 0.0;
                }
                let mut alpha = panel_glass_divider[3];
                if is_pressed {
                    alpha += 0.10;
                } else if is_focused {
                    alpha += 0.05;
                } else if is_hovered {
                    alpha += 0.03;
                }
                alpha.min(0.52)
            };
        let panel_glass_layer_color =
            |is_hovered: bool, is_focused: bool, is_pressed: bool| -> [f32; 4] {
                [
                    panel_glass_divider[0],
                    panel_glass_divider[1],
                    panel_glass_divider[2],
                    panel_glass_layer_alpha(is_hovered, is_focused, is_pressed),
                ]
            };
        let focus_ring_inner = if chrome.active_theme().is_guardian() {
            [accent_soft[0], accent_soft[1], accent_soft[2], 0.12]
        } else if chrome.active_theme() == ThemePreset::HighContrast {
            [0.78, 0.98, 1.0, 0.30]
        } else {
            [0.72, 0.93, 1.0, 0.18]
        };
        let focus_ring_outer = if chrome.active_theme().is_guardian() {
            [accent[0], accent[1], accent[2], 0.035]
        } else if chrome.active_theme() == ThemePreset::HighContrast {
            [0.20, 0.62, 1.0, 0.24]
        } else if chrome.active_theme() == ThemePreset::DeviceDark {
            [0.23, 0.74, 1.0, 0.12]
        } else {
            [0.37, 0.70, 1.0, 0.12]
        };
        let focus_strip = if chrome.active_theme().is_guardian() {
            let secondary = chrome.active_theme().secondary_accent();
            [secondary[0], secondary[1], secondary[2], 0.32]
        } else if chrome.active_theme() == ThemePreset::HighContrast {
            [0.72, 1.0, 1.0, 0.23]
        } else if chrome.active_theme() == ThemePreset::DeviceDark {
            [0.24, 0.34, 0.54, 0.18]
        } else {
            [1.0, 1.0, 1.0, 0.30]
        };
        let panel_shell_radius = 12.0 * responsive_scale;
        let panel_input_radius = 10.8 * responsive_scale;
        let panel_focus_ring_radius = 10.2 * responsive_scale;
        let panel_focus_edge_radius = 10.6 * responsive_scale;
        let panel_tool_button_radius = 8.8 * responsive_scale;
        let panel_tool_panel_radius = 11.4 * responsive_scale;
        let ui_tracking = tracking * 0.16 - 0.02 * responsive_scale;
        let heading_tracking = tracking * 0.10 - 0.01 * responsive_scale;
        let labels = &chrome.sentence_candidates;
        let indices = &chrome.sentence_candidate_source_indices;
        let visible_sentence_candidates: Vec<(usize, String)> = if chrome.input_modes_expanded
            && chrome.active_input_mode == InputMode::Translation
        {
            Vec::new()
        } else if let Some(page) = chrome.native_candidate_page {
            // Never infer native indices from display slots on a partial refresh.
            if page.matches_rows(indices, labels.len()) {
                indices
                    .iter()
                    .copied()
                    .zip(labels.iter().cloned())
                    .collect()
            } else {
                Vec::new()
            }
        } else {
            labels
                .iter()
                .take(4)
                .enumerate()
                .map(|(slot, label)| (indices.get(slot).copied().unwrap_or(slot), label.clone()))
                .collect()
        };
        let hero_cards_enabled = chrome.native_candidate_page.is_none()
            && !bottom_dock
            && self.scene_width < 1360.0
            && chrome.preview_style == PreviewStyle::Compact;
        let metrics = PanelSceneMetrics::new(
            self.scene_width,
            self.scene_height,
            responsive_scale,
            chrome,
            visible_sentence_candidates.len(),
            hero_cards_enabled,
        );
        let narrow_layout_scale = if metrics.panel_width < 680.0 {
            0.90
        } else if metrics.panel_width < 760.0 {
            0.96
        } else {
            1.0
        };
        let input_value_px = metrics.input_value_px;
        let label_px = label_px * narrow_layout_scale;
        let base_line_gap = (base_line_gap
            * if narrow_layout_scale < 1.0 {
                0.88_f32
            } else {
                1.0_f32
            })
        .max(3.0_f32);
        let title_px = (label_px * 1.24_f32).max(2.35_f32 * responsive_scale);
        let helper_px = (label_px * 1.02_f32).max(2.0_f32 * responsive_scale);
        let chip_px = (label_px * 1.08_f32).max(2.05_f32 * responsive_scale);
        let micro_px = (label_px * 0.82_f32).max(1.70_f32 * responsive_scale);
        let badge_meta_px = (micro_px * 0.92_f32).max(1.65_f32 * responsive_scale);
        let hero_px = input_value_px * 1.10;
        let panel_width = metrics.panel_width;
        let panel_x = metrics.panel_x;
        let panel_y = metrics.panel_y;
        let input_box_y = panel_y;
        let candidate_section_h = (metrics.panel_height
            - metrics.input_box_h
            - metrics.tools_header_h
            - metrics.tools_content_h
            - metrics.section_gap * 2.0)
            .max(0.0);
        // Docked input keeps choices nearest the application and the keyboard
        // nearest the bottom edge. Folding the drawer never folds its choices.
        let tools_y = input_box_y
            + metrics.input_box_h
            + metrics.section_gap
            + if bottom_dock {
                candidate_section_h + metrics.section_gap
            } else {
                0.0
            };
        let suggestions_y = if bottom_dock {
            input_box_y + metrics.input_box_h + metrics.section_gap
        } else {
            tools_y + metrics.tools_header_h + metrics.tools_content_h + metrics.section_gap
        };
        let settings_panel_h = if chrome.settings_open {
            let max_allowed_settings = (self.scene_height - panel_y - metrics.panel_height)
                .max(0.0)
                .min(380.0 * responsive_scale);
            if max_allowed_settings <= 0.0 {
                0.0
            } else {
                let min_settings_height = 280.0 * responsive_scale;
                let preferred_settings_height = (metrics.panel_height * 1.4)
                    .clamp(min_settings_height, 380.0 * responsive_scale);
                preferred_settings_height
                    .clamp(min_settings_height, 380.0 * responsive_scale)
                    .min(max_allowed_settings)
            }
        } else {
            0.0
        };
        let panel_height = if chrome.settings_open {
            (metrics.panel_height + settings_panel_h).min(self.scene_height - panel_y)
        } else {
            metrics.panel_height
        };
        let candidate_area_bottom = if bottom_dock {
            tools_y - metrics.section_gap
        } else if chrome.settings_open {
            panel_y + metrics.panel_height
        } else {
            panel_y + panel_height
        };
        let mut quads = Vec::with_capacity(snapshot.candidate_labels.len() + 6);
        let mut text_quads = Vec::new();
        let mut atlas_glyphs = Vec::new();
        let mut text_sections = Vec::new();
        let mut hit_targets = Vec::with_capacity(snapshot.candidate_labels.len());
        let mut interactive_targets = Vec::new();
        let mut settings_focus_targets = Vec::new();
        let mut sentence_candidate_truncated = Vec::new();
        let mut next_token_candidate_truncated = Vec::new();
        let mut handwriting_candidate_truncated = Vec::new();
        let mut settings_option_truncated = Vec::new();
        let interaction_state = |kind: InteractionKind| {
            (
                chrome.hovered_interaction == Some(kind),
                chrome.pressed_interaction == Some(kind),
            )
        };
        let animated_rect = |rect: [f32; 4], hovered: bool, pressed: bool| {
            if pressed {
                [rect[0], rect[1] + 1.1 * responsive_scale, rect[2], rect[3]]
            } else if hovered {
                [rect[0], rect[1] - 1.1 * responsive_scale, rect[2], rect[3]]
            } else {
                rect
            }
        };
        let animated_shadow = |shadow: [f32; 4], hovered: bool, pressed: bool| {
            let mut next = shadow;
            next[3] *= if pressed {
                0.72
            } else if hovered {
                1.12
            } else {
                1.0
            };
            next
        };
        let interaction_hit_rect = |rect: [f32; 4]| {
            self.interaction_hit_rect(
                rect,
                responsive_scale,
                chrome.pointer_target_slop_tenths,
                0.9,
                [1.0, 1.0],
                true,
            )
        };
        // Share gutters symmetrically. Do not let a later control take hits
        // inside a visible neighbouring key, chip or candidate.
        let cell_target = |rect: [f32; 4], gap_x: f32, gap_y: f32| {
            let expanded = interaction_hit_rect(rect);
            let dx = (expanded[2] - rect[2]).clamp(0.0, gap_x * 0.9);
            let dy = (expanded[3] - rect[3]).clamp(0.0, gap_y * 0.9);
            [
                rect[0] - dx * 0.5,
                rect[1] - dy * 0.5,
                rect[2] + dx,
                rect[3] + dy,
            ]
        };
        // No full-screen background here to keep panel bounds-based layout tests stable.
        // Candidate scenes are rendered on top of the host surface directly.
        if !chrome.hide_system_titlebar && self.scene_height > 0.0 && self.scene_width > 0.0 {
            let bg_left = (panel_x - 1.6 * responsive_scale).max(0.0);
            let bg_width = panel_width + 3.2 * responsive_scale;
            quads.push(CandidateQuad {
                shape: Default::default(),
                clip_rect: None,
                rect: [
                    bg_left,
                    panel_y - 2.0 * responsive_scale,
                    bg_width,
                    panel_height + 4.0 * responsive_scale,
                ],
                color: page_bg,
            });
        }
        let panel_shell_y = (panel_y - 2.0 * responsive_scale).max(0.0);
        let panel_shell_h = (panel_height + 4.2 * responsive_scale)
            .min((self.scene_height - panel_shell_y).max(1.0));
        // Keep content/hit geometry fixed; center only the exterior shell around it.
        let shell_left = (panel_x
            - if chrome.hide_system_titlebar {
                4.0 * responsive_scale
            } else {
                0.0
            })
        .max(0.0);
        let (seed_input_hovered, seed_input_pressed) =
            interaction_state(InteractionKind::SeedInput);
        append_soft_card_quads(
            &mut quads,
            [
                shell_left,
                panel_shell_y,
                panel_width + 8.0 * responsive_scale,
                panel_shell_h,
            ],
            shell,
            shell_border,
            soft_shadow,
            page_bg,
            panel_shell_radius,
        );
        append_rounded_rect_quads(
            &mut quads,
            [
                shell_left + 1.5 * responsive_scale,
                panel_shell_y + 1.1 * responsive_scale,
                (panel_width + 8.0 * responsive_scale) - 3.0 * responsive_scale,
                2.2 * responsive_scale,
            ],
            panel_glass_layer_color(seed_input_hovered, chrome.input_focused, seed_input_pressed),
            panel_shell_radius * 0.45,
        );
        if panel_height > 2.0 * responsive_scale {
            quads.push(CandidateQuad {
                shape: Default::default(),
                clip_rect: None,
                rect: [
                    panel_x + 3.2 * responsive_scale,
                    panel_shell_y + 3.2 * responsive_scale,
                    panel_width - 6.4 * responsive_scale,
                    1.2 * responsive_scale,
                ],
                color: panel_glass_layer_color(
                    seed_input_hovered,
                    chrome.input_focused,
                    seed_input_pressed,
                ),
            });
        }
        append_soft_card_quads(
            &mut quads,
            [panel_x, input_box_y, panel_width, metrics.input_box_h],
            if chrome.input_focused {
                input_focus_surface
            } else {
                input_surface
            },
            if chrome.input_focused {
                accent_soft
            } else {
                border_dark
            },
            soft_shadow,
            shell,
            panel_input_radius,
        );
        if chrome.input_focused {
            append_rounded_rect_quads(
                &mut quads,
                [
                    panel_x + 2.0 * responsive_scale,
                    input_box_y + 2.0 * responsive_scale,
                    panel_width - 4.0 * responsive_scale,
                    metrics.input_box_h - 4.0 * responsive_scale,
                ],
                focus_ring_inner,
                panel_focus_ring_radius,
            );
        }
        if chrome.input_focused {
            append_rounded_rect_quads(
                &mut quads,
                [
                    panel_x - 0.4 * responsive_scale,
                    input_box_y - 0.4 * responsive_scale,
                    panel_width + 0.8 * responsive_scale,
                    metrics.input_box_h + 0.8 * responsive_scale,
                ],
                focus_ring_outer,
                panel_focus_edge_radius,
            );
            quads.push(CandidateQuad {
                shape: Default::default(),
                clip_rect: None,
                rect: [
                    panel_x + 10.0 * responsive_scale,
                    input_box_y + metrics.input_box_h - 5.0 * responsive_scale,
                    panel_width - 24.0 * responsive_scale,
                    1.9 * responsive_scale,
                ],
                color: focus_strip,
            });
        }
        interactive_targets.push(InteractiveTarget {
            kind: InteractionKind::SeedInput,
            // The text row stays editable across its full width. The label and
            // unused header space above it act as a broad window drag area.
            rect: [
                panel_x,
                input_box_y + 28.0 * responsive_scale,
                panel_width,
                (metrics.input_box_h - 28.0 * responsive_scale).max(1.0),
            ],
        });

        let input_viewport = [
            panel_x + 16.0 * responsive_scale,
            input_box_y + 29.0 * responsive_scale,
            (panel_width - 32.0 * responsive_scale).max(0.0),
            input_value_px * 7.0,
        ];
        let (input_layout, input_caret) = layout_input_line(
            &TextBlock {
                text: if chrome.seed_text.is_empty() {
                    if matches!(chrome.quick_start, Some(QuickStart::Type(_))) {
                        let prompt = ui.tr("Tap h, e, l on the keyboard below");
                        if measure_text_prefix_width(
                            prompt,
                            usize::MAX,
                            input_value_px,
                            heading_tracking,
                        ) <= input_viewport[2]
                        {
                            prompt
                        } else {
                            ui.tr("Try hel")
                        }
                    } else {
                        ui.tr("Type a seed word or phrase")
                    }
                    .to_string()
                } else {
                    chrome.display_text()
                },
                origin: [input_viewport[0], input_viewport[1]],
                max_width: input_viewport[2],
                pixel_size: input_value_px,
                letter_spacing: heading_tracking,
                line_gap: 0.0,
                max_lines: 1,
                color: if chrome.seed_text.is_empty() {
                    text_muted
                } else {
                    text_primary
                },
                align: TextAlign::Left,
                role: TextRole::InputValue,
            },
            input_viewport,
            if chrome.seed_text.is_empty() {
                0
            } else {
                chrome.caret_index
            },
            2.0 * responsive_scale,
        );
        // Keep the standalone title in one place across prediction updates.
        // Narrow panels give the full title area to the text.
        let draft_header = chrome.quick_start.is_some()
            && chrome.native_candidate_page.is_none()
            && chrome.input_modes_expanded;
        let mut title_rect = [
            panel_x + 16.0 * responsive_scale,
            input_box_y + 6.0 * responsive_scale,
            (panel_width - 244.0 * responsive_scale).max(0.0),
            20.0 * responsive_scale,
        ];
        if draft_header
            && chrome.active_theme().is_guardian()
            && panel_width >= 520.0 * responsive_scale
        {
            let size = 22.0 * responsive_scale;
            quads.extend(theme_badge_quads(
                chrome.active_theme(),
                [title_rect[0], title_rect[1] - responsive_scale, size, size],
                false,
                false,
            ));
            title_rect[0] += size + 7.0 * responsive_scale;
            title_rect[2] -= size + 7.0 * responsive_scale;
        }
        let title_padding = [0.0, responsive_scale];
        // Match layout_in_rect's height cap. A Large setting often reaches it,
        // so using the requested size would discard useful words too early.
        let header_px = title_px.min((title_rect[3] - 2.0 * title_padding[1]) / 7.0);
        let title_fits = |text: &str| {
            measure_text_prefix_width(text, usize::MAX, header_px, heading_tracking)
                <= title_rect[2]
        };
        let intro_title = || {
            let (long, short) = match chrome.quick_start? {
                QuickStart::Pick { word: "hello", .. } => {
                    ("Tap hello in Word suggestions", "Tap highlighted hello")
                }
                QuickStart::Pick { .. } => {
                    ("Tap world in Word suggestions", "Tap highlighted world")
                }
                QuickStart::Done => ("Your first draft is ready", "hello world"),
                QuickStart::Type(_) if !chrome.seed_text.is_empty() => ("Try hel", "hel"),
                _ if chrome.registration_needed && chrome.seed_text.is_empty() => {
                    ("Set up Suzaku for IBus in Quick start.", "IBus setup")
                }
                _ => return None,
            };
            [ui.tr(long), ui.tr(short)]
                .into_iter()
                .find(|text| title_fits(text))
                .map(str::to_owned)
        };
        let title = if let Some(notice) = &chrome.prediction_notice {
            notice.title(ui, title_fits)
        } else if draft_header {
            let prompt = intro_title().unwrap_or_else(|| ui.tr("Draft").to_owned());
            let branded = format!("Suzaku · {prompt}");
            if title_fits(&branded) {
                branded
            } else {
                prompt
            }
        } else {
            ui.tr(match chrome.active_theme() {
                ThemePreset::Suzaku => "Suzaku · Input",
                ThemePreset::Baihu => "Baihu · Input",
                ThemePreset::Qinglong => "Qinglong · Input",
                ThemePreset::Xuanwu => "Xuanwu · Input",
                _ => "Seed input",
            })
            .to_owned()
        };
        let header_layouts = vec![
            TextBlock {
                text: title,
                origin: [title_rect[0], title_rect[1]],
                max_width: title_rect[2],
                pixel_size: header_px,
                letter_spacing: heading_tracking,
                line_gap: base_line_gap,
                max_lines: 1,
                color: accent_text,
                align: TextAlign::Left,
                role: TextRole::InputLabel,
            }
            .layout_in_rect(title_rect, title_padding),
            input_layout,
        ];
        for layout in &header_layouts {
            text_quads.extend(layout.quads.iter().copied());
            atlas_glyphs.extend(layout.atlas_glyphs.iter().cloned());
        }
        text_sections.push(TextSection {
            role: TextRole::InputLabel,
            layouts: header_layouts,
        });
        if chrome.input_focused {
            quads.push(CandidateQuad {
                shape: Default::default(),
                clip_rect: Some(input_viewport),
                rect: input_caret,
                color: accent,
            });
        }

        let close_button_rect = [
            panel_x + panel_width - 39.0 * responsive_scale,
            input_box_y + 0.5 * responsive_scale,
            27.0 * responsive_scale,
            27.0 * responsive_scale,
        ];
        let compact_button_rect = [
            close_button_rect[0] - 34.0 * responsive_scale,
            close_button_rect[1],
            close_button_rect[2],
            close_button_rect[3],
        ];
        let scale_button_size = 27.0 * responsive_scale;
        let scale_button_spacing = 7.0 * responsive_scale;
        // Respect the user's hit slop without overlapping adjacent controls or the text row.
        let header_hit_rect = |rect: [f32; 4]| {
            intersect_rect(
                interaction_hit_rect(rect),
                [
                    rect[0] - 3.0 * responsive_scale,
                    input_box_y,
                    rect[2] + 6.0 * responsive_scale,
                    28.0 * responsive_scale,
                ],
            )
        };
        // Four digits (for example `100%`) need more room with the runtime system-font atlas.
        let scale_label_width = 46.0 * responsive_scale;
        let scale_plus_rect = [
            compact_button_rect[0] - scale_button_spacing - scale_button_size,
            compact_button_rect[1],
            scale_button_size,
            scale_button_size,
        ];
        let scale_reset_rect = [
            scale_plus_rect[0] - scale_button_spacing - scale_button_size,
            compact_button_rect[1],
            scale_button_size,
            scale_button_size,
        ];
        let scale_minus_rect = [
            scale_reset_rect[0] - scale_button_spacing - scale_button_size,
            compact_button_rect[1],
            scale_button_size,
            scale_button_size,
        ];
        // A drag starts on the percentage itself. The three buttons remain
        // independent, including when one is disabled at a scale limit.
        let scale_text_x = scale_minus_rect[0] - scale_label_width - 7.0 * responsive_scale;
        let scale_drag_rect = [
            scale_text_x,
            compact_button_rect[1],
            scale_label_width,
            scale_button_size,
        ];
        let window_drag_rect = [
            panel_x + panel_width * 0.5 - 34.0 * responsive_scale,
            input_box_y + 1.8 * responsive_scale,
            68.0 * responsive_scale,
            10.0 * responsive_scale,
        ];
        if window_drag_rect[0] + window_drag_rect[2] < scale_text_x - 3.0 * responsive_scale {
            let (hovered, pressed) = interaction_state(InteractionKind::DragWindow);
            append_rounded_rect_quads(
                &mut quads,
                [
                    window_drag_rect[0] + 20.0 * responsive_scale,
                    window_drag_rect[1] + 1.5 * responsive_scale,
                    window_drag_rect[2] - 40.0 * responsive_scale,
                    2.4 * responsive_scale,
                ],
                if pressed {
                    accent
                } else if hovered {
                    text_secondary
                } else {
                    text_muted
                },
                1.2 * responsive_scale,
            );
            interactive_targets.push(InteractiveTarget {
                kind: InteractionKind::DragWindow,
                rect: window_drag_rect,
            });
        }
        // Keep the percentage and scale controls together. Only enabled
        // actions get a hit target; all other header space remains draggable.
        if scale_text_x >= panel_x {
            quads.push(CandidateQuad::rounded(
                [
                    scale_text_x,
                    scale_drag_rect[1],
                    scale_plus_rect[0] + scale_button_size - scale_text_x,
                    scale_button_size,
                ],
                surface_alt,
                panel_tool_button_radius,
            ));
        }
        let mut scale_labels = Vec::with_capacity(3);
        for (kind, rect, enabled) in [
            (
                InteractionKind::DragWindowScale,
                scale_drag_rect,
                scale_text_x >= panel_x,
            ),
            (
                InteractionKind::DecreaseWindowScale,
                scale_minus_rect,
                chrome.can_decrease_window_scale(),
            ),
            (
                InteractionKind::ResetWindowScale,
                scale_reset_rect,
                chrome.can_reset_window_scale(),
            ),
            (
                InteractionKind::IncreaseWindowScale,
                scale_plus_rect,
                chrome.can_increase_window_scale(),
            ),
            (
                InteractionKind::ToggleCompactMode,
                compact_button_rect,
                true,
            ),
            (InteractionKind::ClosePanel, close_button_rect, true),
        ] {
            if !enabled && kind == InteractionKind::DragWindowScale {
                continue;
            }
            if enabled {
                interactive_targets.push(InteractiveTarget {
                    kind,
                    rect: header_hit_rect(rect),
                });
            }
            let (hovered, pressed) = interaction_state(kind);
            let active = enabled && (hovered || pressed);
            if active {
                quads.push(CandidateQuad::rounded(
                    rect,
                    if pressed { press_surface } else { accent_soft },
                    panel_tool_button_radius,
                ));
            }
            let ink = if !enabled {
                text_muted
            } else if active || kind == InteractionKind::ResetWindowScale {
                accent_text
            } else {
                text_primary
            };
            let text = match kind {
                InteractionKind::ToggleCompactMode => {
                    append_chevron_icon_quads(&mut quads, rect, ink, false);
                    continue;
                }
                InteractionKind::ClosePanel => {
                    append_close_icon_quads(&mut quads, rect, ink);
                    continue;
                }
                InteractionKind::ResetWindowScale => {
                    let pad = 3.0 * responsive_scale;
                    append_refresh_icon_quads(
                        &mut quads,
                        [
                            rect[0] + pad,
                            rect[1] + pad,
                            rect[2] - 2.0 * pad,
                            rect[3] - 2.0 * pad,
                        ],
                        ink,
                    );
                    continue;
                }
                InteractionKind::DecreaseWindowScale => "-".into(),
                InteractionKind::IncreaseWindowScale => "+".into(),
                InteractionKind::DragWindowScale => format!(
                    "{}%",
                    (chrome.window_scale * 100.0).round().clamp(1.0, 999.0) as i32
                ),
                _ => unreachable!("only header controls are drawn here"),
            };
            let label = TextBlock {
                text,
                origin: [0.0; 2],
                max_width: rect[2],
                pixel_size: if kind == InteractionKind::DragWindowScale {
                    micro_px.min((scale_label_width - 4.0 * responsive_scale) / (4.0 * 4.65))
                } else {
                    2.55 * responsive_scale
                },
                letter_spacing: ui_tracking,
                line_gap: 0.0,
                max_lines: 1,
                color: ink,
                align: TextAlign::Center,
                role: TextRole::ToolButton,
            }
            .layout_in_rect(rect, [2.0 * responsive_scale; 2]);
            text_quads.extend(label.quads.iter().copied());
            atlas_glyphs.extend(label.atlas_glyphs.iter().cloned());
            scale_labels.push(label);
        }
        text_sections.push(TextSection {
            role: TextRole::ToolButton,
            layouts: scale_labels,
        });

        // The tab bar and its active tool form a single surface. The body
        // keeps its own clip boundary even during a compositor resize.
        let tools_panel_rect = [
            panel_x,
            tools_y + metrics.tools_header_h + 1.2 * responsive_scale,
            panel_width,
            metrics.tools_content_h,
        ];
        let show_expanded_tool_panel =
            chrome.input_modes_expanded && metrics.tools_content_h >= 40.0 * responsive_scale;
        let group_height = if show_expanded_tool_panel {
            metrics.tools_header_h + metrics.tools_content_h
        } else {
            metrics.tools_header_h
        };
        quads.push(CandidateQuad::rounded(
            [panel_x, tools_y, panel_width, group_height],
            surface_alt,
            panel_tool_panel_radius,
        ));
        let toolbar = toolbar::Toolbar::build(chrome, &theme, &metrics, tools_y, responsive_scale);
        quads.extend(toolbar.quads);
        interactive_targets.extend(toolbar.targets);
        for label in &toolbar.labels {
            text_quads.extend(label.quads.iter().copied());
            atlas_glyphs.extend(label.atlas_glyphs.iter().cloned());
        }
        if !toolbar.labels.is_empty() {
            text_sections.push(TextSection {
                role: TextRole::ToolButton,
                layouts: toolbar.labels,
            });
        }
        if show_expanded_tool_panel {
            quads.push(CandidateQuad {
                rect: [
                    panel_x + 10.0 * responsive_scale,
                    tools_y + metrics.tools_header_h,
                    panel_width - 20.0 * responsive_scale,
                    responsive_scale,
                ],
                color: compact_divider,
                ..Default::default()
            });
            let drawer_rect = [
                tools_panel_rect[0] + 6.0 * responsive_scale,
                tools_panel_rect[1] + 3.2 * responsive_scale,
                tools_panel_rect[2] - 12.0 * responsive_scale,
                tools_panel_rect[3] - 6.4 * responsive_scale,
            ];
            let tool_quads_start = quads.len();
            let tool_text_start = text_quads.len();
            let tool_glyphs_start = atlas_glyphs.len();
            let tool_sections_start = text_sections.len();
            let tool_targets_start = interactive_targets.len();
            match chrome.active_input_mode {
                InputMode::VirtualKeyboard => {
                    include!("panel_scene_keyboard_body_block.rs");
                }
                InputMode::Dictation => {
                    include!("panel_scene_voice_body_block.rs");
                }
                InputMode::Handwriting => {
                    let handwriting_candidate_scroll = handwriting_candidate_scroll.as_ref();
                    let handwriting_candidate_truncated = &mut handwriting_candidate_truncated;
                    include!("panel_scene_handwriting_body_block.rs");
                }
                InputMode::Translation => {
                    let tool = super::translation_scene::build_translation_tool(
                        chrome,
                        drawer_rect,
                        responsive_scale,
                    );
                    quads.extend(tool.quads);
                    text_quads.extend(tool.text_quads);
                    atlas_glyphs.extend(tool.atlas_glyphs);
                    text_sections.extend(tool.text_sections);
                    interactive_targets.extend(tool.interactive_targets);
                }
            }
            if chrome.active_input_mode != InputMode::Translation {
                // The compositor can keep the old, short size during a language
                // switch or resize. Keep readable text and clip only the tool's
                // viewport, including its clickable area; never spill into the
                // candidates below. Translation already owns this same boundary.
                let viewport =
                    intersect_rect(drawer_rect, [0.0, 0.0, self.scene_width, self.scene_height]);
                let clip = |existing: Option<[f32; 4]>| {
                    Some(existing.map_or(viewport, |rect| intersect_rect(rect, viewport)))
                };
                let bound = |rect: [f32; 4]| {
                    if rect[0] >= viewport[0]
                        && rect[1] >= viewport[1]
                        && rect[0] + rect[2] <= viewport[0] + viewport[2]
                        && rect[1] + rect[3] <= viewport[1] + viewport[3]
                    {
                        // Keep fully visible geometry byte-for-byte stable:
                        // subtracting absolute endpoints introduces rounding
                        // changes when paging moves the same keyboard vertically.
                        rect
                    } else {
                        intersect_rect(rect, viewport)
                    }
                };
                for quad in quads[tool_quads_start..]
                    .iter_mut()
                    .chain(&mut text_quads[tool_text_start..])
                {
                    quad.clip_rect = clip(quad.clip_rect);
                }
                for glyph in &mut atlas_glyphs[tool_glyphs_start..] {
                    glyph.clip_rect = clip(glyph.clip_rect);
                }
                for layout in text_sections[tool_sections_start..]
                    .iter_mut()
                    .flat_map(|section| &mut section.layouts)
                {
                    let bounded = bound(layout.bounds);
                    layout.truncated |= bounded != layout.bounds;
                    layout.bounds = bounded;
                    for quad in &mut layout.quads {
                        quad.clip_rect = clip(quad.clip_rect);
                    }
                    for glyph in &mut layout.atlas_glyphs {
                        glyph.clip_rect = clip(glyph.clip_rect);
                    }
                }
                let mut index = 0;
                interactive_targets.retain_mut(|target| {
                    let is_tool = index >= tool_targets_start;
                    index += 1;
                    if is_tool {
                        target.rect = bound(target.rect);
                    }
                    !is_tool || (target.rect[2] > 0.0 && target.rect[3] > 0.0)
                });
            }
        }

        let settings_y = panel_y + metrics.panel_height;
        let settings_scroll_metadata: Option<SettingsScrollMetadata>;
        let settings_option_text_scroll = settings_option_text_scroll.as_ref();
        include!("panel_scene_settings_block.rs");

        let scene = {
            let next_token_candidate_scroll = next_token_candidate_scroll.as_ref();
            let _handwriting_candidate_scroll = handwriting_candidate_scroll.as_ref();
            let sentence_candidate_truncated = &mut sentence_candidate_truncated;
            let next_token_candidate_truncated = &mut next_token_candidate_truncated;
            let handwriting_candidate_truncated = &mut handwriting_candidate_truncated;
            let settings_option_truncated = &mut settings_option_truncated;
            let sentence_candidate_scroll = sentence_candidate_scroll.as_ref();
            include!("panel_scene_candidates_block.rs")
        };

        scene.with_window_drag_background(self.scene_width, self.scene_height)
    }
}
