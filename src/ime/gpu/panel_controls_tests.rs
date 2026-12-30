use super::*;
use crate::{ime::XRTabletImeEngine, ui::UiLanguage};
use std::time::{Duration, Instant};

fn panel(width: f32, snapshot: &Snapshot, chrome: &PanelChromeState) -> RenderScene {
    let height = WgpuCandidateRenderer::new(width, 1.0).preferred_input_panel_height(chrome);
    WgpuCandidateRenderer::new(width, height)
        .build_panel_scene(snapshot, chrome, None, None, None, None)
}

fn target(scene: &RenderScene, kind: InteractionKind) -> [f32; 4] {
    scene
        .interactive_targets
        .iter()
        .find(|t| t.kind == kind)
        .unwrap_or_else(|| panic!("no target for {kind:?}"))
        .rect
}

fn assert_owned(scene: &RenderScene, kind: InteractionKind) {
    let [x, y, w, h] = target(scene, kind);
    assert!(w > 0.0 && h > 0.0);
    for px in [x, x + w * 0.5, x + w] {
        for py in [y, y + h * 0.5, y + h] {
            assert_eq!(scene.hit_interaction(px, py), Some(kind), "at {px}, {py}");
        }
    }
}

fn native_header<'a>(scene: &'a RenderScene, counter: &str) -> &'a str {
    let sections = &scene.text_sections;
    let index = sections
        .iter()
        .position(|s| s.role == TextRole::HeaderStatus && s.layouts[0].lines == [counter])
        .expect("page counter");
    let arrows: Vec<_> = sections
        .iter()
        .flat_map(|section| &section.layouts)
        .filter(|layout| layout.role == TextRole::HeaderStatus)
        .flat_map(|layout| &layout.lines)
        .filter(|line| matches!(line.as_str(), "‹" | "›"))
        .map(String::as_str)
        .collect();
    if counter == "1 / 1" {
        assert!(arrows.is_empty(), "one page still shows {arrows:?}");
    } else {
        assert_eq!(arrows, ["‹", "›"]);
    }
    let hint = &sections[index - 1].layouts[0];
    assert_eq!(hint.role, TextRole::HeaderStatus);
    assert!(!hint.truncated && hint.lines.len() == 1, "{:?}", hint.lines);
    &hint.lines[0]
}

#[test]
fn partial_or_misaligned_native_pages_have_no_actionable_slots() {
    let mut snapshot = XRTabletImeEngine::new(Default::default()).snapshot();
    snapshot.seed_text = "hel".into();
    snapshot.selected_index = 6;
    snapshot.candidate_labels = (0..8).map(|i| format!("word{i}")).collect();
    let mut chrome = PanelChromeState {
        native_candidate_page: Some(NativeCandidatePage::new(6, 8, false)),
        sentence_candidates: snapshot.candidate_labels[6..].to_vec(),
        sentence_candidate_source_indices: vec![6, 7],
        ..Default::default()
    };
    let valid = panel(900.0, &snapshot, &chrome);
    for index in [6, 7] {
        target(&valid, InteractionKind::Candidate(index));
    }
    for indices in [
        vec![],
        vec![6],
        vec![6, 6],
        vec![0, 1],
        vec![7, 6],
        vec![6, 8],
        vec![6, 7, 8],
    ] {
        chrome.sentence_candidate_source_indices = indices;
        let scene = panel(900.0, &snapshot, &chrome);
        assert!(scene.hit_targets.is_empty());
        assert!(!scene.interactive_targets.iter().any(|t| matches!(
            t.kind,
            InteractionKind::Candidate(_) | InteractionKind::NativeCandidatePage(_)
        )));
    }
}

