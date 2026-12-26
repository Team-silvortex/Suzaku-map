#![cfg(feature = "gpu")]

use suzaku_map::{
    ime::{XRTabletImeEngine, gpu::*},
    panel_support::sentence_candidate_style_label,
    ui::UiLanguage,
};

const STYLE_KEYS: [&str; 9] = [
    "Typed",
    "Best",
    "Short",
    "Guided",
    "Expanded",
    "Natural",
    "Polite",
    "Detailed",
    "Alternate",
];

fn scene(
    ui_language: UiLanguage,
    seed: &str,
    candidate: &str,
    preview_style: PreviewStyle,
    width: f32,
    text_scale: DisplayTextScale,
) -> RenderScene {
    let mut engine = XRTabletImeEngine::new(Default::default());
    let mut snapshot = engine.seed(seed);
    // Exercise the unselected candidate description, not the selection-status override.
    snapshot.selected_index = usize::MAX;
    let chrome = PanelChromeState {
        ui_language,
        seed_text: seed.into(),
        input_modes_expanded: true,
        preview_style,
        text_scale,
        sentence_candidates: vec![candidate.into()],
        sentence_candidate_source_indices: vec![7],
        ..Default::default()
    };
    WgpuCandidateRenderer::new(width, 2000.0)
        .build_panel_scene(&snapshot, &chrome, None, None, None, None)
}

fn interface_languages() -> impl Iterator<Item = UiLanguage> {
    // The eight explicit choices are independent of the test runner's locale.
    UiLanguage::ALL
        .into_iter()
        .filter(|language| *language != UiLanguage::System)
}

#[test]
fn candidate_style_keys_have_complete_bundled_resources() {
    let rows = include_str!("../../src/ui/catalog.tsv")
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    for key in STYLE_KEYS {
        let matches = rows.iter().filter(|row| row[0] == key).collect::<Vec<_>>();
        assert_eq!(matches.len(), 1, "one bundled resource for {key}");
        assert_eq!(matches[0].len(), 8, "seven translations for {key}");
        assert!(matches[0].iter().all(|field| !field.is_empty()));
    }
}

#[test]
fn candidate_style_descriptions_translate_program_owned_parameters_in_eight_interfaces() {
    let cases = [
        ("a b", "Short"),
        ("a b c d next suggestion", "Guided"),
        ("a b c d complete sentence", "Expanded"),
        ("a b c d is ready.", "Natural"),
        ("a b c d e please", "Polite"),
        ("a b c d e f g h i j k", "Detailed"),
        ("a b c d e f", "Alternate"),
    ];
    for ui in interface_languages() {
        for (candidate, key) in cases {
            assert_eq!(sentence_candidate_style_label(candidate, false), key);
            let expected = ui
                .tr("sentence {} phrase · tap to commit")
                .replace("{}", ui.tr(key));
            for width in [720.0, 1200.0] {
                let scene = scene(
                    ui,
                    "unrelated draft",
                    candidate,
                    PreviewStyle::Full,
                    width,
                    DisplayTextScale::Medium,
                );
                let metadata = scene
                    .text_sections
                    .iter()
                    .flat_map(|section| &section.layouts)
                    .filter(|layout| layout.role == TextRole::CandidateMeta)
                    .collect::<Vec<_>>();
                assert!(
                    metadata
                        .iter()
                        .any(|layout| layout.lines == [expected.as_str()] && !layout.truncated),
                    "{ui:?}/{key}/{width}: expected {expected:?}, got {metadata:?}"
                );
            }
        }
    }
}

#[test]
fn hero_badges_translate_and_fit_in_eight_interfaces() {
    for ui in interface_languages() {
        for (seed, candidate, key) in [
            ("hello", "hello", "Typed"),
            ("hello", "hello world", "Best"),
        ] {
            for width in [420.0, 720.0, 1200.0] {
                for text_scale in [DisplayTextScale::Medium, DisplayTextScale::Large] {
                    let scene = scene(
                        ui,
                        seed,
                        candidate,
                        PreviewStyle::Compact,
                        width,
                        text_scale,
                    );
                    let badge = scene
                        .text_sections
                        .iter()
                        .find(|section| section.role == TextRole::CandidateMeta)
                        .and_then(|section| section.layouts.first())
                        .expect("hero candidate style badge");
                    assert_eq!(
                        badge.lines,
                        [ui.tr(key)],
                        "{ui:?}/{key}/{width}/{text_scale:?}"
                    );
                    assert!(
                        !badge.truncated,
                        "{ui:?}/{key}/{width}/{text_scale:?}: {badge:?}"
                    );
                    assert!(badge.bounds[0] >= 0.0);
                    assert!(badge.bounds[0] + badge.bounds[2] <= width);
                }
            }
        }
    }
}

