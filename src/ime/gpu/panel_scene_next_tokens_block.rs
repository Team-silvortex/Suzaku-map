{
    let unit = responsive_scale;
    let section_h = (candidate_area_bottom - suggestions_y - 4.0 * unit)
        .max(0.0)
        .min(metrics.chip_section_h);
    if section_h > 0.0 {
        let section = [panel_x, suggestions_y, panel_width, section_h];
        // A continuous band groups reversible edits, distinct from commit cards.
        let band = if collapsed_daily_mode {
            surface_alt
        } else {
            std::array::from_fn(|i| surface[i] * 0.45 + accent_soft[i] * 0.55)
        };
        append_soft_card_quads(
            &mut quads,
            section,
            band,
            border_dark,
            soft_shadow,
            shell,
            9.4 * unit,
        );

        let history = !chrome.composed_tokens.is_empty();
        let left = panel_x + 7.0 * unit;
        let right = panel_x + panel_width - 7.0 * unit;
        let header_h = if collapsed_daily_mode {
            section_h
        } else {
            (super::theme_metrics::WORD_HEADER_HEIGHT * unit).min(section_h)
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
            let caption = ui.tr("Back");
            let text_width = measure_text_prefix_width(caption, usize::MAX, micro_px, ui_tracking);
            let icon_size = 18.0 * unit;
            let with_icon = !collapsed_daily_mode && text_width + icon_size + 10.0 * unit <= back_w;
            let mut label_rect = visual;
            if with_icon {
                let start = visual[0] + (back_w - text_width - icon_size - 2.0 * unit) * 0.5;
                append_undo_icon_quads(
                    &mut quads,
                    [
                        start,
                        visual[1] + (h - icon_size) * 0.5,
                        icon_size,
                        icon_size,
                    ],
                    accent_text,
                );
                label_rect[0] += icon_size + 2.0 * unit;
                label_rect[2] -= icon_size + 2.0 * unit;
            }
            let label = TextBlock {
                text: if collapsed_daily_mode { "←" } else { caption }.into(),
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
            .layout_in_rect(label_rect, [4.0 * unit, 2.0 * unit]);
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
        let practice_slot = match chrome.quick_start {
            Some(QuickStart::Pick { slot, .. }) => Some(slot),
            _ => None,
        };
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
            let cue = practice_slot == Some(index) && !pressed;
            let active = pressed || hovered || (collapsed_daily_mode && index == 0);
            append_soft_card_quads(
                &mut quads,
                visual,
                if cue {
                    accent_text
                } else if active {
                    accent_soft
                } else {
                    surface
                },
                if active || cue { accent } else { border_dark },
                animated_shadow(soft_shadow, hovered, pressed),
                band,
                if collapsed_daily_mode {
                    8.4 * unit
                } else {
                    h * 0.5
                },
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
                color: if cue {
                    surface
                } else if active {
                    accent_text
                } else {
                    text_primary
                },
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
        if !collapsed_daily_mode {
            // A clipped chip starts a scrolling preview first. Derive its hint
            // from the same measured truncation and scroll slot as the gesture.
            let scrolling = next_token_candidate_scroll
                .map(|&(slot, _)| slot)
                .filter(|slot| next_token_candidate_truncated.contains(slot));
            let pointed = chrome
                .pressed_interaction
                .or(chrome.hovered_interaction)
                .filter(|kind| {
                    matches!(
                        kind,
                        InteractionKind::SelectNextToken(_) | InteractionKind::RewindNextToken
                    )
                });
            let edit_hint = match pointed {
                Some(InteractionKind::RewindNextToken) if history => "Undo last completion",
                Some(InteractionKind::SelectNextToken(i)) if scrolling == Some(i) => {
                    "Tap again to edit draft"
                }
                Some(InteractionKind::SelectNextToken(i))
                    if next_token_candidate_truncated.contains(&i) =>
                {
                    "Tap to preview"
                }
                Some(InteractionKind::SelectNextToken(_)) => "Tap to edit draft",
                _ if scrolling.is_some() => "Tap again to edit draft",
                _ if !chip_layouts.is_empty()
                    && next_token_candidate_truncated.len() == chip_layouts.len() =>
                {
                    "Tap to preview"
                }
                // Mixed rows have no single first-tap action. Wait for a specific chip.
                _ if !next_token_candidate_truncated.is_empty() => "",
                _ => "Tap to edit draft",
            };
            let exhausted = chrome.next_token_candidates.is_empty();
            let caption = if exhausted {
                ui.tr("Draft updated")
            } else {
                ui.tr("Word suggestions")
            };
            let hint = if exhausted {
                ui.tr("Tap {} to undo one step at a time.")
                    .replace("{}", ui.tr("Back"))
            } else if edit_hint.is_empty() {
                String::new()
            } else {
                ui.tr(edit_hint).to_owned()
            };
            let mut labels = Vec::new();
            let mut start = left + 3.0 * unit;
            let end = back_x - gap;
            if exhausted {
                crate::ime::icon_path(
                    &mut quads,
                    [
                        start,
                        suggestions_y + (header_h - 17.0 * unit) * 0.5,
                        17.0 * unit,
                        17.0 * unit,
                    ],
                    &[[0.14, 0.50], [0.39, 0.75], [0.86, 0.23]],
                    accent_text,
                    0.10,
                );
                start += 21.0 * unit;
            }
            let heading = |copy: &str, x: f32, px, color| {
                let area = [x, suggestions_y, (end - x).max(0.0), header_h];
                TextBlock {
                    text: copy.to_owned(),
                    origin: [0.0; 2],
                    max_width: area[2],
                    pixel_size: px,
                    letter_spacing: ui_tracking,
                    line_gap: 0.0,
                    max_lines: 1,
                    color,
                    align: TextAlign::Left,
                    role: TextRole::NextTokenLabel,
                }
                .layout_in_rect(area, [0.0, 2.0 * unit])
            };
            let title = heading(caption, start, helper_px, accent_text);
            let divider = start + title.bounds[2] + 12.0 * unit;
            let hint_x = divider + 12.0 * unit;
            let hint_px = micro_px.max(1.84 * unit);
            if !hint.is_empty()
                && hint_x + measure_text_prefix_width(&hint, usize::MAX, hint_px, ui_tracking)
                    <= end
            {
                quads.push(CandidateQuad::rounded(
                    [
                        divider,
                        suggestions_y + (header_h - 12.0 * unit) * 0.5,
                        unit,
                        12.0 * unit,
                    ],
                    border_dark,
                    unit * 0.5,
                ));
                labels.push(title);
                labels.push(heading(&hint, hint_x, hint_px, text_secondary));
            } else if !exhausted && (pointed.is_some() || scrolling.is_some()) {
                let short = heading(&hint, start, hint_px, accent_text);
                labels.push(if short.truncated { title } else { short });
            } else {
                labels.push(title);
            }
            for label in &labels {
                text_quads.extend(label.quads.iter().copied());
                atlas_glyphs.extend(label.atlas_glyphs.iter().cloned());
            }
            text_sections.push(TextSection {
                role: TextRole::NextTokenLabel,
                layouts: labels,
            });
        }
        if !chip_layouts.is_empty() {
            text_sections.push(TextSection {
                role: TextRole::NextTokenChip,
                layouts: chip_layouts,
            });
        }
    }
}