#[test]
fn native_list_browse_reaches_the_tail_without_renumbering_or_growing_the_window() {
    let mut snapshot = XRTabletImeEngine::new(Default::default()).snapshot();
    snapshot.selected_index = 0;
    snapshot.candidate_labels = (0..32)
        .map(|index| match index % 4 {
            0 => format!("あしたの予定 {index}"),
            1 => format!("明天 {index}"),
            2 => format!("word {index}"),
            _ => format!("A long continuation {} {index}", "明天".repeat(24)),
        })
        .collect();
    for layout in [PanelLayoutMode::BottomDock, PanelLayoutMode::FollowCaret] {
        for width in [320.0, 520.0, 900.0] {
            let mut chrome = PanelChromeState {
                native_candidate_page: Some(NativeCandidatePage::new(0, 32, false)),
                panel_layout_mode: layout,
                sentence_candidates: snapshot.candidate_labels[..6].to_vec(),
                sentence_candidate_source_indices: (0..6).collect(),
                text_scale: DisplayTextScale::Large,
                ..Default::default()
            };
            let initial = panel(width, &snapshot, &chrome);
            let toggle = target(&initial, InteractionKind::ToggleNativeCandidateList);
            assert!(initial.candidate_viewport.is_none());
            let height = |chrome: &PanelChromeState| {
                WgpuCandidateRenderer::new(width, 1.0).preferred_input_panel_height(chrome)
            };
            let initial_h = height(&chrome);
            chrome.native_candidate_list =
                Some(NativeCandidateList::new(snapshot.candidate_labels.clone()));
            let view = panel(width, &snapshot, &chrome).candidate_viewport.unwrap();
            let mut reached = [false; 32];
            for step in 0..=64 {
                chrome
                    .native_candidate_list
                    .as_mut()
                    .unwrap()
                    .scroll_to(view, step as f32 / 2.0);
                let scene = panel(width, &snapshot, &chrome);
                assert_eq!(initial_h, height(&chrome));
                let view = scene.candidate_viewport.unwrap();
                assert!(view.max_rows > 0.0);
                assert_eq!(
                    target(&scene, InteractionKind::ToggleNativeCandidateList),
                    toggle
                );
                assert!(
                    !scene
                        .interactive_targets
                        .iter()
                        .any(|t| matches!(t.kind, InteractionKind::NativeCandidatePage(_)))
                );
                let [left, top, w, h] = view.rect;
                for hit in &scene.hit_targets {
                    let [x, y, cw, ch] = hit.rect;
                    assert!(x >= left && x + cw <= left + w + 0.01);
                    assert!(y >= top && y + ch <= top + h + 0.01);
                    let (cx, cy) = (x + cw * 0.5, y + ch * 0.5);
                    assert_eq!(scene.hit_test(cx, cy), Some(hit.index));
                    assert_eq!(
                        scene.hit_interaction(cx, cy),
                        Some(InteractionKind::Candidate(hit.index))
                    );
                    if view.offset_rows.fract() == 0.0 {
                        reached[hit.index] = true;
                    }
                }
                if view.offset_rows == view.max_rows {
                    assert_eq!(scene.hit_targets.last().unwrap().index, 31);
                    break;
                }
            }
            assert_eq!(reached, [true; 32]);
            chrome.native_candidate_page.as_mut().unwrap().busy = true;
            let busy = panel(width, &snapshot, &chrome);
            assert!(busy.candidate_viewport.is_none() && busy.hit_targets.is_empty());
            assert!(
                !busy
                    .interactive_targets
                    .iter()
                    .any(|t| t.kind == InteractionKind::ToggleNativeCandidateList)
            );
        }
    }
}

