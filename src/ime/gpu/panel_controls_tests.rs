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
    let hint = &sections[index - 1].layouts[0];
    assert_eq!(hint.role, TextRole::HeaderStatus);
    assert!(!hint.truncated && hint.lines.len() == 1, "{:?}", hint.lines);
    &hint.lines[0]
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
