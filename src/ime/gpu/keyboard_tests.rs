use super::*;
use crate::{ime::XRTabletImeEngine, ui::UiLanguage};

fn keyboard(width: f32, snapshot: &Snapshot, chrome: &PanelChromeState) -> RenderScene {
    let height = WgpuCandidateRenderer::new(width, 1.0).preferred_input_panel_height(chrome);
    WgpuCandidateRenderer::new(width, height)
        .build_panel_scene(snapshot, chrome, None, None, None, None)
}

#[test]
fn keyboard_rows_keep_unique_disjoint_targets_even_at_maximum_pointer_padding() {
    let snapshot = XRTabletImeEngine::new(Default::default()).seed("hel");
    for width in [320.0, 420.0, 900.0, 1500.0] {
        for pointer_target_slop_tenths in [20, 50, 120] {
            for (keyboard_numeric, keyboard_shifted) in
                [(false, false), (false, true), (true, false)]
            {
                let chrome = PanelChromeState {
                    input_modes_expanded: true,
                    keyboard_numeric,
                    keyboard_shifted,
                    pointer_target_slop_tenths,
                    text_scale: DisplayTextScale::Large,
                    panel_layout_mode: PanelLayoutMode::FollowCaret,
                    ..Default::default()
                };
                let scene = keyboard(width, &snapshot, &chrome);
                let keys: Vec<_> = scene
                    .interactive_targets
                    .iter()
                    .filter(|t| matches!(t.kind, InteractionKind::VirtualKeyboardKey(_)))
                    .collect();
                assert_eq!(keys.len(), 33);
                for (index, key) in keys.iter().enumerate() {
                    let [x, y, w, h] = key.rect;
                    for other in &keys[..index] {
                        assert_ne!(key.kind, other.kind);
                        let [ox, oy, ow, oh] = other.rect;
                        assert!(
                            x + w <= ox + 0.01
                                || ox + ow <= x + 0.01
                                || y + h <= oy + 0.01
                                || oy + oh <= y + 0.01,
                            "{width}/{pointer_target_slop_tenths}: {key:?} overlaps {other:?}"
                        );
                    }
                    for (px, py) in [
                        (x + 0.5, y + 0.5),
                        (x + w * 0.5, y + h * 0.5),
                        (x + w - 0.5, y + h - 0.5),
                    ] {
                        assert_eq!(scene.hit_interaction(px, py), Some(key.kind));
                    }
                }

                let target = |key| {
                    keys.iter()
                        .find(|t| t.kind == InteractionKind::VirtualKeyboardKey(key))
                        .unwrap()
                        .rect
                };
                let [x, _, w, _] = target(VirtualKeyboardKey::Space);
                assert!((x + w * 0.5 - width * 0.5).abs() < 0.1);
                assert!(w > target(VirtualKeyboardKey::Backspace)[2] * 2.0);
                target(if keyboard_numeric {
                    VirtualKeyboardKey::ToggleAlphabetic
                } else {
                    VirtualKeyboardKey::ToggleNumeric
                });
            }
        }
    }
}

#[test]
fn narrow_keyboard_keeps_shift_icon_and_full_space_label_when_pressed() {
    let snapshot = XRTabletImeEngine::new(Default::default()).seed("hel");
    let shift = InteractionKind::VirtualKeyboardKey(VirtualKeyboardKey::Shift);
    for ui_language in UiLanguage::ALL {
        let mut chrome = PanelChromeState {
            ui_language,
            input_modes_expanded: true,
            text_scale: DisplayTextScale::Large,
            ..Default::default()
        };
        let idle = keyboard(420.0, &snapshot, &chrome);
        chrome.pressed_interaction = Some(shift);
        let pressed = keyboard(420.0, &snapshot, &chrome);
        assert_eq!(idle.interactive_targets, pressed.interactive_targets);
        assert_ne!(idle.quads, pressed.quads);
        let key = pressed
            .interactive_targets
            .iter()
            .find(|t| t.kind == shift)
            .unwrap();
        assert!(
            pressed
                .quads
                .iter()
                .any(|quad| matches!(quad.shape, QuadShape::Segment { .. })
                    && point_in_rect(quad.rect[0], quad.rect[1], key.rect))
        );
        let labels: Vec<_> = pressed
            .text_sections
            .iter()
            .filter(|section| section.role == TextRole::KeyboardKey)
            .flat_map(|section| &section.layouts)
            .collect();
        assert!(labels.iter().all(|l| !l.truncated));
        assert!(labels.iter().any(|l| l.lines == [ui_language.tr("Space")]));
    }
}
