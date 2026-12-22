{
    let actual_chip_section_h = (candidate_area_bottom - suggestions_y - 4.0 * responsive_scale)
        .max(0.0)
        .min(metrics.chip_section_h);
    let sentence_y = suggestions_y + actual_chip_section_h + metrics.sentence_section_gap;

    let panel_right = panel_x + panel_width;
    let candidate_columns = metrics.candidate_columns;
    let candidate_gap_x = if collapsed_daily_mode {
        4.8 * responsive_scale
    } else {
        7.0 * responsive_scale
    };
    let candidate_count = visible_sentence_candidates.len();
    let has_hero_card =
        !collapsed_daily_mode && hero_cards_enabled && !visible_sentence_candidates.is_empty();
    let alternate_count = candidate_count.saturating_sub(has_hero_card as usize);
    // Give longer Latin phrases a larger first slot only when all other
    // slots still have room for their shortcut and some readable text.
    let (collapsed_primary_w, candidate_card_w) = if collapsed_daily_mode {
        let trailing = candidate_count.saturating_sub(1) as f32;
        let usable_width = (panel_width - candidate_gap_x * trailing).max(0.0);
        let equal = usable_width / candidate_count.max(1) as f32;
        let wide_text = visible_sentence_candidates.iter().any(|(_, label)| {
            label
                .chars()
                .any(|ch| unicode_width::UnicodeWidthChar::width(ch) == Some(2))
        });
        let words = visible_sentence_candidates
            .iter()
            .all(|(_, label)| label.split_whitespace().count() == 1 && label.chars().count() <= 24);
        // Long drafts already have an editor above the cards. Reserve the
        // same room for alternatives before and after predictions arrive.
        let long_draft = snapshot.seed_text.chars()
            .nth(crate::ime::presentation::PREVIEW_CHARS).is_some();
        if trailing == 0.0 || wide_text || words || long_draft {
            (equal, equal)
        } else {
            let minimum = 38.0 * responsive_scale + chip_px * 4.65 * 6.0;
            let primary = (panel_width * 0.68)
                .min(usable_width - minimum * trailing)
                .max(equal);
            (primary, (usable_width - primary) / trailing)
        }
    } else {
        let width = (panel_width - candidate_gap_x * (candidate_columns.saturating_sub(1) as f32))
            / candidate_columns.max(1) as f32;
        (0.0, width)
    };
    let hero_card_height = metrics.hero_item_height;
    let hero_row_offset = if has_hero_card {
        hero_card_height + metrics.item_gap
    } else {
        0.0
    };
    for (display_index, (source_index, label)) in visible_sentence_candidates.iter().enumerate() {
        let is_hero = !collapsed_daily_mode && hero_cards_enabled && display_index == 0;
        let literal_english = snapshot.active_language == "en" && label == &snapshot.seed_text;
        let style_key = if literal_english {
            "Typed"
        } else {
            crate::panel_support::sentence_candidate_style_label(label, is_hero)
        };
        // This describes the candidate; the candidate text itself is never localized.
        let style_label = ui.tr(style_key);
        let (x, y, mut card_width, card_height) = if is_hero {
            (panel_x, sentence_y, panel_width, hero_card_height)
        } else if collapsed_daily_mode {
            let trailing_index = display_index.saturating_sub(1);
            (
                if display_index == 0 {
                    panel_x
                } else {
                    panel_x
                        + collapsed_primary_w
                        + candidate_gap_x
                        + trailing_index as f32 * (candidate_card_w + candidate_gap_x)
                },
                sentence_y,
                if display_index == 0 {
                    collapsed_primary_w
                } else {
                    candidate_card_w
                },
                33.0 * responsive_scale,
            )
        } else {
            let alternate_index = display_index.saturating_sub(has_hero_card as usize);
            let column = alternate_index % candidate_columns;
            let row = alternate_index / candidate_columns;
            let is_last_single_card = candidate_columns > 1
                && alternate_count % candidate_columns == 1
                && alternate_index + 1 == alternate_count;
            (
                panel_x + column as f32 * (candidate_card_w + candidate_gap_x),
                sentence_y
                    + hero_row_offset
                    + row as f32 * (metrics.item_height + metrics.item_gap),
                if is_last_single_card {
                    panel_width
                } else {
                    candidate_card_w
                },
                metrics.item_height,
            )
        };
        if x + card_width > panel_right {
            card_width = (panel_right - x).max(0.0);
        }
        if card_width <= 0.0 {
            continue;
        }
        if y + card_height > candidate_area_bottom + 0.01 {
            break;
        }
        let selected = *source_index == snapshot.selected_index;
        let kind = InteractionKind::Candidate(*source_index);
        let (hovered, pressed) = interaction_state(kind);
        let card = [x, y, card_width, card_height];
        let visual_rect = animated_rect(card, hovered, pressed);
        // A literal is a commit option, not a second editor. Keep the selection
        // edge, but let the next editable word carry the strongest emphasis.
        let quiet = !collapsed_daily_mode
            && (literal_english || matches!(chrome.quick_start, Some(QuickStart::Pick { .. })));
        append_soft_card_quads(
            &mut quads,
            visual_rect,
            if pressed {
                press_surface
            } else if (hovered && !collapsed_daily_mode) || (selected && !quiet) {
                accent_soft
            } else if is_hero {
                surface_bright
            } else if hovered {
                hover_surface
            } else if collapsed_daily_mode {
                surface_alt
            } else if snapshot.degraded {
                surface_muted
            } else {
                surface
            },
            if pressed || selected || (is_hero && !quiet) {
                accent
            } else if hovered {
                hover_border
            } else {
                border_dark
            },
            animated_shadow(soft_shadow, hovered, pressed),
            surface,
            (10.2 * responsive_scale).max(6.0),
        );
        if chrome.active_theme().is_guardian() && selected {
            append_rounded_rect_quads(
                &mut quads,
                [
                    visual_rect[0] + 3.0 * responsive_scale,
                    visual_rect[1] + 8.0 * responsive_scale,
                    2.0 * responsive_scale,
                    (visual_rect[3] - 16.0 * responsive_scale).max(0.0),
                ],
                accent,
                responsive_scale,
            );
        }
        if is_hero {
            append_rounded_rect_quads(
                &mut quads,
                [
                    visual_rect[0] + 4.0 * responsive_scale,
                    visual_rect[1] + 4.0 * responsive_scale,
                    visual_rect[2] - 8.0 * responsive_scale,
                    visual_rect[3] - 8.0 * responsive_scale,
                ],
                panel_glass_layer_color(hovered, chrome.input_focused, pressed),
                9.8 * responsive_scale,
            );
        }
        hit_targets.push(HitTarget {
            index: *source_index,
            rect: card,
        });
        interactive_targets.push(InteractiveTarget {
            kind,
            rect: cell_target(card, candidate_gap_x, metrics.item_gap),
        });
        let primary_pixel_size = if is_hero {
            hero_px
        } else if collapsed_daily_mode {
            chip_px * 1.02
        } else if candidate_columns >= 3 {
            // Preserve complete short sentences when the default desktop layout fills one row.
            input_value_px * 0.80
        } else {
            input_value_px * 1.02
        };
        let badge_width = if is_hero {
            let width = measure_text_prefix_width(
                style_label,
                usize::MAX,
                badge_meta_px,
                ui_tracking * 0.7,
            );
            (width.ceil() + 18.0 * responsive_scale).min(card_width * 0.5)
        } else {
            0.0
        };
        let left_inset = if collapsed_daily_mode { 32.0 } else { 16.0 } * responsive_scale;
        let right_inset = if collapsed_daily_mode { 6.0 } else { 16.0 } * responsive_scale;
        let primary_max_width = (visual_rect[2] - left_inset - right_inset - badge_width).max(1.0);
        let primary_top_padding = if collapsed_daily_mode {
            (visual_rect[3] - primary_pixel_size * 7.0) * 0.5
        } else {
            7.0 * responsive_scale
        };
        let primary_origin = [
            visual_rect[0] + left_inset,
            visual_rect[1] + primary_top_padding,
        ];
        let primary_color = if selected && !quiet || (!collapsed_daily_mode && (hovered || pressed))
        {
            accent_text
        } else {
            text_primary
        };
        let single_line_height = primary_pixel_size * 7.0;
        let primary_available_height =
            (visual_rect[3] - primary_top_padding - 3.0 * responsive_scale).max(0.0);
        let primary_max_lines = if !collapsed_daily_mode
            && primary_available_height >= single_line_height * 2.0 + base_line_gap
        {
            2
        } else {
            1
        };
        let build_primary_layout = |text: &str, max_lines: usize| {
            TextBlock {
                text: text.to_string(),
                origin: primary_origin,
                max_width: primary_max_width,
                pixel_size: primary_pixel_size,
                letter_spacing: heading_tracking,
                line_gap: base_line_gap,
                max_lines,
                color: primary_color,
                align: TextAlign::Left,
                role: TextRole::CandidatePrimary,
            }
            .layout()
        };
        let mut primary_layout = build_primary_layout(label, primary_max_lines);
        if primary_layout.lines.is_empty() {
            primary_layout = build_primary_layout("", 1);
        }
        let truncated = primary_layout.truncated;
        let scroll = sentence_candidate_scroll.filter(|(index, _)| *index == *source_index);
        if truncated {
            sentence_candidate_truncated.push(*source_index);
            // In compact cards the first tap on clipped text previews it.
            // Keep a line free for that action instead of promising a commit.
            if chrome.preview_style == PreviewStyle::Compact
                && primary_max_lines > 1
                && scroll.is_none()
            {
                primary_layout = build_primary_layout(label, 1);
            }
        }

        if let Some((_, started_at)) = scroll
            && truncated
        {
            let scrolled = scrolling_text(
                label,
                started_at.elapsed(),
                primary_pixel_size,
                heading_tracking,
                primary_max_width,
            );
            primary_layout = build_primary_layout(&scrolled, 1);
        }
        let mut inline_badge = None;
        let mut candidate_layouts = Vec::with_capacity(2);
        candidate_layouts.push(primary_layout);

        if !collapsed_daily_mode {
            let preview = truncated && scroll.is_none();
            let action = ui.tr(if preview {
                "Tap to preview"
            } else {
                "Tap to commit"
            });
            let meta_label = if preview && is_hero && !literal_english {
                ui.tr("Tap to preview sentence").to_owned()
            } else if truncated {
                format!("{style_label} · {action}")
            } else if literal_english {
                ui.tr("Tap to commit as typed").to_string()
            } else if snapshot.active_language == "en" && label.split_whitespace().count() == 1 {
                ui.tr("Word · tap to commit").to_string()
            } else if selected && snapshot.active_language == "en" {
                ui.tr("Tap to commit sentence").to_string()
            } else if selected {
                action.to_owned()
            } else if is_hero {
                ui.tr("sentence best match · tap to commit").to_string()
            } else {
                let template = if chrome.preview_style == PreviewStyle::Compact {
                    "{} · tap to commit"
                } else {
                    "sentence {} phrase · tap to commit"
                };
                ui.tr(template).replace("{}", style_label)
            };

            let unit = responsive_scale;
            let meta_px = (helper_px * 0.84).max(1.8 * unit);
            let ink = if hovered || pressed {
                accent_text
            } else {
                text_secondary
            };
            let mut block = TextBlock {
                text: meta_label,
                origin: [primary_origin[0], 0.0],
                max_width: (visual_rect[2] - left_inset - right_inset).max(0.0),
                pixel_size: meta_px,
                letter_spacing: ui_tracking,
                line_gap: 0.0,
                max_lines: 1,
                color: ink,
                align: TextAlign::Left,
                role: TextRole::CandidateMeta,
            };
            let mut caption = block.layout();
            if caption.truncated {
                block.text = action.to_owned();
                caption = block.layout();
            }

            // Decide after measuring the original candidate. Never shorten it or
            // change its preview gesture to make room for a secondary action.
            let primary = &mut candidate_layouts[0];
            let center = visual_rect[1] + visual_rect[3] * 0.5;
            let arrow = 18.0 * unit;
            let action_right = visual_rect[0] + visual_rect[2] - right_inset;
            let action_x = action_right - arrow - 5.0 * unit - caption.bounds[2];
            let primary_end = primary.bounds[0] + primary.bounds[2];
            let inline = chrome.preview_style == PreviewStyle::Compact
                && !truncated
                && primary.lines.len() == 1
                && primary_end + badge_width + 32.0 * unit <= action_x;
            if !caption.truncated && inline {
                primary.translate([0.0, center - primary.bounds[1] - primary.bounds[3] * 0.5]);
                caption.translate([
                    action_x - caption.bounds[0],
                    center - caption.bounds[3] * 0.5,
                ]);
                inline_badge = Some([
                    primary_end + 12.0 * unit,
                    center - 10.0 * unit,
                    badge_width,
                    20.0 * unit,
                ]);
                let icon = [action_right - arrow, center - arrow * 0.5, arrow, arrow];
                append_next_icon_quads(&mut quads, icon, ink);
                crate::ime::icon_line(&mut quads, icon, [0.94, 0.23], [0.94, 0.77], ink, 0.065);
                candidate_layouts.push(caption);
            } else {
                // At large text sizes the primary can consume most of a compact row.
                // Keep a readable minimum for the secondary line and never overlap.
                let gap = 2.0 * unit;
                let available = visual_rect[3] - primary.bounds[3] - gap - 3.0 * unit;
                if caption.bounds[3] > available && available >= 7.0 * 1.8 * unit {
                    block.pixel_size = available / 7.0;
                    caption = block.layout();
                }
                if !caption.truncated && caption.bounds[3] <= available + 0.01 {
                    let top = center - (primary.bounds[3] + gap + caption.bounds[3]) * 0.5;
                    primary.translate([0.0, top - primary.bounds[1]]);
                    caption.translate([0.0, top + primary.bounds[3] + gap - caption.bounds[1]]);
                    candidate_layouts.push(caption);
                }
            }
        }

        for layout in &candidate_layouts {
            text_quads.extend(layout.quads.iter().copied());
            atlas_glyphs.extend(layout.atlas_glyphs.iter().cloned());
        }
        text_sections.push(TextSection {
            role: TextRole::CandidatePrimary,
            layouts: candidate_layouts,
        });
        // The shortcut stays stationary while a long candidate scrolls. An
        // expanded hero reserves its label's measured width before wrapping.
        if is_hero || collapsed_daily_mode {
            let unit = responsive_scale;
            let (caption, bounds) = if collapsed_daily_mode {
                (
                    (display_index + 1).to_string(),
                    [
                        visual_rect[0] + 7.0 * unit,
                        visual_rect[1] + 7.0 * unit,
                        19.0 * unit,
                        19.0 * unit,
                    ],
                )
            } else {
                (
                    style_label.to_owned(),
                    inline_badge.unwrap_or([
                        visual_rect[0] + visual_rect[2] - badge_width - 9.0 * unit,
                        visual_rect[1] + 7.0 * unit,
                        badge_width,
                        20.0 * unit,
                    ]),
                )
            };
            quads.push(CandidateQuad::rounded(
                bounds,
                if selected && !quiet {
                    accent_text
                } else {
                    surface_muted
                },
                6.0 * unit,
            ));
            let badge_layout = TextBlock {
                text: caption,
                origin: [0.0; 2],
                max_width: bounds[2],
                pixel_size: badge_meta_px,
                letter_spacing: ui_tracking * 0.7,
                line_gap: 0.0,
                max_lines: 1,
                color: if selected && !quiet {
                    surface
                } else {
                    text_primary
                },
                align: TextAlign::Center,
                role: TextRole::CandidateMeta,
            }
            .layout_in_rect(bounds, [2.0 * unit, 1.0 * unit]);
            text_quads.extend(badge_layout.quads.iter().copied());
            atlas_glyphs.extend(badge_layout.atlas_glyphs.iter().cloned());
            text_sections.push(TextSection {
                role: TextRole::CandidateMeta,
                layouts: vec![badge_layout],
            });
        }
    }
}