#[test]
fn candidate_contents_matching_style_keys_remain_original_in_all_interfaces() {
    for ui in interface_languages() {
        for candidate in STYLE_KEYS {
            // Deliberately use the literal candidate as the draft too. Its badge is
            // application chrome (Typed), but neither payload may be translated.
            let scene = scene(
                ui,
                candidate,
                candidate,
                PreviewStyle::Compact,
                960.0,
                DisplayTextScale::Large,
            );
            for role in [TextRole::InputValue, TextRole::CandidatePrimary] {
                let layouts = scene
                    .text_sections
                    .iter()
                    .flat_map(|section| &section.layouts)
                    .filter(|layout| layout.role == role)
                    .collect::<Vec<_>>();
                assert!(
                    layouts
                        .iter()
                        .any(|layout| layout.lines == [candidate] && !layout.truncated),
                    "{ui:?}/{candidate}/{role:?}: {layouts:?}"
                );
            }
            assert!(
                scene
                    .text_sections
                    .iter()
                    .filter(|section| section.role == TextRole::CandidateMeta)
                    .flat_map(|section| &section.layouts)
                    .any(|layout| layout.lines == [ui.tr("Typed")])
            );
            assert_eq!(
                scene
                    .interactive_targets
                    .iter()
                    .filter_map(|target| match target.kind {
                        InteractionKind::Candidate(index) => Some(index),
                        _ => None,
                    })
                    .collect::<Vec<_>>(),
                [7],
                "localization must preserve the candidate's source index"
            );
        }
    }
}

#[test]
fn folded_highlight_follows_the_selected_source_instead_of_the_first_slot() {
    let mut snapshot = XRTabletImeEngine::new(Default::default()).seed("hel");
    for theme_preset in ThemePreset::ALL {
        for panel_layout_mode in [PanelLayoutMode::FollowCaret, PanelLayoutMode::BottomDock] {
            let chrome = PanelChromeState {
                theme_preset,
                panel_layout_mode,
                input_modes_expanded: false,
                seed_text: "hel".into(),
                sentence_candidates: vec!["hello".into(), "help".into()],
                sentence_candidate_source_indices: vec![0, 5],
                ..Default::default()
            };
            let renderer = WgpuCandidateRenderer::new(720.0, 480.0);
            let [first, second] = [0, 5].map(|index| {
                snapshot.selected_index = index;
                renderer.build_panel_scene(&snapshot, &chrome, None, None, None, None)
            });
            assert_eq!(first.hit_targets, second.hit_targets);
            assert_eq!(first.hit_targets.len(), 2);
            let colors = |scene: &RenderScene, role| {
                scene
                    .text_sections
                    .iter()
                    .filter(|section| section.role == role)
                    .map(|section| section.layouts[0].atlas_glyphs[0].color)
                    .collect::<Vec<_>>()
            };
            for role in [TextRole::CandidatePrimary, TextRole::CandidateMeta] {
                let before = colors(&first, role);
                let after = colors(&second, role);
                assert_eq!(before.len(), 2);
                assert_ne!(before[0], before[1]);
                assert_eq!(after, [before[1], before[0]], "{theme_preset:?}/{role:?}");
            }
        }
    }
}