#[test]
fn native_list_keeps_a_full_target_on_a_one_slot_tail_during_pixel_scroll() {
    let mut snapshot = XRTabletImeEngine::new(Default::default()).snapshot();
    snapshot.selected_index = 6;
    snapshot.candidate_labels = (0..7)
        .map(|index| format!("{} {index}", "long suggestion ".repeat(10)))
        .collect();
    for layout in [PanelLayoutMode::FollowCaret, PanelLayoutMode::BottomDock] {
        let mut chrome = PanelChromeState {
            native_candidate_page: Some(NativeCandidatePage::new(6, 7, false)),
            panel_layout_mode: layout,
            sentence_candidates: snapshot.candidate_labels[6..].to_vec(),
            sentence_candidate_source_indices: vec![6],
            native_candidate_list: Some(NativeCandidateList::new(
                snapshot.candidate_labels.clone(),
            )),
            ..Default::default()
        };
        let first = panel(520.0, &snapshot, &chrome);
        assert_eq!(first.hit_targets[0].index, 6);
        // At a half row the gap can leave both labels less than half visible.
        for step in 0..=24 {
            let offset = step as f32 / 4.0;
            chrome
                .native_candidate_list
                .as_mut()
                .unwrap()
                .scroll_to(first.candidate_viewport.unwrap(), offset);
            let scene = panel(520.0, &snapshot, &chrome);
            let view = scene.candidate_viewport.unwrap();
            assert_eq!(scene.hit_targets.len(), 1, "{layout:?} offset {offset}");
            let hit = &scene.hit_targets[0];
            assert_eq!(hit.index, offset.round() as usize);
            assert!(
                (hit.rect[3] - view.rect[3]).abs() < 0.01,
                "{layout:?} offset {offset}"
            );
        }
    }
}

#[test]
fn native_header_tracks_available_slots_and_read_only_pages() {
    let mut snapshot = XRTabletImeEngine::new(Default::default()).snapshot();
    snapshot.seed_text = "hel".into();
    snapshot.candidate_labels = (0..8).map(|i| format!("word{i}")).collect();
    for ui_language in UiLanguage::ALL {
        for panel_layout_mode in [PanelLayoutMode::FollowCaret, PanelLayoutMode::BottomDock] {
            for width in [320.0, 420.0, 1000.0] {
                for (start, total, counter, slots) in [
                    (0, 1, "1 / 1", "1"),
                    (0, 6, "1 / 1", "1–6"),
                    (0, 8, "1 / 2", "1–6"),
                    (6, 7, "2 / 2", "1"),
                    (6, 8, "2 / 2", "1–2"),
                ] {
                    snapshot.selected_index = start;
                    let end = total.min(start + NativeCandidatePage::SIZE);
                    let mut chrome = PanelChromeState {
                        ui_language,
                        panel_layout_mode,
                        seed_text: snapshot.seed_text.clone(),
                        text_scale: DisplayTextScale::Large,
                        native_candidate_page: Some(NativeCandidatePage::new(start, total, false)),
                        sentence_candidate_source_indices: (start..end).collect(),
                        sentence_candidates: snapshot.candidate_labels[start..end].to_vec(),
                        ..Default::default()
                    };
                    let scene = panel(width, &snapshot, &chrome);
                    let hint = native_header(&scene, counter);
                    assert_eq!(hint.split_whitespace().next(), Some(slots), "{hint}");
                    if width == 1000.0 {
                        let actions = ui_language
                            .tr("{} to adopt · Click to commit")
                            .replace("{}", slots);
                        assert!(hint.starts_with(&actions), "{hint}");
                        assert_eq!(hint.contains("PageUp"), start != 0);
                        assert_eq!(hint.contains("PageDown"), end < total);
                    }
                    let first = InteractionKind::Candidate(start);
                    let rect = target(&scene, first);
                    chrome.native_candidate_page.as_mut().unwrap().busy = true;
                    let busy = panel(width, &snapshot, &chrome);
                    let waiting = native_header(&busy, counter);
                    assert!(
                        waiting == ui_language.tr("Waiting for input method")
                            || waiting == ui_language.tr("Waiting"),
                        "{waiting}"
                    );
                    assert!(busy.hit_targets.is_empty());
                    assert!(!busy.interactive_targets.iter().any(|t| matches!(
                        t.kind,
                        InteractionKind::Candidate(_) | InteractionKind::NativeCandidatePage(_)
                    )));
                    assert!(busy.quads.iter().any(|q| q.rect == rect));
                }
            }
        }
    }
}

