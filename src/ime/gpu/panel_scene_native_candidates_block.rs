    'native_page: {
        // Keep host slot numbers and absolute source indices even when
        // the next page arrives before the window can grow.
        let Some(page) = chrome.native_candidate_page else { break 'native_page };
        let count = visible_sentence_candidates.len();
        if count == 0 { break 'native_page; }
        let gap = 4.0 * responsive_scale;
        let header_h = if bottom_dock { 36.0 } else { 27.0 } * responsive_scale;
        let button_w = if bottom_dock { 42.0 } else { 35.0 } * responsive_scale;
        let button_h = if bottom_dock { 32.0 } else { 24.0 } * responsive_scale;
        let padding = [7.0 * responsive_scale, 3.0 * responsive_scale];
        let compact_px = match chrome.text_scale {
            DisplayTextScale::Small => 1.85,
            DisplayTextScale::Medium => 2.1,
            DisplayTextScale::Large => 2.55,
        } * responsive_scale;
        let first_y = suggestions_y + header_h + gap;
        let min_width = 74.0 * responsive_scale;
        // A follow-caret window can still have the height of a short
        // page. Fit one line at the compact type size before offering a
        // click. If no readable row fits, leave presentation to IBus.
        let columns = if bottom_dock {
            metrics.candidate_columns
        } else {
            let min_height = 7.0 * compact_px + 2.0 * padding[1];
            let fit = ((candidate_area_bottom - first_y) / (min_height + gap)) as usize;
            if fit == 0 { break 'native_page; }
            metrics.candidate_columns.max(count.div_ceil(fit))
        };
        let rows = count.div_ceil(columns);
        let row_h = ((candidate_area_bottom - suggestions_y - header_h
            - gap * (rows as f32 + 1.0)) / rows as f32).max(0.0);
        let card_w = (panel_width - gap * columns.saturating_sub(1) as f32)
            / columns as f32;
        let many = page.count() > 1;
        let list = chrome.native_candidate_list.as_ref().filter(|list| {
            many && row_h > 0.0 && !page.busy && list.labels.len() == page.total
                && snapshot.candidate_labels.len() == page.total
        });
        let expanded = list.is_some();
        // The scrolled list wraps its own rows. A numbered page needs
        // room for every slot at once, including the last one.
        if !expanded && columns > metrics.candidate_columns && card_w < min_width {
            break 'native_page;
        }
        let number_w = if many { 82.0 } else { 65.0 } * responsive_scale;
        // The counter is informative on a single page. Neither arrow
        // can do anything there, so give their space back to the hint.
        let arrow_slot = if many { button_w + gap } else { 0.0 };
        let controls_x = panel_x + panel_width - number_w - arrow_slot * 2.0;
        if many && row_h > 0.0 && !page.busy {
            // Cards added later win hit testing. The spaces between them
            // still belong to the same gesture surface.
            interactive_targets.push(InteractiveTarget {
                kind: InteractionKind::NativeCandidateSurface,
                rect: [panel_x, first_y, panel_width, candidate_area_bottom - first_y - gap],
            });
        }
        let cards: Vec<_> = if let Some(list) = list {
            let bounds = [
                panel_x, first_y, (panel_width - gap).max(0.0),
                (candidate_area_bottom - first_y - gap).max(0.0),
            ];
            let (viewport, rects) = list.layout(bounds, rows, snapshot.selected_index, gap, min_width,
                |label| measure_text_prefix_width(label, usize::MAX, compact_px, heading_tracking).ceil()
                    + padding[0] * 2.0 + gap);
            candidate_viewport = Some(viewport);
            list.labels.iter().enumerate().zip(rects).collect()
        } else {
            visible_sentence_candidates.iter().enumerate().map(|(slot, (index, label))| {
                ((*index, label), [
                    panel_x + (slot % columns) as f32 * (card_w + gap),
                    first_y + (slot / columns) as f32 * (row_h + gap), card_w, row_h,
                ])
            }).collect()
        };
        // Only the compact view maps card numbers to the six hardware keys.
        let card_text = |index: usize, label: &str| if expanded {
            label.to_owned()
        } else {
            format!("{}  {}", index % NativeCandidatePage::SIZE + 1, label)
        };
        let mut add_text = |text: String, rect: [f32; 4], px: f32, color: [f32; 4],
                            align: TextAlign, role: TextRole, max_lines: usize,
                            native_preview: Option<(usize, &str)>| {
            let mut block = TextBlock {
                text, origin: [0.0; 2], max_width: rect[2], pixel_size: px,
                letter_spacing: heading_tracking, line_gap: 2.0 * responsive_scale,
                max_lines, color, align, role,
            };
            let mut layout = block.layout_in_rect(rect, padding);
            // Match ordinary panel labels wherever they fit. Preserve the
            // previous smaller fit before eliding any part of a suggestion.
            if native_preview.is_some() && px > compact_px
                && (layout.truncated || (expanded && layout.lines.len() > 1))
            {
                block.pixel_size = compact_px;
                layout = block.layout_in_rect(rect, padding);
            }
            if layout.truncated
                && let Some((index, preview)) = native_preview
                && let Some(original) = snapshot.candidate_labels.get(index)
            {
                // Measure with the same font scope, number, padding and actual
                // row height. Only a verified native shared-prefix preview is
                // eligible; custom labels and unrelated long cards stay intact.
                crate::ime::presentation::fit_native_display_label_for_seed(
                    &snapshot.active_language, &snapshot.seed_text, original, preview,
                    |label| {
                        block.text = card_text(index, label);
                        let measured = block.layout_in_rect(rect, padding);
                        if measured.truncated { false } else { layout = measured; true }
                    },
                );
            }
            if native_preview.is_some() && let Some(viewport) = candidate_viewport {
                layout.clip_to_rect(viewport.rect);
            }
            let truncated = layout.truncated;
            text_quads.extend(layout.quads.iter().copied());
            atlas_glyphs.extend(layout.atlas_glyphs.iter().cloned());
            text_sections.push(TextSection { role, layouts: vec![layout] });
            truncated
        };
        let toggle_x = controls_x + arrow_slot;
        let hint_width = ((if expanded { toggle_x } else { controls_x }) - panel_x - gap).max(0.0);
        let hint = if expanded {
            format!("{} · {}", ui.tr("Candidates"), page.total)
        } else { native_action_hint(chrome, page, visible_sentence_candidates.len(), |label| {
            measure_text_prefix_width(label, usize::MAX, micro_px, heading_tracking).ceil()
                <= hint_width - 2.0 * padding[0]
        }) };
        add_text(hint, [panel_x, suggestions_y, hint_width, button_h],
            micro_px, text_secondary, TextAlign::Left, TextRole::HeaderStatus, 1, None);
        if many && row_h > 0.0 && !page.busy {
            let kind = InteractionKind::ToggleNativeCandidateList;
            let rect = [toggle_x, suggestions_y, number_w, button_h];
            let (hovered, pressed) = interaction_state(kind);
            quads.push(CandidateQuad::rounded(rect,
                if pressed || expanded { accent_soft } else if hovered { surface_alt } else { surface },
                6.0 * responsive_scale));
            let size = 19.0 * responsive_scale;
            let icon_x = if expanded { (number_w - size) * 0.5 } else { number_w - size - gap };
            append_chevron_icon_quads(&mut quads,
                [toggle_x + icon_x, suggestions_y + (button_h - size) * 0.5, size, size],
                accent_text, expanded);
            interactive_targets.push(InteractiveTarget { kind, rect });
        }
        if !expanded {
            add_text(format!("{} / {}", page.start / NativeCandidatePage::SIZE + 1, page.count()),
                [toggle_x, suggestions_y, 65.0 * responsive_scale, button_h],
                micro_px, text_secondary, TextAlign::Center, TextRole::HeaderStatus, 1, None);
        }
        if many && !expanded {
            for (forward, x, label) in [
                (false, controls_x, "‹"),
                (true, controls_x + button_w + number_w + gap * 2.0, "›"),
            ] {
                let kind = InteractionKind::NativeCandidatePage(forward);
                let enabled = row_h > 0.0 && page.target(forward).is_some();
                let rect = [x, suggestions_y, button_w, button_h];
                let (hovered, pressed) = interaction_state(kind);
                quads.push(CandidateQuad::rounded(rect,
                    if enabled && pressed { accent_soft }
                    else if enabled && hovered { surface_alt } else { surface },
                    6.0 * responsive_scale));
                quads.push(CandidateQuad::outline(rect,
                    if enabled { shell_border } else { compact_divider },
                    6.0 * responsive_scale, 0.8 * responsive_scale));
                add_text(label.into(), rect, chip_px,
                    if enabled { accent_text } else { text_muted }, TextAlign::Center,
                    TextRole::HeaderStatus, 1, None);
                if enabled {
                    interactive_targets.push(InteractiveTarget { kind, rect });
                }
            }
        }
        if let Some(viewport) = candidate_viewport && viewport.max_rows > 0.0 {
            let [x, y, w, h] = viewport.rect;
            let thumb_h = (h * h / (h + viewport.max_rows * viewport.row_step))
                .max(10.0 * responsive_scale).min(h);
            let top = y + (h - thumb_h) * viewport.offset_rows / viewport.max_rows;
            quads.push(CandidateQuad::rounded([x + w + gap * 0.25, top, gap * 0.75, thumb_h],
                text_muted, gap * 0.375));
        }
        for ((source_index, label), rect) in cards {
            let hit = candidate_viewport.map_or(rect, |viewport| intersect_rect(rect, viewport.rect));
            if hit[2] <= 0.0 || hit[3] <= 0.0 { continue; }
            let selected = source_index == snapshot.selected_index;
            let kind = InteractionKind::Candidate(source_index);
            let first_quad = quads.len();
            let enabled = !page.busy;
            let (hovered, pressed) = if enabled { interaction_state(kind) } else { (false, false) };
            quads.push(CandidateQuad::rounded(rect,
                if enabled && (selected || pressed) { accent_soft }
                else if hovered { surface_alt } else { surface },
                7.0 * responsive_scale));
            quads.push(CandidateQuad::outline(rect,
                if !enabled { compact_divider }
                else if selected { accent } else { shell_border },
                7.0 * responsive_scale, 0.8 * responsive_scale));
            if let Some(viewport) = candidate_viewport {
                for quad in &mut quads[first_quad..] { quad.clip_rect = Some(viewport.rect); }
            }
            let display_label = if let Some((scroll_index, started_at)) = sentence_candidate_scroll
                && *scroll_index == source_index && !label.is_empty()
            {
                let count = label.chars().count();
                let offset = (started_at.elapsed().as_millis() / TEXT_SCROLL_STEP.as_millis()) as usize % count;
                label.chars().cycle().skip(offset).take(count).collect::<String>()
            } else { label.clone() };
            let text = card_text(source_index, &display_label);
            let align = if expanded { TextAlign::Center } else { TextAlign::Left };
            if add_text(text, rect, label_px,
                if !enabled { text_muted } else if selected { accent_text } else { text_primary },
                align, TextRole::CandidatePrimary, 2, Some((source_index, &display_label)))
            {
                sentence_candidate_truncated.push(source_index);
            }
            // Do not enlarge adjacent cards' hit boxes into each other.
            // Busy cards retain their layout, but are read-only until the host
            // confirms the pending edit. Neither pointer hit path may select them.
            if enabled && hit[3] >= rect[3] * 0.5 {
                hit_targets.push(HitTarget { index: source_index, rect: hit });
                interactive_targets.push(InteractiveTarget { kind, rect: hit });
            }
        }
    }
