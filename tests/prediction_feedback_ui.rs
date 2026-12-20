#![cfg(feature = "gpu")]
use suzaku_map::{
    ime::{EngineConfig, XRTabletImeEngine, gpu::*},
    prediction::PredictionError,
    ui::{PredictionNotice, UiLanguage},
};

fn scene(chrome: &PanelChromeState, width: f32) -> RenderScene {
    let mut engine = XRTabletImeEngine::new(EngineConfig::default());
    engine.set_preferences_enabled(false);
    engine.seed("hel");
    WgpuCandidateRenderer::new(width, 600.0).build_panel_scene(
        &engine.snapshot(),
        chrome,
        None,
        None,
        None,
        None,
    )
}

fn assert_title(title: &TextLayout, notice: &PredictionNotice, ui: UiLanguage, width: f32) {
    let full = notice.render(ui);
    let compact: &[&str] = match notice {
        PredictionNotice::Waiting => &["Model pending · Keep typing", "Model pending", "Pending"],
        PredictionNotice::DeepWaiting => &["Deep completion…", "Deep…"],
        PredictionNotice::Received => &["Model reply received", "Reply received", "Replied"],
        PredictionNotice::Suggestion {
            number: Some(_),
            sentence: true,
        } => &["AI sentence · {}", "AI · {}"],
        PredictionNotice::Suggestion {
            number: Some(_),
            sentence: false,
        } => &["AI · {}"],
        PredictionNotice::Suggestion { number: None, .. } => &["AI ready", "AI"],
        PredictionNotice::Unavailable | PredictionNotice::Error(PredictionError::Unavailable) => {
            &["Model unavailable", "Local input", "Local"]
        }
        PredictionNotice::Error(PredictionError::Timeout) => {
            &["Timed out · Local input", "Timed out", "Timeout"]
        }
        PredictionNotice::Error(PredictionError::NoCandidates) => &["No suggestions", "No hits"],
        PredictionNotice::Error(_) => {
            if !title.truncated {
                assert_eq!(title.lines.join(""), full);
            }
            return;
        }
    };
    // Independently lay out each copy variant in the original title slot.
    // A shorter label is only valid if the longer ones would have clipped.
    let scale = (width / 1000.0 * 1.12).clamp(0.9, 2.4);
    let expected = std::iter::once(full)
        .chain(compact.iter().map(|key| match notice {
            PredictionNotice::Suggestion {
                number: Some(n), ..
            } => ui.tr(key).replace("{}", &n.to_string()),
            _ => ui.tr(key).to_owned(),
        }))
        .find(|text| {
            let block = TextBlock {
                text: text.clone(),
                origin: [0.0; 2],
                max_width: width - (24.0 + 244.0) * scale,
                pixel_size: title.bounds[3] / 7.0,
                letter_spacing: -0.042 * scale,
                line_gap: 0.0,
                max_lines: 1,
                color: [1.0; 4],
                align: TextAlign::Left,
                role: TextRole::InputLabel,
            };
            !block.layout().truncated
        })
        .unwrap_or_else(|| panic!("no readable title for {ui:?} {notice:?} {width}"));
    assert!(!title.truncated, "{ui:?} {notice:?} {width}");
    assert_eq!(title.lines, [expected], "{ui:?} {notice:?} {width}");
}

