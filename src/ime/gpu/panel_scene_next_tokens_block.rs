{
    let unit = responsive_scale;
    let section_h = (candidate_area_bottom - suggestions_y - 4.0 * unit)
        .max(0.0)
        .min(metrics.chip_section_h);
    if section_h > 0.0 {
        let section = [panel_x, suggestions_y, panel_width, section_h];
        append_soft_card_quads(
            &mut quads,
            section,
            if collapsed_daily_mode {
                surface_alt
            } else {
                surface
            },
            border_dark,
            soft_shadow,
            shell,
            9.4 * unit,
        );

        let history = !chrome.composed_tokens.is_empty();
        let left = panel_x + 7.0 * unit;
        let right = panel_x + panel_width - 7.0 * unit;
        let header_h = if chrome.next_token_candidates.is_empty() || collapsed_daily_mode {
            section_h
        } else {
            27.0 * unit
        };
        let back_w = if !history {
            0.0
        } else if collapsed_daily_mode {
            36.0 * unit
        } else {
            82.0 * unit
        };
        let gap = 5.0 * unit;
        let back_x = right - back_w;

        if !collapsed_daily_mode {
            let caption = if history {
                ui.message(&format!(
                    "Word suggestions  |  {}",
                    chrome.composed_tokens.join(" ")
                ))
                .into_owned()
            } else {
                ui.tr("Word suggestions").to_string()
            };
            let label = TextBlock {
                text: caption,
                origin: [0.0; 2],
                max_width: panel_width,
                pixel_size: helper_px,
                letter_spacing: heading_tracking,
                line_gap: 0.0,
                max_lines: 1,
                color: text_secondary,
                align: TextAlign::Left,
                role: TextRole::NextTokenLabel,
            }
            .layout_in_rect(
                [left, suggestions_y, back_x - gap - left, header_h],
                [1.0, 2.0],
            );
            text_quads.extend(label.quads.iter().copied());
            atlas_glyphs.extend(label.atlas_glyphs.iter().cloned());
            text_sections.push(TextSection {
                role: TextRole::NextTokenLabel,
                layouts: vec![label],
            });
        }
        if history {
            let h = 22.0 * unit;
            let back = [back_x, suggestions_y + (header_h - h) * 0.5, back_w, h];
            let kind = InteractionKind::RewindNextToken;
            let (hovered, pressed) = interaction_state(kind);
            let visual = animated_rect(back, hovered, pressed);
            append_soft_card_quads(
                &mut quads,
                visual,
                if pressed {
                    accent_soft
                } else if hovered {
                    surface_bright
                } else {
                    surface_muted
                },
                if pressed || hovered {
                    accent
                } else {
                    border_dark
                },
                animated_shadow(soft_shadow, hovered, pressed),
                surface,
                7.2 * unit,
            );
            interactive_targets.push(InteractiveTarget {
                kind,
                rect: cell_target(back, gap, (header_h - h).max(0.0)),
            });
            let label = TextBlock {
                text: if collapsed_daily_mode {
                    "←"
                } else {
                    ui.tr("Back")
                }
                .into(),
                origin: [0.0; 2],
                max_width: back_w,
                pixel_size: micro_px,
                letter_spacing: ui_tracking,
                line_gap: 0.0,
                max_lines: 1,
                color: text_primary,
                align: TextAlign::Center,
                role: TextRole::NextTokenChip,
            }
            .layout_in_rect(visual, [4.0 * unit, 2.0 * unit]);
            text_quads.extend(label.quads.iter().copied());
            atlas_glyphs.extend(label.atlas_glyphs.iter().cloned());
            text_sections.push(TextSection {
                role: TextRole::NextTokenChip,
                layouts: vec![label],
            });
        }

        // Only the sentence row responds to number keys. Word chips are
        // direct edits and must not advertise a second set of shortcuts.
        let px = if collapsed_daily_mode {
            chip_px * 0.95
        } else {
            chip_px
        };
        let row_top = suggestions_y + if collapsed_daily_mode { 0.0 } else { header_h };
        let row_h = (suggestions_y + section_h - row_top).max(0.0);
        let h = (if collapsed_daily_mode { 22.0 } else { 24.0 } * unit).min(row_h);
        let row_end = if collapsed_daily_mode && history {
            back_x - gap
        } else {
            right
        };
        let words = chrome.next_token_candidates.iter().take(6);
        let mut widths = [0.0; 6];
        for (width, word) in widths.iter_mut().zip(words.clone()) {
            *width = (measure_text_prefix_width(word, usize::MAX, px, ui_tracking) + 16.0 * unit)
                .max(56.0 * unit);
        }
        // Short words keep their natural width. Share what remains among
        // longer ones so the first long suggestion cannot crowd out the rest.
        let mut sorted = widths;
        sorted.sort_unstable_by(f32::total_cmp);
        let mut remaining = (row_end - left - gap * words.len().saturating_sub(1) as f32).max(0.0);
        let mut cap = remaining;
        for (i, width) in sorted.into_iter().enumerate() {
            cap = remaining / (sorted.len() - i) as f32;
            if width >= cap {
                break;
            }
            remaining -= width;
        }
        let mut x = left;
        let mut chip_layouts = Vec::new();
        for (index, word) in words.enumerate() {
            let w = widths[index].min(cap);
            if h < 1.0 || w < 1.0 {
                break;
            }
            let rect = [x, row_top + (row_h - h) * 0.5, w, h];
            let kind = InteractionKind::SelectNextToken(index);
            let (hovered, pressed) = interaction_state(kind);
            let visual = animated_rect(rect, hovered, pressed);
            let active = pressed || index == 0;
            append_soft_card_quads(
                &mut quads,
                visual,
                if active {
                    accent_soft
                } else if hovered {
                    surface_bright
                } else {
                    surface
                },
                if active || hovered {
                    accent
                } else {
                    border_dark
                },
                animated_shadow(soft_shadow, hovered, pressed),
                surface,
                8.4 * unit,
            );
            interactive_targets.push(InteractiveTarget {
                kind,
                rect: cell_target(rect, gap, (row_h - h).max(0.0)),
            });
            let inset = (7.0 * unit).min(w * 0.12);
            let mut block = TextBlock {
                text: word.clone(),
                origin: [0.0; 2],
                max_width: w,
                pixel_size: px,
                letter_spacing: ui_tracking,
                line_gap: 0.0,
                max_lines: 1,
                color: if active { accent_text } else { text_primary },
                align: TextAlign::Center,
                role: TextRole::NextTokenChip,
            };
            let padding = [inset, 2.0 * unit];
            let mut layout = block.layout_in_rect(visual, padding);
            if layout.truncated {
                next_token_candidate_truncated.push(index);
                if let Some(&(scroll_index, started_at)) = next_token_candidate_scroll
                    && scroll_index == index
                {
                    block.text = scrolling_text(
                        word,
                        started_at.elapsed(),
                        px,
                        ui_tracking,
                        w - 2.0 * inset,
                    );
                    layout = block.layout_in_rect(visual, padding);
                }
            }
            text_quads.extend(layout.quads.iter().copied());
            atlas_glyphs.extend(layout.atlas_glyphs.iter().cloned());
            chip_layouts.push(layout);
            x += w + gap;
        }
        if !chip_layouts.is_empty() {
            text_sections.push(TextSection {
                role: TextRole::NextTokenChip,
                layouts: chip_layouts,
            });
        }
    }
}