#[test]
fn native_header_uses_the_configured_page_keys() {
    use crate::ime::shortcuts::{ShortcutAction, ShortcutBindings, ShortcutChord, ShortcutProfile};
    let mut snapshot = XRTabletImeEngine::new(Default::default()).snapshot();
    snapshot.selected_index = 6;
    let bindings = ShortcutBindings::default().with_binding(
        ShortcutAction::NextPage,
        Some(ShortcutChord::parse("Alt+U").unwrap()),
    );
    let chrome = PanelChromeState {
        ui_language: UiLanguage::English,
        native_candidate_page: Some(NativeCandidatePage::new(6, 13, false)),
        sentence_candidate_source_indices: (6..12).collect(),
        sentence_candidates: (6..12).map(|i| format!("word{i}")).collect(),
        native_shortcuts: (ShortcutProfile::HomeRow, bindings),
        ..Default::default()
    };
    let scene = panel(1000.0, &snapshot, &chrome);
    assert_eq!(
        native_header(&scene, "2 / 3"),
        "1–6 to adopt · Click to commit · Alt+H / Alt+U"
    );
}

#[test]
fn keyboard_home_always_has_a_distinct_assistant_target() {
    let snapshot = XRTabletImeEngine::new(Default::default()).snapshot();
    for ui_language in UiLanguage::ALL {
        for panel_layout_mode in [PanelLayoutMode::FollowCaret, PanelLayoutMode::BottomDock] {
            for width in [320.0, 420.0, 640.0, 900.0, 1200.0] {
                for input_modes_expanded in [false, true] {
                    let chrome = PanelChromeState {
                        ui_language,
                        panel_layout_mode,
                        input_modes_expanded,
                        pointer_target_slop_tenths: 120,
                        text_scale: DisplayTextScale::Large,
                        quick_start: Some(QuickStart::Help),
                        ..Default::default()
                    };
                    let scene = panel(width, &snapshot, &chrome);
                    let assistant = InteractionKind::OpenAssistant;
                    assert_owned(&scene, assistant);
                    if !input_modes_expanded {
                        assert_owned(&scene, InteractionKind::SettingsToggle);
                        let [x, y, w, h] = target(&scene, assistant);
                        let end = target(&scene, InteractionKind::SettingsToggle)[0];
                        assert!(x + w < end);
                        assert_eq!(
                            scene.hit_interaction((x + w + end) / 2.0, y + h * 0.5),
                            Some(InteractionKind::DragWindow),
                            "folded {ui_language:?} / {width}"
                        );
                    }
                    let label = scene
                        .text_sections
                        .iter()
                        .filter(|section| section.role == TextRole::ToolButton)
                        .flat_map(|section| &section.layouts)
                        .find(|layout| {
                            let [x, y, w, h] = layout.bounds;
                            scene.hit_interaction(x + w * 0.5, y + h * 0.5) == Some(assistant)
                        })
                        .expect("visible assistant caption");
                    assert!(!label.truncated, "{ui_language:?} / {width}");
                    let full = ui_language.tr("AI Assistant");
                    assert!(label.lines == [full] || label.lines == ["AI"]);
                    if width >= 900.0 {
                        assert_eq!(label.lines, [full]);
                    }
                }
            }
        }
    }
}

#[test]
fn assistant_is_the_only_solid_action_beside_the_active_tool() {
    for theme_preset in ThemePreset::ALL {
        for width in [320.0, 1000.0] {
            let chrome = PanelChromeState {
                theme_preset,
                input_modes_expanded: true,
                active_input_mode: InputMode::Handwriting,
                ..Default::default()
            };
            let theme = PanelTheme::for_preset(theme_preset);
            let metrics = PanelSceneMetrics::new(width, 600.0, 1.0, &chrome, 0, false);
            let strip = toolbar::Toolbar::build(&chrome, &theme, &metrics, 0.0, 1.0);
            let mut accents = Vec::new();
            for quad in strip.quads {
                if quad.color != theme.accent_text || quad.rect[3] != metrics.tool_button_h {
                    continue;
                }
                if let QuadShape::Rounded { stroke, .. } = quad.shape {
                    let [x, y, w, h] = quad.rect;
                    let owner = strip
                        .targets
                        .iter()
                        .find(|t| point_in_rect(x + w * 0.5, y + h * 0.5, t.rect))
                        .unwrap();
                    accents.push((owner.kind, stroke > 0.0));
                }
            }
            assert_eq!(
                accents,
                [
                    (InteractionKind::OpenAssistant, false),
                    (
                        InteractionKind::InputModeButton(InputMode::Handwriting),
                        true
                    ),
                ],
                "{theme_preset:?} at {width}"
            );
        }
    }
}