#[test]
fn notices_replace_only_the_existing_single_line_header_without_reflow_or_new_targets() {
    for ui_language in UiLanguage::ALL
        .into_iter()
        .filter(|ui| *ui != UiLanguage::System)
    {
        for width in [320.0, 420.0, 650.0, 900.0] {
            for text_scale in [
                DisplayTextScale::Small,
                DisplayTextScale::Medium,
                DisplayTextScale::Large,
            ] {
                let mut chrome = PanelChromeState {
                    ui_language,
                    text_scale,
                    text_spacing: TextSpacing::Normal,
                    seed_text: "hel".into(),
                    ..Default::default()
                };
                let before = scene(&chrome, width);
                for notice in [
                    PredictionNotice::Waiting,
                    PredictionNotice::DeepWaiting,
                    PredictionNotice::Received,
                    PredictionNotice::Suggestion {
                        number: Some(6),
                        sentence: true,
                    },
                    PredictionNotice::Suggestion {
                        number: Some(1),
                        sentence: false,
                    },
                    PredictionNotice::Suggestion {
                        number: None,
                        sentence: true,
                    },
                    PredictionNotice::Suggestion {
                        number: None,
                        sentence: false,
                    },
                    PredictionNotice::Unavailable,
                    PredictionNotice::Error(PredictionError::Unavailable),
                    PredictionNotice::Error(PredictionError::NoCandidates),
                    PredictionNotice::Error(PredictionError::Timeout),
                    PredictionNotice::Error(PredictionError::MissingCredentials),
                    PredictionNotice::Error(PredictionError::CloudConsentRequired),
                ] {
                    chrome.prediction_notice = Some(notice.clone());
                    let after = scene(&chrome, width);
                    assert_eq!(after.quads, before.quads);
                    assert_eq!(after.interactive_targets, before.interactive_targets);
                    assert_eq!(after.hit_targets, before.hit_targets);
                    assert_eq!(after.labels, before.labels);
                    assert_eq!(after.draft_text, before.draft_text);
                    let header = after
                        .text_sections
                        .iter()
                        .find(|section| section.role == TextRole::InputLabel)
                        .unwrap();
                    let baseline = before
                        .text_sections
                        .iter()
                        .find(|section| section.role == TextRole::InputLabel)
                        .unwrap();
                    assert_eq!(header.layouts.len(), baseline.layouts.len());
                    // The second layout is the editable user draft, not chrome text.
                    assert_eq!(header.layouts[1], baseline.layouts[1]);
                    let title = &header.layouts[0];
                    assert!(title.lines.len() <= 1);
                    assert_eq!(title.bounds[0], baseline.layouts[0].bounds[0]);
                    assert_eq!(title.bounds[1], baseline.layouts[0].bounds[1]);
                    assert_eq!(title.bounds[3], baseline.layouts[0].bounds[3]);
                    assert!(title.bounds[0] >= 0.0 && title.bounds[0] + title.bounds[2] <= width);
                    assert_title(title, &notice, ui_language, width);
                }
            }
        }
    }
}

#[test]
fn deep_waiting_refits_to_the_live_font_in_the_same_viewport() {
    let chrome = PanelChromeState {
        ui_language: UiLanguage::English,
        prediction_notice: Some(PredictionNotice::DeepWaiting),
        text_scale: DisplayTextScale::Large,
        seed_text: "hel".into(),
        ..Default::default()
    };
    let label = |width| {
        let scene = scene(&chrome, width);
        let header = scene
            .text_sections
            .iter()
            .find(|s| s.role == TextRole::InputLabel)
            .unwrap();
        assert!(!header.layouts[0].truncated);
        header.layouts[0].lines.join("")
    };
    let full = "Deep completion · Keep typing";
    assert_eq!(label(320.0), "Deep…");
    assert_eq!(label(420.0), "Deep completion…");
    let narrow = full.chars().map(|ch| (ch, 2.0)).collect();
    with_font_metrics(std::sync::Arc::new(narrow), || {
        assert_eq!(label(420.0), full);
    });
    assert_eq!(label(420.0), "Deep completion…");
    assert_eq!(
        PredictionNotice::DeepWaiting.render(UiLanguage::ChineseSimplified),
        "深度续写 · 可继续输入"
    );
}

#[test]
fn notice_is_not_rendered_in_settings_or_compact_scenes() {
    let baseline = PanelChromeState::default();
    let with_notice = PanelChromeState {
        prediction_notice: Some(PredictionNotice::Error(PredictionError::MissingCredentials)),
        ..baseline.clone()
    };
    let renderer = WgpuCandidateRenderer::new(900.0, 600.0);
    assert_eq!(
        renderer.build_settings_scene(&baseline, None),
        renderer.build_settings_scene(&with_notice, None)
    );
    assert_eq!(
        scene(
            &PanelChromeState {
                compact_mode: true,
                ..baseline
            },
            900.0
        ),
        scene(
            &PanelChromeState {
                compact_mode: true,
                ..with_notice
            },
            900.0
        )
    );
}