#[test]
fn compact_cards_show_complete_localized_actions_and_distinguish_preview_from_commit() {
    use std::time::{Duration, Instant};
    let snapshot = XRTabletImeEngine::new(Default::default()).seed("hello");
    for ui in interface_languages() {
        let chrome = PanelChromeState {
            ui_language: ui,
            input_modes_expanded: true,
            preview_style: PreviewStyle::Compact,
            sentence_candidates: vec![
                "hello".into(),
                "hello there".into(),
                "this candidate needs horizontal scrolling ".repeat(8),
                "hello again".into(),
            ],
            sentence_candidate_source_indices: vec![0, 1, 7, 8],
            ..Default::default()
        };
        let render = |scroll| {
            WgpuCandidateRenderer::new(1000.0, 800.0)
                .build_panel_scene(&snapshot, &chrome, scroll, None, None, None)
        };
        let idle = render(None);
        let scrolling = render(Some((7, Instant::now() - Duration::from_secs(1))));
        assert_eq!(idle.hit_targets, scrolling.hit_targets);
        for (scene, action) in [(&idle, "Tap to preview"), (&scrolling, "Tap to commit")] {
            let captions = scene
                .text_sections
                .iter()
                .filter(|s| s.role == TextRole::CandidatePrimary)
                .map(|s| {
                    s.layouts
                        .iter()
                        .find(|l| l.role == TextRole::CandidateMeta)
                        .expect("room for the action")
                })
                .collect::<Vec<_>>();
            assert!(captions.iter().all(|l| !l.truncated), "{ui:?}");
            let caption = &captions[2].lines[0];
            let expected = format!("{} · {}", ui.tr("Detailed"), ui.tr(action));
            if ui == UiLanguage::English {
                assert_eq!(caption, &expected);
            }
            assert!(
                caption == &expected || caption == ui.tr(action),
                "{ui:?}: {caption}"
            );
            if ui != UiLanguage::English {
                assert_ne!(ui.tr(action), action);
            }
        }
    }
}

#[test]
fn expanded_cards_distinguish_committing_the_draft_from_the_selected_sentence() {
    let mut snapshot = XRTabletImeEngine::new(Default::default()).seed("hello");
    snapshot.selected_index = 2;
    let typed = (5, "hello", "Tap to commit as typed");
    let sentence = (2, "hello world", "Tap to commit sentence");
    let renderer = WgpuCandidateRenderer::new(1000.0, 800.0);
    for ui in interface_languages() {
        // Either action can occupy the prominent first card. Keep source indices
        // distinct from both display slots so a remapped click fails the test.
        for cards in [[typed, sentence], [sentence, typed]] {
            let mut chrome = PanelChromeState {
                ui_language: ui,
                input_modes_expanded: true,
                preview_style: PreviewStyle::Compact,
                seed_text: snapshot.seed_text.clone(),
                sentence_candidates: cards.map(|(_, text, _)| text.to_owned()).to_vec(),
                sentence_candidate_source_indices: cards.map(|(index, _, _)| index).to_vec(),
                ..Default::default()
            };
            let idle = renderer.build_panel_scene(&snapshot, &chrome, None, None, None, None);
            let rows = idle
                .text_sections
                .iter()
                .filter(|s| s.role == TextRole::CandidatePrimary)
                .collect::<Vec<_>>();
            assert_eq!(rows.len(), cards.len());
            assert_eq!(idle.hit_targets.len(), cards.len());
            for (slot, (index, text, action)) in cards.into_iter().enumerate() {
                let row = &rows[slot].layouts;
                assert_eq!(row[0].lines, [text]);
                let caption = row
                    .iter()
                    .find(|l| l.role == TextRole::CandidateMeta)
                    .unwrap();
                assert!(!caption.truncated);
                assert_eq!(caption.lines, [ui.tr(action)], "{ui:?}/{slot}");
                if ui != UiLanguage::English {
                    assert_ne!(ui.tr(action), action);
                }
                let kind = InteractionKind::Candidate(index);
                assert_eq!(idle.hit_targets[slot].index, index);
                let [x, y, w, h] = caption.bounds;
                assert_eq!(idle.hit_interaction(x + w * 0.5, y + h * 0.5), Some(kind));
                chrome.hovered_interaction = Some(kind);
                for pressed in [None, Some(kind)] {
                    chrome.pressed_interaction = pressed;
                    let active =
                        renderer.build_panel_scene(&snapshot, &chrome, None, None, None, None);
                    assert_eq!(active.hit_targets, idle.hit_targets);
                    assert_eq!(active.interactive_targets, idle.interactive_targets);
                }
            }
        }
    }
}