#[test]
fn expanded_tool_tabs_keep_their_edges_and_localized_names_in_both_layouts() {
    let snapshot = XRTabletImeEngine::new(Default::default()).snapshot();
    for ui_language in UiLanguage::ALL {
        for panel_layout_mode in [PanelLayoutMode::FollowCaret, PanelLayoutMode::BottomDock] {
            for width in [320.0, 420.0, 520.0, 1000.0] {
                for text_scale in [DisplayTextScale::Medium, DisplayTextScale::Large] {
                    let chrome = PanelChromeState {
                        ui_language,
                        input_modes_expanded: true,
                        text_scale,
                        panel_layout_mode,
                        pointer_target_slop_tenths: 120,
                        ..Default::default()
                    };
                    let scene = panel(width, &snapshot, &chrome);
                    let labels = scene
                        .text_sections
                        .iter()
                        .filter(|s| s.role == TextRole::ToolButton)
                        .flat_map(|s| &s.layouts);
                    assert!(
                        labels.clone().all(|l| !l.truncated),
                        "{ui_language:?} / {width}"
                    );
                    for (mode, key) in [
                        (InputMode::VirtualKeyboard, "Keyboard"),
                        (InputMode::Dictation, "Voice"),
                        (InputMode::Handwriting, "Handwriting"),
                        (InputMode::Translation, "Translate"),
                    ] {
                        let kind = InteractionKind::InputModeButton(mode);
                        assert_owned(&scene, kind);
                        if width == 1000.0 {
                            let [x, y, w, h] = labels
                                .clone()
                                .find(|l| l.lines == [ui_language.tr(key)])
                                .unwrap_or_else(|| panic!("missing {key} in {ui_language:?}"))
                                .bounds;
                            assert_eq!(scene.hit_interaction(x + w * 0.5, y + h * 0.5), Some(kind));
                        }
                    }
                    assert_owned(&scene, InteractionKind::SettingsToggle);
                    assert_owned(&scene, InteractionKind::InputModesToggle);
                    let [x, y, w, h] = target(
                        &scene,
                        InteractionKind::InputModeButton(InputMode::Translation),
                    );
                    let end = target(&scene, InteractionKind::SettingsToggle)[0];
                    assert_eq!(
                        scene.hit_interaction((x + w + end) / 2.0, y + h / 2.0),
                        Some(InteractionKind::DragWindow)
                    );
                }
            }
        }
    }
}

#[test]
fn translation_icon_does_not_require_a_cjk_font_on_an_english_panel() {
    let snapshot = XRTabletImeEngine::new(Default::default()).snapshot();
    let chrome = PanelChromeState {
        ui_language: UiLanguage::English,
        input_modes_expanded: true,
        ..Default::default()
    };
    for width in [320.0, 1000.0] {
        let scene = panel(width, &snapshot, &chrome);
        assert_owned(
            &scene,
            InteractionKind::InputModeButton(InputMode::Translation),
        );
        assert!(!scene.atlas_glyphs.iter().any(|glyph| glyph.ch == '文'));
    }
}

