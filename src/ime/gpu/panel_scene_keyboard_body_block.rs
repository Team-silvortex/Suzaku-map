{
    let header = super::theme_metrics::ToolHeaderLayout::new(chrome, panel_width, responsive_scale);
    let keyboard_scale = ((drawer_rect[3] - header.extra_height).max(0.0)
        / ((if bottom_dock { 221.6 } else { 150.0 }) * responsive_scale))
        .clamp(0.74, 1.0);
    let unit = responsive_scale * keyboard_scale;
    let keyboard_padding_x = 7.6 * unit;
    let keyboard_content_left = drawer_rect[0] + keyboard_padding_x;
    let keyboard_content_right = drawer_rect[0] + drawer_rect[2] - keyboard_padding_x;
    let keyboard_content_width = (keyboard_content_right - keyboard_content_left).max(120.0);
    let keyboard_title_y = drawer_rect[1] + 10.0 * responsive_scale * keyboard_scale;
    let row_h = if bottom_dock { 42.0 } else { 24.0 } * responsive_scale * keyboard_scale;
    let keyboard_y =
        drawer_rect[1] + 37.0 * responsive_scale * keyboard_scale + header.extra_height;
    let key_row_gap = if bottom_dock { 4.0 } else { 3.2 } * unit;
    let mut keyboard_layouts = Vec::new();
    let keyboard_header_layouts = vec![
        TextBlock {
            text: header.title.clone(),
            origin: [0.0; 2],
            max_width: header.title_rect[2],
            pixel_size: header.title_px,
            letter_spacing: header.title_tracking,
            line_gap: header.line_gap,
            max_lines: 4,
            color: text_secondary,
            align: TextAlign::Left,
            role: TextRole::KeyboardKey,
        }
        .layout_in_rect(
            [
                drawer_rect[0] + 12.0 * responsive_scale * keyboard_scale + header.title_rect[0],
                keyboard_title_y + header.title_rect[1],
                header.title_rect[2],
                header.title_rect[3],
            ],
            [0.0; 2],
        ),
        TextBlock {
            text: header.status.clone(),
            origin: [0.0; 2],
            max_width: header.status_rect[2],
            pixel_size: header.status_px,
            letter_spacing: header.status_tracking,
            line_gap: header.line_gap,
            max_lines: 4,
            color: text_primary,
            align: TextAlign::Center,
            role: TextRole::KeyboardKey,
        }
        .layout_in_rect(
            [
                drawer_rect[0] + 12.0 * responsive_scale * keyboard_scale + header.status_rect[0],
                keyboard_title_y + header.status_rect[1],
                header.status_rect[2],
                header.status_rect[3],
            ],
            [0.0; 2],
        ),
    ];
    for layout in &keyboard_header_layouts {
        text_quads.extend(layout.quads.iter().copied());
        atlas_glyphs.extend(layout.atlas_glyphs.iter().cloned());
    }
    text_sections.push(TextSection {
        role: TextRole::KeyboardKey,
        layouts: keyboard_header_layouts,
    });

    use VirtualKeyboardKey as Key;

    // All four rows share ten columns. A half-column stagger keeps the home
    // row centered. The two layouts have identical edit and punctuation keys.
    let key_gap = (keyboard_content_width * 0.01).min(6.0 * unit);
    let pitch = (keyboard_content_width + key_gap) / 10.0;
    let mut draw_key = |key: Key, row: u8, column: f32, span: f32| {
        let rect = [
            keyboard_content_left + column * pitch,
            keyboard_y + f32::from(row) * (row_h + key_row_gap),
            span * pitch - key_gap,
            row_h,
        ];
        let kind = InteractionKind::VirtualKeyboardKey(key);
        let (hovered, pressed) = interaction_state(kind);
        let suggested =
            matches!(chrome.quick_start, Some(QuickStart::Type(ch)) if key == Key::Character(ch));
        let selected = pressed || suggested || (key == Key::Shift && chrome.keyboard_shifted);
        let special = matches!(
            key,
            Key::Shift | Key::Backspace | Key::ToggleNumeric | Key::ToggleAlphabetic
        );
        let (fill, ink) = if suggested && !pressed {
            (accent_text, surface)
        } else if selected || (hovered && chrome.quick_start.is_some()) {
            (accent_soft, accent_text)
        } else if special {
            (keyboard_special_surface, keyboard_secondary_text)
        } else {
            (keyboard_surface, keyboard_text)
        };
        append_soft_card_quads(
            &mut quads,
            rect,
            fill,
            if hovered || selected {
                accent
            } else {
                border_dark
            },
            soft_shadow,
            surface,
            6.0 * unit,
        );

        let hit_rect = if bottom_dock {
            rect
        } else {
            cell_target(rect, key_gap, key_row_gap)
        };
        interactive_targets.push(InteractiveTarget {
            kind,
            rect: hit_rect,
        });

        // The bottom keyboard has taller touch targets. Its edit icons
        // should scale with the adjacent letters, not fill the entire key.
        let edit_icon = || {
            let h = row_h.min(30.0 * unit);
            centered_icon_rect([rect[0], rect[1] + (row_h - h) * 0.5, rect[2], h])
        };
        let label = match key {
            Key::Backspace => {
                append_backspace_icon_quads(&mut quads, edit_icon(), ink);
                return;
            }
            Key::Shift => {
                // A vector Shift key stays legible in a narrow or translated panel.
                crate::ime::icon_path(
                    &mut quads,
                    edit_icon(),
                    &[
                        [0.50, 0.18],
                        [0.83, 0.51],
                        [0.66, 0.51],
                        [0.66, 0.80],
                        [0.34, 0.80],
                        [0.34, 0.51],
                        [0.17, 0.51],
                        [0.50, 0.18],
                    ],
                    ink,
                    0.065,
                );
                return;
            }
            Key::Character(ch) => ch.to_string(),
            Key::Text(text) => text.to_string(),
            Key::Space => ui.tr("Space").to_string(),
            Key::ToggleNumeric => "123".to_string(),
            Key::ToggleAlphabetic => "ABC".to_string(),
        };
        let layout = TextBlock {
            text: label,
            origin: [0.0; 2],
            max_width: rect[2],
            pixel_size: if special || key == Key::Space {
                2.2 * unit
            } else {
                (chip_px * 1.1 * keyboard_scale).max(2.05 * unit)
            },
            letter_spacing: ui_tracking * keyboard_scale,
            line_gap: base_line_gap * keyboard_scale,
            max_lines: 1,
            color: ink,
            align: TextAlign::Center,
            role: TextRole::KeyboardKey,
        }
        .layout_in_rect(rect, [2.0 * unit, 2.0 * unit]);
        text_quads.extend(layout.quads.iter().copied());
        atlas_glyphs.extend(layout.atlas_glyphs.iter().cloned());
        keyboard_layouts.push(layout);
    };

    let (numbers_or_letters, home, left, last, toggle) = if chrome.keyboard_numeric {
        (
            "1234567890",
            "-/:;()$&@",
            Key::Character('#'),
            "%+=!*'\"",
            Key::ToggleAlphabetic,
        )
    } else if chrome.keyboard_shifted {
        (
            "QWERTYUIOP",
            "ASDFGHJKL",
            Key::Shift,
            "ZXCVBNM",
            Key::ToggleNumeric,
        )
    } else {
        (
            "qwertyuiop",
            "asdfghjkl",
            Key::Shift,
            "zxcvbnm",
            Key::ToggleNumeric,
        )
    };
    for (i, ch) in numbers_or_letters.chars().enumerate() {
        draw_key(Key::Character(ch), 0, i as f32, 1.0);
    }
    for (i, ch) in home.chars().enumerate() {
        draw_key(Key::Character(ch), 1, 0.5 + i as f32, 1.0);
    }
    draw_key(left, 2, 0.0, 1.5);
    for (i, ch) in last.chars().enumerate() {
        draw_key(Key::Character(ch), 2, 1.5 + i as f32, 1.0);
    }
    draw_key(Key::Backspace, 2, 8.5, 1.5);

    draw_key(toggle, 3, 0.0, 1.5);
    draw_key(Key::Character(','), 3, 1.5, 1.0);
    draw_key(Key::Space, 3, 2.5, 5.0);
    draw_key(Key::Character('.'), 3, 7.5, 1.0);
    draw_key(Key::Character('?'), 3, 8.5, 1.5);

    text_sections.push(TextSection {
        role: TextRole::KeyboardKey,
        layouts: keyboard_layouts,
    });
}