#[test]
fn clipped_typed_and_selected_cards_keep_preview_before_commit() {
    use std::time::Instant;
    let mut snapshot = XRTabletImeEngine::new(Default::default()).snapshot();
    snapshot.seed_text = "a long draft with several more words ".repeat(6);
    snapshot.selected_index = 2;
    let renderer = WgpuCandidateRenderer::new(1000.0, 800.0);
    for ui in interface_languages() {
        let chrome = PanelChromeState {
            ui_language: ui,
            input_modes_expanded: true,
            preview_style: PreviewStyle::Compact,
            seed_text: snapshot.seed_text.clone(),
            sentence_candidates: vec![
                "short".into(),
                snapshot.seed_text.clone(),
                format!("{}to finish the sentence.", snapshot.seed_text),
            ],
            sentence_candidate_source_indices: vec![0, 5, 2],
            ..Default::default()
        };
        for scrolling in [None, Some(5), Some(2)] {
            let scroll = scrolling.map(|index| (index, Instant::now()));
            let scene = renderer.build_panel_scene(&snapshot, &chrome, scroll, None, None, None);
            assert_eq!(scene.sentence_candidate_truncated, [5, 2]);
            let captions = scene
                .text_sections
                .iter()
                .filter(|s| s.role == TextRole::CandidatePrimary)
                .skip(1)
                .map(|s| {
                    s.layouts
                        .iter()
                        .find(|l| l.role == TextRole::CandidateMeta)
                        .unwrap()
                })
                .collect::<Vec<_>>();
            assert_eq!(captions.len(), 2);
            for (index, caption) in [5, 2].into_iter().zip(captions) {
                let action = if scrolling == Some(index) {
                    "Tap to commit"
                } else {
                    "Tap to preview"
                };
                assert!(!caption.truncated);
                assert!(
                    caption.lines[0].ends_with(ui.tr(action)),
                    "{ui:?}/{index}: {:?}",
                    caption.lines
                );
            }
        }
    }
}

#[test]
fn large_text_keeps_short_card_actions_in_the_narrow_keyboard_panel() {
    let snapshot = XRTabletImeEngine::new(Default::default()).seed("hello");
    for ui in interface_languages() {
        for width in [420.0, 585.0, 900.0] {
            for candidate_density in [CandidateDensity::Cozy, CandidateDensity::Compact] {
                let chrome = PanelChromeState {
                    ui_language: ui,
                    theme_preset: ThemePreset::Qinglong,
                    input_modes_expanded: true,
                    seed_text: "hello".into(),
                    next_token_candidates: vec!["world".into()],
                    sentence_candidates: ["hello", "hello world", "hello there", "hello everyone"]
                        .map(str::to_owned)
                        .to_vec(),
                    candidate_density,
                    text_scale: DisplayTextScale::Large,
                    preview_style: PreviewStyle::Compact,
                    ..Default::default()
                };
                let height =
                    WgpuCandidateRenderer::new(width, 1.0).preferred_input_panel_height(&chrome);
                let scene = WgpuCandidateRenderer::new(width, height)
                    .build_panel_scene(&snapshot, &chrome, None, None, None, None);
                assert_eq!(scene.hit_targets.len(), 4);
                for (card, section) in scene.hit_targets.iter().zip(
                    scene
                        .text_sections
                        .iter()
                        .filter(|s| s.role == TextRole::CandidatePrimary),
                ) {
                    let primary = &section.layouts[0];
                    assert!(!primary.truncated);
                    let Some(caption) = section
                        .layouts
                        .iter()
                        .find(|l| l.role == TextRole::CandidateMeta)
                    else {
                        panic!(
                            "missing action {ui:?}, {width}, {candidate_density:?}, slot {}",
                            card.index
                        );
                    };
                    assert!(!caption.truncated);
                    let [x, y, w, h] = caption.bounds;
                    let [px, py, pw, ph] = primary.bounds;
                    assert!(
                        x >= px + pw || y >= py + ph,
                        "labels overlap {ui:?}/{width}"
                    );
                    let [cx, cy, cw, ch] = card.rect;
                    assert!(
                        x >= cx && y >= cy && x + w <= cx + cw + 0.01 && y + h <= cy + ch + 0.01
                    );
                }
            }
        }
    }
}