#[test]
fn quick_start_has_a_localized_target_between_tools_and_settings() {
    let snapshot = XRTabletImeEngine::new(Default::default()).snapshot();
    let guide = InteractionKind::OpenQuickStart;
    for ui_language in UiLanguage::ALL {
        for panel_layout_mode in [PanelLayoutMode::FollowCaret, PanelLayoutMode::BottomDock] {
            for width in [320.0, 420.0, 1000.0] {
                let chrome = PanelChromeState {
                    ui_language,
                    panel_layout_mode,
                    quick_start: Some(QuickStart::Type('h')),
                    input_modes_expanded: true,
                    pointer_target_slop_tenths: 120,
                    ..Default::default()
                };
                let scene = panel(width, &snapshot, &chrome);
                for kind in [
                    InteractionKind::InputModeButton(InputMode::VirtualKeyboard),
                    InteractionKind::InputModeButton(InputMode::Dictation),
                    InteractionKind::InputModeButton(InputMode::Handwriting),
                    InteractionKind::InputModeButton(InputMode::Translation),
                    guide,
                    InteractionKind::SettingsToggle,
                    InteractionKind::InputModesToggle,
                ] {
                    assert_owned(&scene, kind);
                }
                let [x, y, w, h] = target(&scene, guide);
                let [tx, _, tw, _] = target(
                    &scene,
                    InteractionKind::InputModeButton(InputMode::Translation),
                );
                assert!(tx + tw < x && x + w < target(&scene, InteractionKind::SettingsToggle)[0]);
                assert_eq!(
                    scene.hit_interaction((tx + tw + x) * 0.5, y + h * 0.5),
                    Some(InteractionKind::DragWindow)
                );
                let caption = scene
                    .text_sections
                    .iter()
                    .filter(|section| section.role == TextRole::ToolButton)
                    .flat_map(|section| &section.layouts)
                    .find(|layout| {
                        let [x, y, w, h] = layout.bounds;
                        scene.hit_interaction(x + w * 0.5, y + h * 0.5) == Some(guide)
                    })
                    .expect("visible Quick start label");
                assert!(!caption.truncated);
                let full = ui_language.tr("Quick start");
                assert!(caption.lines == [full] || caption.lines == ["?"]);
                if width == 1000.0 {
                    assert_eq!(caption.lines, [full], "{ui_language:?}");
                }
                for ch in ['h', 'e', 'l'] {
                    assert_owned(
                        &scene,
                        InteractionKind::VirtualKeyboardKey(VirtualKeyboardKey::Character(ch)),
                    );
                }
            }
        }
    }
}

#[test]
fn quick_start_highlights_the_requested_word_without_changing_edit_targets() {
    let snapshot = XRTabletImeEngine::new(Default::default()).seed("hello");
    for panel_layout_mode in [PanelLayoutMode::FollowCaret, PanelLayoutMode::BottomDock] {
        for width in [320.0, 1000.0] {
            let mut chrome = PanelChromeState {
                panel_layout_mode,
                input_modes_expanded: true,
                text_scale: DisplayTextScale::Large,
                seed_text: snapshot.seed_text.clone(),
                caret_index: 5,
                composed_tokens: vec!["hello".into()],
                next_token_candidates: vec!["there".into(), "world".into()],
                sentence_candidates: vec!["hello world".into()],
                sentence_candidate_source_indices: vec![3],
                quick_start: Some(QuickStart::Help),
                ..Default::default()
            };
            let idle = panel(width, &snapshot, &chrome);
            chrome.quick_start = Some(QuickStart::Pick {
                slot: 1,
                word: "world",
            });
            let scene = panel(width, &snapshot, &chrome);
            assert_eq!(idle.interactive_targets, scene.interactive_targets);
            for kind in [
                InteractionKind::OpenQuickStart,
                InteractionKind::SelectNextToken(0),
                InteractionKind::SelectNextToken(1),
                InteractionKind::RewindNextToken,
                InteractionKind::Candidate(3),
                InteractionKind::VirtualKeyboardKey(VirtualKeyboardKey::Backspace),
                InteractionKind::VirtualKeyboardKey(VirtualKeyboardKey::Space),
            ] {
                assert_owned(&scene, kind);
            }
            let highlight = PanelTheme::for_preset(chrome.theme_preset).accent_text;
            for (slot, expected) in [(0, false), (1, true)] {
                let [x, y, w, h] = target(&scene, InteractionKind::SelectNextToken(slot));
                assert_eq!(
                    scene
                        .quads
                        .iter()
                        .any(|q| q.color == highlight
                            && point_in_rect(x + w * 0.5, y + h * 0.5, q.rect)),
                    expected
                );
            }
        }
    }
}

#[test]
fn zoom_drag_is_reachable_on_the_percentage_only() {
    let snapshot = XRTabletImeEngine::new(Default::default()).snapshot();
    for width in [320.0, 420.0, 900.0, 1300.0] {
        for window_scale in [PANEL_SCALE_MIN, 0.8, 1.0, PANEL_SCALE_MAX] {
            let chrome = PanelChromeState {
                window_scale,
                pointer_target_slop_tenths: 120,
                text_scale: DisplayTextScale::Large,
                ..Default::default()
            };
            let scene = panel(width, &snapshot, &chrome);
            let [x, y, w, h] = scene
                .text_sections
                .iter()
                .flat_map(|s| &s.layouts)
                .find(|l| l.lines == [format!("{:.0}%", window_scale * 100.0)])
                .expect("visible zoom")
                .bounds;
            assert_eq!(
                scene.hit_interaction(x + w * 0.5, y + h * 0.5),
                Some(InteractionKind::DragWindowScale)
            );
            let drag = target(&scene, InteractionKind::DragWindowScale);
            let minus = target(
                &panel(width, &snapshot, &PanelChromeState::default()),
                InteractionKind::DecreaseWindowScale,
            );
            assert!(drag[0] + drag[2] < minus[0]);
            assert!(drag[1] + drag[3] <= target(&scene, InteractionKind::SeedInput)[1] + 0.01);
        }
    }
}

#[test]
fn last_word_leaves_undo_in_place_with_a_visible_draft_confirmation() {
    let mut engine = XRTabletImeEngine::new(Default::default());
    let hello = engine.seed("hello");
    let world = engine.seed("hello world");
    for width in [420.0, 585.0, 900.0] {
        let mut chrome = PanelChromeState {
            input_modes_expanded: true,
            ui_language: UiLanguage::English,
            seed_text: "hello".into(),
            next_token_candidates: vec!["world".into()],
            composed_tokens: vec!["hello".into()],
            sentence_candidates: vec!["hello".into(), "hello world".into()],
            ..Default::default()
        };
        let before = panel(width, &hello, &chrome);
        chrome.next_token_candidates.clear();
        chrome.composed_tokens.push("world".into());
        chrome.seed_text = "hello world".into();
        chrome.sentence_candidates.remove(0);
        let after = panel(width, &world, &chrome);
        let back = InteractionKind::RewindNextToken;
        assert_owned(&before, back);
        assert_owned(&after, back);
        let bounds = target(&after, back);
        assert_eq!(target(&before, back), bounds);
        let labels = after
            .text_sections
            .iter()
            .find(|s| s.role == TextRole::NextTokenLabel)
            .expect("draft feedback");
        assert_eq!(labels.layouts[0].lines, ["Draft updated"]);
        for label in &labels.layouts {
            assert!(!label.truncated);
            assert!(label.bounds[0] + label.bounds[2] <= bounds[0]);
        }
    }
}

#[test]
fn word_hint_tracks_the_pointed_chip_and_its_preview_without_moving_controls() {
    let snapshot = XRTabletImeEngine::new(Default::default()).seed("hel");
    let mut chrome = PanelChromeState {
        input_modes_expanded: true,
        ui_language: UiLanguage::English,
        next_token_candidates: vec!["hello".into(), "long suggestion ".repeat(40)],
        composed_tokens: vec!["previous".into()],
        sentence_candidates: vec!["hello".into()],
        ..Default::default()
    };
    let anchor = panel(900.0, &snapshot, &chrome);
    let first = InteractionKind::SelectNextToken(0);
    let second = InteractionKind::SelectNextToken(1);
    let back = InteractionKind::RewindNextToken;
    for (hover, preview, hint) in [
        (InteractionKind::SettingsToggle, None, None),
        (first, None, Some("Tap to edit draft")),
        (second, None, Some("Tap to preview")),
        (second, Some(1), Some("Tap again to edit draft")),
        (first, Some(1), Some("Tap to edit draft")),
        (back, Some(1), Some("Undo last completion")),
    ] {
        chrome.hovered_interaction = Some(hover);
        let height = WgpuCandidateRenderer::new(900.0, 1.0).preferred_input_panel_height(&chrome);
        let scene = WgpuCandidateRenderer::new(900.0, height).build_panel_scene(
            &snapshot,
            &chrome,
            None,
            preview.map(|i| (i, Instant::now())),
            None,
            None,
        );
        let labels = scene
            .text_sections
            .iter()
            .find(|s| s.role == TextRole::NextTokenLabel)
            .expect("word feedback");
        assert_eq!(labels.layouts[0].lines, ["Word suggestions"]);
        assert_eq!(labels.layouts.get(1).map(|l| l.lines[0].as_str()), hint);
        for kind in [first, second, back] {
            assert_eq!(target(&scene, kind), target(&anchor, kind));
        }
    }
}

#[test]
fn six_word_chips_and_undo_remain_reachable_even_below_the_old_wrap_threshold() {
    let snapshot = XRTabletImeEngine::new(Default::default()).seed("hel");
    for width in [320.0, 420.0, 520.0, 570.0, 980.0] {
        for input_modes_expanded in [false, true] {
            for panel_layout_mode in [PanelLayoutMode::FollowCaret, PanelLayoutMode::BottomDock] {
                let chrome = PanelChromeState {
                    input_modes_expanded,
                    panel_layout_mode,
                    pointer_target_slop_tenths: 120,
                    next_token_candidates: [
                        "hello",
                        "help",
                        "helpful",
                        "帮助",
                        "こんばんは",
                        "extraordinarily long suggestion",
                    ]
                    .map(str::to_owned)
                    .to_vec(),
                    composed_tokens: vec!["previous words".into()],
                    sentence_candidates: vec!["hello".into(), "hello world".into()],
                    text_scale: DisplayTextScale::Large,
                    ..Default::default()
                };
                let scene = panel(width, &snapshot, &chrome);
                assert_owned(&scene, InteractionKind::RewindNextToken);
                for i in 0..6 {
                    assert_owned(&scene, InteractionKind::SelectNextToken(i));
                }
                for i in 0..2 {
                    assert_owned(&scene, InteractionKind::Candidate(i));
                }
                assert!(
                    scene
                        .text_sections
                        .iter()
                        .filter(|s| s.role == TextRole::NextTokenChip)
                        .flat_map(|s| &s.layouts)
                        .all(|l| !l.lines[0].starts_with(|c: char| c.is_ascii_digit()))
                );
            }
        }
    }
}

#[test]
fn folded_shortcut_stays_visible_as_long_text_scrolls_and_hero_text_clears_the_badge() {
    let snapshot = XRTabletImeEngine::new(Default::default()).seed("hello");
    let mut chrome = PanelChromeState {
        input_modes_expanded: false,
        sentence_candidates: vec!["hello world ".repeat(15)],
        preview_style: PreviewStyle::Compact,
        ..Default::default()
    };
    for expanded in [false, true] {
        chrome.input_modes_expanded = expanded;
        let render = |scroll| {
            WgpuCandidateRenderer::new(420.0, 680.0)
                .build_panel_scene(&snapshot, &chrome, scroll, None, None, None)
        };
        let idle = render(None);
        let scrolled = render(Some((0, Instant::now() - Duration::from_millis(1200))));
        let badge = |s: &RenderScene| {
            s.text_sections
                .iter()
                .find(|s| s.role == TextRole::CandidateMeta)
                .unwrap()
                .layouts[0]
                .clone()
        };
        let fixed = badge(&idle);
        assert_eq!(fixed, badge(&scrolled));
        if !expanded {
            assert_eq!(fixed.lines, ["1"]);
        }
        for scene in [&idle, &scrolled] {
            let primary = scene
                .text_sections
                .iter()
                .find(|s| s.role == TextRole::CandidatePrimary)
                .unwrap()
                .layouts[0]
                .bounds;
            assert!(
                primary[0] + primary[2] <= fixed.bounds[0]
                    || fixed.bounds[0] + fixed.bounds[2] <= primary[0]
            );
        }
    }
}
