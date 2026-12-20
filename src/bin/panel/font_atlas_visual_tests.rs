//! Opt-in GPU readback of synthetic input and assistant scenes through the panel shaders and atlas.
//! Does not capture the desktop, activate an IME, read live text or request a model.
use super::*;
use crate::render::{PanelVertex, TextVertex, build_frame_vertices};
use suzaku_map::ime::gpu::{
    DisplayTextScale, InputMode, PanelChromeState, SettingsCategory, ThemePreset,
    WgpuCandidateRenderer,
};
use suzaku_map::ime::{EngineConfig, XRTabletImeEngine};
use suzaku_map::ui::{PredictionNotice, UiLanguage};
use wgpu::util::DeviceExt;

#[derive(Clone, Copy, Debug, PartialEq)]
enum PreviewKind {
    Panel,
    Orb,
    Settings,
    Assistant(AssistantCase),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum AssistantCase {
    Review,
    Refocused,
    Editing,
    Edited,
    Saving,
    Failed,
}

impl AssistantCase {
    fn scene(self, size: [u32; 2], chrome: &PanelChromeState) -> suzaku_map::ime::gpu::RenderScene {
        use crate::assistant::AssistantControl;
        use crate::assistant_view::{AssistantUiAction, AssistantView, ModelField};
        use suzaku_map::{
            assistant::AssistantConfig,
            model::{DEFAULT_LOCAL_ENDPOINT, ModelConnection, ModelProtocol, ModelScope},
        };

        // Use the real view and review logic without a settings store or model runtime.
        let mut view = AssistantView::new();
        let config = AssistantConfig {
            enabled: true,
            connection: Some(ModelConnection {
                scope: ModelScope::Local,
                protocol: ModelProtocol::Ollama,
                endpoint: DEFAULT_LOCAL_ENDPOINT.into(),
                model: "suzaku-demo".into(),
                api_key_env: None,
            }),
            ..Default::default()
        };
        view.set_model_state(&config, false);
        view.set_storage_state("Assistant settings saved", false);
        let (caption, action) = if self == Self::Review {
            let mut control = AssistantControl::default();
            control.enabled = true;
            control.prepare("/completion deep").unwrap();
            let review = control.settings_review(chrome, true).unwrap();
            view.add_message("user", "/completion deep");
            view.set_plan(control.plan_preview().as_deref());
            view.set_settings_review(Some(review));
            view.set_status(control.status.unwrap());
            (
                "Use deep completion",
                AssistantUiAction::ConfirmSettings(review),
            )
        } else if matches!(self, Self::Refocused | Self::Editing) {
            view.set_panel_available(true);
            view.focus_composer();
            assert!(view.append("请把这段话改得自然一些。"));
            assert!(view.edit_key(winit::keyboard::KeyCode::ArrowLeft));
            view.blur_editor();
            if self == Self::Editing {
                view.scene(size, chrome);
                view.presented();
                assert_eq!(
                    view.tab_target(false),
                    Some(AssistantUiAction::FocusComposer)
                );
                view.focus_composer();
                ("Send", AssistantUiAction::Prepare)
            } else {
                ("Tab to edit", AssistantUiAction::FocusComposer)
            }
        } else {
            view.toggle_model_settings();
            view.focus_model_field(ModelField::Model);
            assert!(view.append("-v2"));
            let edited = view.model_connection_draft().unwrap();
            let caption = if self == Self::Edited {
                "Changes not applied"
            } else {
                // The connection changes in memory before the write is acknowledged.
                view.set_model_state(
                    &AssistantConfig {
                        connection: Some(edited),
                        ..config
                    },
                    false,
                );
                let status = if self == Self::Saving {
                    "Saving assistant settings"
                } else {
                    "Assistant settings I/O failed; saved state is unconfirmed"
                };
                view.set_storage_state(status, self == Self::Saving);
                status
            };
            (caption, AssistantUiAction::ApplyModelSettings)
        };
        let scene = view.scene(size, chrome);
        view.presented();
        assert_eq!(
            view.test_action_rect(action).is_some(),
            self != Self::Saving,
            "{self:?} at {size:?} must expose only currently usable actions"
        );
        let compact = |s: &str| s.split_whitespace().collect::<String>();
        let expected = compact(chrome.ui_language.tr(caption));
        assert!(
            scene
                .text_sections
                .iter()
                .flat_map(|s| &s.layouts)
                .any(|label| {
                    !label.truncated && compact(&label.lines.concat()).contains(&expected)
                }),
            "{self:?} at {size:?} must show {caption}"
        );
        scene
    }
}

fn write_bitmap(
    path: &std::path::Path,
    width: u32,
    height: u32,
    stride: u32,
    rgba: &[u8],
    floating: bool,
) {
    let mut bytes = vec![0; 54 + (width * height * 4) as usize];
    bytes[..2].copy_from_slice(b"BM");
    let length = bytes.len() as u32;
    bytes[2..6].copy_from_slice(&length.to_le_bytes());
    bytes[10..14].copy_from_slice(&54u32.to_le_bytes());
    bytes[14..18].copy_from_slice(&40u32.to_le_bytes());
    bytes[18..22].copy_from_slice(&(width as i32).to_le_bytes());
    bytes[22..26].copy_from_slice(&(-(height as i32)).to_le_bytes());
    bytes[26..28].copy_from_slice(&1u16.to_le_bytes());
    bytes[28..30].copy_from_slice(&32u16.to_le_bytes());
    for y in 0..height as usize {
        for x in 0..width as usize {
            let preview_background = suzaku_map::ime::gpu::srgb_color(if floating {
                if (x / 16 + y / 16) % 2 == 0 {
                    0xD2D9E2
                } else {
                    0xE8EDF3
                }
            } else {
                0xF5EEE7
            });
            let source = y * stride as usize + x * 4;
            let dest = 54 + (y * width as usize + x) * 4;
            // Floating previews use a checkerboard to make exterior alpha visible.
            // The raw GPU alpha is asserted separately before compositing this preview.
            let alpha = rgba[source + 3] as f32 / 255.0;
            for channel in 0..3 {
                let value = rgba[source + channel] as f32 / 255.0;
                let linear = if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                };
                let composite = linear + preview_background[channel] * (1.0 - alpha);
                let encoded = if composite <= 0.0031308 {
                    composite * 12.92
                } else {
                    1.055 * composite.powf(1.0 / 2.4) - 0.055
                };
                bytes[dest + 2 - channel] = (encoded.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            bytes[dest + 3] = 255;
        }
    }
    std::fs::write(path, bytes).unwrap();
}

#[cfg(target_os = "linux")]
fn locale_switches_keep_shared_files_but_refresh_the_face(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    bindings: &wgpu::BindGroupLayout,
) {
    let mut atlas = create_font_atlas(
        device,
        queue,
        bindings,
        FontFaceChoice::Auto,
        TextSmoothing::Sharp,
        "en",
    );
    let glyphs = |text: &str| {
        text.chars()
            .map(|ch| AtlasGlyph {
                ch,
                rect: [0.0, 0.0, 18.0, 18.0],
                color: [1.0; 4],
                clip_rect: None,
            })
            .collect::<Vec<_>>()
    };
    let latin = glyphs("Suzaku");
    atlas.ensure_glyphs(queue, "en", &latin);
    let before = atlas.uploads;
    let primary_only = atlas.resolver.deferred.is_some();
    atlas.ensure_glyphs(queue, "ja", &latin);
    assert!(atlas.uses_japanese_face());
    if primary_only {
        assert_eq!(atlas.uploads, before, "standalone primary was re-uploaded");
    }

    // u and õ share a lookup slot. Neither a collision nor a changed height
    // may hide an upload, even when earlier letters are already cached.
    let mut mixed = glyphs("uuõu");
    mixed[3].rect[3] = 24.0;
    atlas.ensure_glyphs(queue, "ja", &mixed);
    let uploaded = atlas.uploads;
    for key in mixed.iter().filter_map(RasterKey::for_glyph) {
        assert!(atlas.uv_map.contains_key(&key));
    }
    atlas.ensure_glyphs(queue, "ja", &mixed);
    assert_eq!(atlas.uploads, uploaded);

    let han = glyphs("骨直令");
    atlas.ensure_glyphs(queue, "ja", &han);
    let before = atlas.uploads;
    let files: HashMap<_, _> = atlas
        .resolver
        .loaded
        .iter()
        .filter_map(|(&index, font)| {
            Some((
                atlas.resolver.sources[index].path.clone(),
                Arc::downgrade(&font.as_ref()?.bytes),
            ))
        })
        .collect();
    atlas.ensure_glyphs(queue, "zh-Hans", &han);
    assert!(!atlas.uses_japanese_face());
    assert!(
        atlas.uploads > before,
        "different CJK faces require new rasters"
    );
    assert_eq!(atlas.visible_missing, 0);
    for (&index, font) in &atlas.resolver.loaded {
        if let Some(font) = font
            && let Some(bytes) = files.get(&atlas.resolver.sources[index].path)
        {
            assert!(
                Weak::ptr_eq(bytes, &Arc::downgrade(&font.bytes)),
                "shared font file reread on locale switch"
            );
        }
    }
    // Even if the same TTC supplies both faces, the selected ink should now
    // match a fresh SC resolver, not the previous Japanese outline.
    let mut fresh = FontResolver::new(FontFaceChoice::Auto, false);
    for key in han.iter().filter_map(RasterKey::for_glyph) {
        let expected = GlyphFont::resolve(&mut fresh, key.ch).rasterize(key);
        let actual = atlas.fonts[&key.ch].rasterize(key);
        assert_eq!(
            (actual.width, actual.height, actual.offset),
            (expected.width, expected.height, expected.offset)
        );
        assert_eq!(actual.bytes, expected.bytes);
    }

    // An unavailable character still has a cached placeholder. Its diagnostic
    // follows the visible text, even if we alternate between the same frames.
    atlas.ensure_glyphs(queue, "zh-Hans", &latin);
    let mut unavailable = glyphs("u\u{10ffff}\u{10ffff}");
    unavailable[2].rect[3] = 24.0;
    atlas.ensure_glyphs(queue, "zh-Hans", &unavailable);
    assert_eq!(atlas.visible_missing, 1);
    let uploads = atlas.uploads;
    for _ in 0..2 {
        let builds = atlas.visible_set_builds;
        atlas.ensure_glyphs(queue, "zh-Hans", &latin);
        assert_eq!(atlas.visible_missing, 0);
        assert_eq!(
            atlas.visible_set_builds, builds,
            "an offscreen missing glyph forced a visible set rebuild"
        );
        atlas.ensure_glyphs(queue, "zh-Hans", &unavailable);
        assert_eq!(atlas.visible_missing, 1);
        assert_eq!(atlas.uploads, uploads);
    }
}

#[test]
#[ignore = "requires a GPU adapter and an installed CJK font; optional SUZAKU_GLYPH_QA_DIR writes synthetic BMPs"]
fn multilingual_candidates_render_through_the_gpu_without_question_mark_fallback() {
    pollster::block_on(async {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            })
            .await
            .expect("GPU adapter");
        println!("Rendering adapter: {:?}", adapter.get_info());
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .unwrap();
        device.push_error_scope(wgpu::ErrorFilter::Validation);
        let bindings = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        #[cfg(target_os = "linux")]
        locale_switches_keep_shared_files_but_refresh_the_face(&device, &queue, &bindings);
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let pipelines: Vec<_> = [(crate::SHADER, false), (crate::TEXT_SHADER, true)]
            .into_iter()
            .map(|(source, text)| {
                let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: None,
                    source: wgpu::ShaderSource::Wgsl(source.into()),
                });
                let bind_groups = if text { vec![&bindings] } else { vec![] };
                let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: None,
                    bind_group_layouts: &bind_groups,
                    push_constant_ranges: &[],
                });
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: None,
                    layout: Some(&layout),
                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some("vs_main"),
                        buffers: &[if text {
                            TextVertex::desc()
                        } else {
                            PanelVertex::desc()
                        }],
                        compilation_options: Default::default(),
                    },
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some("fs_main"),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                        compilation_options: Default::default(),
                    }),
                    multiview: None,
                    cache: None,
                })
            })
            .collect();
        let keyboard_cases = [
            ("zh-Hans", "nihao", FontFaceChoice::Auto, 1.0, true),
            ("en", "hel", FontFaceChoice::Auto, 1.0, true),
            ("en", "hel", FontFaceChoice::Auto, 1.0, false),
            ("en", "hel", FontFaceChoice::Auto, 0.75, false),
            (
                "en",
                "Wiil  90%  + − × …",
                FontFaceChoice::Monaco,
                0.9,
                false,
            ),
            ("en", "hel", FontFaceChoice::Auto, 1.25, true),
            ("en", "hel", FontFaceChoice::Auto, 1.5, false),
            ("ja", "nihongo", FontFaceChoice::Monaco, 1.0, true),
            ("zh-Hans", "nihaoshijie", FontFaceChoice::Monaco, 2.5, true),
            ("ja", "nihongo", FontFaceChoice::Monaco, 1.0, false),
        ]
        .into_iter()
        .map(|(language, seed, face, scale, expanded)| {
            (
                language,
                seed,
                face,
                scale,
                expanded,
                InputMode::VirtualKeyboard,
                suzaku_map::ime::gpu::DisplayTextScale::Medium,
            )
        });
        let handwriting_cases = [0.42, 0.9, 1.5, 2.5].into_iter().flat_map(|scale| {
            [
                suzaku_map::ime::gpu::DisplayTextScale::Medium,
                suzaku_map::ime::gpu::DisplayTextScale::Large,
            ]
            .into_iter()
            .map(move |text_scale| {
                (
                    "en",
                    "hel",
                    FontFaceChoice::Auto,
                    scale,
                    true,
                    InputMode::Handwriting,
                    text_scale,
                )
            })
        });
        let editor_cases = [0.42, 0.85].into_iter().map(|scale| {
            (
                "en",
                "Wi  hello  你好 日本語  a long editable phrase with repeated spaces  at the end",
                FontFaceChoice::Auto,
                scale,
                false,
                InputMode::VirtualKeyboard,
                suzaku_map::ime::gpu::DisplayTextScale::Large,
            )
        });
        let panel_cases = keyboard_cases
            .chain(handwriting_cases)
            .chain(editor_cases)
            .map(|case| (case, PreviewKind::Panel, ThemePreset::Suzaku));
        let extra_cases = [
            (PreviewKind::Orb, 0.096, ThemePreset::Suzaku),
            (PreviewKind::Orb, 0.144, ThemePreset::Suzaku),
            (PreviewKind::Orb, 0.096, ThemePreset::DeviceDark),
            (PreviewKind::Orb, 0.096, ThemePreset::HighContrast),
            (PreviewKind::Settings, 0.64, ThemePreset::Suzaku),
            (PreviewKind::Panel, 0.75, ThemePreset::Suzaku),
            (PreviewKind::Orb, 0.096, ThemePreset::Baihu),
            (PreviewKind::Orb, 0.144, ThemePreset::Baihu),
            (PreviewKind::Settings, 0.64, ThemePreset::Baihu),
            (PreviewKind::Panel, 0.75, ThemePreset::Baihu),
            (PreviewKind::Orb, 0.096, ThemePreset::Qinglong),
            (PreviewKind::Orb, 0.144, ThemePreset::Qinglong),
            (PreviewKind::Settings, 0.64, ThemePreset::Qinglong),
            (PreviewKind::Panel, 0.75, ThemePreset::Qinglong),
            (PreviewKind::Orb, 0.096, ThemePreset::Xuanwu),
            (PreviewKind::Orb, 0.144, ThemePreset::Xuanwu),
            (PreviewKind::Settings, 0.64, ThemePreset::Xuanwu),
            (PreviewKind::Panel, 0.75, ThemePreset::Xuanwu),
        ]
        .into_iter()
        .map(|(kind, scale, theme)| {
            (
                (
                    "en",
                    "hello",
                    FontFaceChoice::Auto,
                    scale,
                    true,
                    InputMode::Dictation,
                    suzaku_map::ime::gpu::DisplayTextScale::Medium,
                ),
                kind,
                theme,
            )
        });
        let guardian_cases = [
            ThemePreset::Baihu,
            ThemePreset::Qinglong,
            ThemePreset::Xuanwu,
        ]
        .into_iter()
        .flat_map(|theme| {
            [
                ("en", "hello", false, InputMode::VirtualKeyboard),
                ("en", "hello", true, InputMode::VirtualKeyboard),
                ("zh", "nihao", false, InputMode::VirtualKeyboard),
                ("ja", "konnichiha", false, InputMode::VirtualKeyboard),
                ("en", "hello", true, InputMode::Handwriting),
            ]
            .into_iter()
            .map(move |(language, seed, expanded, mode)| {
                (
                    (
                        language,
                        seed,
                        FontFaceChoice::Auto,
                        0.52,
                        expanded,
                        mode,
                        suzaku_map::ime::gpu::DisplayTextScale::Medium,
                    ),
                    PreviewKind::Panel,
                    theme,
                )
            })
        });
        let mut checked_eviction = false;
        let mut checked_size_reuse = false;
        let floating_cases = [
            ThemePreset::Suzaku,
            ThemePreset::Baihu,
            ThemePreset::Qinglong,
            ThemePreset::Xuanwu,
        ]
        .into_iter()
        .flat_map(|theme| {
            [
                (
                    PreviewKind::Panel,
                    0.72,
                    "",
                    true,
                    InputMode::VirtualKeyboard,
                ),
                (PreviewKind::Panel, 0.9, "hel", true, InputMode::Handwriting),
                (
                    PreviewKind::Panel,
                    0.52,
                    "hel",
                    false,
                    InputMode::VirtualKeyboard,
                ),
                (PreviewKind::Settings, 0.52, "", true, InputMode::Dictation),
                (PreviewKind::Settings, 0.64, "", true, InputMode::Dictation),
            ]
            .into_iter()
            .map(move |(kind, scale, seed, expanded, mode)| {
                (
                    (
                        "en",
                        seed,
                        FontFaceChoice::Monaco,
                        scale,
                        expanded,
                        mode,
                        suzaku_map::ime::gpu::DisplayTextScale::Medium,
                    ),
                    kind,
                    theme,
                    true,
                )
            })
        });
        let settings_cases = SettingsCategory::ALL.into_iter().flat_map(|category| {
            [
                (0.4, DisplayTextScale::Large),
                (0.62, DisplayTextScale::Medium),
                (0.96, DisplayTextScale::Medium),
            ]
            .into_iter()
            .map(move |(scale, text_scale)| {
                (
                    (
                        "en",
                        "",
                        FontFaceChoice::Monaco,
                        scale,
                        true,
                        InputMode::Dictation,
                        text_scale,
                    ),
                    PreviewKind::Settings,
                    ThemePreset::Suzaku,
                    true,
                    category,
                )
            })
        });
        let translation_cases = [
            (0.42, DisplayTextScale::Large),
            (0.72, DisplayTextScale::Medium),
            (1.25, DisplayTextScale::Medium),
        ]
        .into_iter()
        .map(|(scale, text_scale)| {
            (
                (
                    "en",
                    "Hello, how are you?",
                    FontFaceChoice::Monaco,
                    scale,
                    true,
                    InputMode::Translation,
                    text_scale,
                ),
                PreviewKind::Panel,
                ThemePreset::Suzaku,
                true,
                SettingsCategory::Appearance,
            )
        });
        let localized_cases = suzaku_map::ui::UiLanguage::ALL
            .into_iter()
            .skip(1)
            .flat_map(|ui_language| {
                [
                    (
                        0.42,
                        DisplayTextScale::Large,
                        PreviewKind::Settings,
                        InputMode::VirtualKeyboard,
                    ),
                    (
                        0.62,
                        DisplayTextScale::Medium,
                        PreviewKind::Settings,
                        InputMode::VirtualKeyboard,
                    ),
                    (
                        0.72,
                        DisplayTextScale::Medium,
                        PreviewKind::Panel,
                        InputMode::Translation,
                    ),
                    (
                        0.42,
                        DisplayTextScale::Large,
                        PreviewKind::Panel,
                        InputMode::VirtualKeyboard,
                    ),
                    (
                        0.96,
                        DisplayTextScale::Medium,
                        PreviewKind::Panel,
                        InputMode::VirtualKeyboard,
                    ),
                    (
                        0.42,
                        DisplayTextScale::Large,
                        PreviewKind::Panel,
                        InputMode::Dictation,
                    ),
                    (
                        0.96,
                        DisplayTextScale::Medium,
                        PreviewKind::Panel,
                        InputMode::Dictation,
                    ),
                    (
                        0.42,
                        DisplayTextScale::Large,
                        PreviewKind::Panel,
                        InputMode::Handwriting,
                    ),
                    (
                        0.96,
                        DisplayTextScale::Medium,
                        PreviewKind::Panel,
                        InputMode::Handwriting,
                    ),
                ]
                .into_iter()
                .map(move |(scale, text_scale, kind, mode)| {
                    (
                        (
                            (
                                "en",
                                "Settings",
                                FontFaceChoice::Monaco,
                                scale,
                                true,
                                mode,
                                text_scale,
                            ),
                            kind,
                            ThemePreset::Suzaku,
                            true,
                            SettingsCategory::Appearance,
                        ),
                        ui_language,
                    )
                })
            });
        // A slow model leaves the actual IBus page available. Exercise the
        // title and the page hints together with the installed font metrics.
        let native_cases = [
            (
                "en",
                "hel",
                0.32,
                UiLanguage::English,
                PredictionNotice::Suggestion {
                    number: Some(2),
                    sentence: true,
                },
            ),
            (
                "zh-Hans",
                "nihao",
                0.72,
                UiLanguage::ChineseSimplified,
                PredictionNotice::Suggestion {
                    number: Some(3),
                    sentence: true,
                },
            ),
            (
                "ja",
                "nihongo",
                0.42,
                UiLanguage::Japanese,
                PredictionNotice::Suggestion {
                    number: Some(2),
                    sentence: false,
                },
            ),
            (
                "zh-Hans",
                "nihao",
                0.72,
                UiLanguage::ChineseSimplified,
                PredictionNotice::DeepWaiting,
            ),
            (
                "en",
                "hel",
                0.32,
                UiLanguage::English,
                PredictionNotice::DeepWaiting,
            ),
            (
                "ja",
                "nihongo",
                0.42,
                UiLanguage::Japanese,
                PredictionNotice::Unavailable,
            ),
            (
                "en",
                "hel",
                0.72,
                UiLanguage::English,
                PredictionNotice::Error(suzaku_map::prediction::PredictionError::Timeout),
            ),
        ]
        .into_iter()
        .map(|(language, seed, scale, ui, notice)| {
            let case = (
                language,
                seed,
                FontFaceChoice::Auto,
                scale,
                false,
                InputMode::VirtualKeyboard,
                DisplayTextScale::Medium,
            );
            (
                (
                    case,
                    PreviewKind::Panel,
                    ThemePreset::Suzaku,
                    true,
                    SettingsCategory::Appearance,
                ),
                ui,
                Some(notice),
            )
        });
        let assistant_cases = [
            (
                AssistantCase::Refocused,
                0.64,
                UiLanguage::ChineseSimplified,
            ),
            (AssistantCase::Editing, 0.64, UiLanguage::ChineseSimplified),
            (AssistantCase::Review, 0.64, UiLanguage::ChineseSimplified),
            (AssistantCase::Edited, 0.64, UiLanguage::ChineseSimplified),
            (AssistantCase::Saving, 0.64, UiLanguage::ChineseSimplified),
            (AssistantCase::Failed, 0.64, UiLanguage::ChineseSimplified),
            (AssistantCase::Failed, 0.42, UiLanguage::English),
        ]
        .into_iter()
        .map(|(sample, scale, ui)| {
            let case = (
                "en",
                "",
                FontFaceChoice::Auto,
                scale,
                false,
                InputMode::VirtualKeyboard,
                DisplayTextScale::Medium,
            );
            (
                (
                    case,
                    PreviewKind::Assistant(sample),
                    ThemePreset::Suzaku,
                    false,
                    SettingsCategory::Appearance,
                ),
                ui,
                None,
            )
        });
        let cases = panel_cases
            .chain(extra_cases)
            .chain(guardian_cases)
            .map(|(case, kind, theme)| (case, kind, theme, false))
            .chain(floating_cases)
            .map(|(case, kind, theme, floating)| {
                (case, kind, theme, floating, SettingsCategory::Appearance)
            })
            .chain(settings_cases)
            .chain(translation_cases)
            .map(|case| (case, suzaku_map::ui::UiLanguage::English))
            .chain(localized_cases)
            .map(|(case, ui)| (case, ui, None))
            .chain(native_cases)
            .chain(assistant_cases);
        for (
            (
                (language, seed, face, scale, expanded, mode, text_scale),
                preview_kind,
                theme,
                floating,
                settings_category,
            ),
            ui_language,
            native_notice,
        ) in cases
        {
            let width = (1000.0 * scale) as u32;
            let mut engine = XRTabletImeEngine::new(EngineConfig {
                default_language: language.into(),
                ..Default::default()
            });
            if native_notice.is_some() {
                engine.enable_ibus_candidate_mix();
            }
            let snapshot = engine.seed(seed);
            if language != "en" {
                assert!(
                    snapshot.candidate_labels[0]
                        .chars()
                        .any(|ch| unicode_width::UnicodeWidthChar::width(ch) == Some(2)),
                    "CJK QA must exercise actual converted candidates"
                );
            }
            let previews = suzaku_map::panel_support::composition_candidate_previews(
                seed,
                language,
                engine.candidates(),
                6,
                4,
            );
            let (source_indices, candidates) = previews.sentences.into_iter().unzip();
            let mut chrome = PanelChromeState {
                compact_mode: false,
                input_modes_expanded: expanded,
                active_input_mode: mode,
                text_scale,
                theme_preset: theme,
                ui_language,
                hide_system_titlebar: floating,
                settings_open: preview_kind == PreviewKind::Settings,
                settings_category,
                translation: if mode == InputMode::Translation {
                    suzaku_map::ime::gpu::TranslationView {
                        phase:suzaku_map::ime::gpu::TranslationPhase::Ready,
                        text:"你好，最近怎么样？\nこんにちは。안녕하세요! Hello! ¡Hola! Bonjour! Guten Tag! Olá!".into(),
                        ..Default::default()
                    }
                } else {
                    Default::default()
                },
                voice_backend_label: "Local speech".into(),
                voice_transcript: "Hello, welcome to Suzaku.".into(),
                handwriting_candidates: vec!["O".into(), "A".into()],
                handwriting_hint: "Try a clearer trace, undo a stroke, or tap Clear.".into(),
                seed_text: seed.into(),
                input_focused: seed.chars().count() > 40,
                caret_index: seed.chars().count(),
                sentence_candidates: candidates,
                sentence_candidate_source_indices: source_indices,
                next_token_candidates: previews
                    .next_tokens
                    .into_iter()
                    .map(|edit| edit.label)
                    .collect(),
                font_face: face,
                text_smoothing: if face == FontFaceChoice::Monaco {
                    TextSmoothing::Sharp
                } else {
                    TextSmoothing::Smooth
                },
                window_scale: scale,
                ..Default::default()
            };
            if let Some(notice) = native_notice {
                use suzaku_map::ime::{
                    gpu::NativeCandidatePage, presentation::native_display_label_for_seed,
                };
                chrome.prediction_notice = Some(notice);
                chrome.native_candidate_page = Some(NativeCandidatePage::new(
                    0,
                    engine.candidates().len(),
                    false,
                ));
                chrome.window_scale = 1.0;
                chrome.next_token_candidates.clear();
                (
                    chrome.sentence_candidate_source_indices,
                    chrome.sentence_candidates,
                ) = engine
                    .candidates()
                    .iter()
                    .take(NativeCandidatePage::SIZE)
                    .enumerate()
                    .map(|(index, c)| {
                        (
                            index,
                            native_display_label_for_seed(language, seed, &c.text, &c.label),
                        )
                    })
                    .unzip();
            }
            let mut height = match preview_kind {
                PreviewKind::Assistant(_) => 560,
                PreviewKind::Orb => width,
                PreviewKind::Settings => {
                    if floating {
                        380
                    } else {
                        760
                    }
                }
                PreviewKind::Panel => WgpuCandidateRenderer::new(width as f32, 1.0)
                    .preferred_input_panel_height(&chrome)
                    as u32,
            };
            let mut renderer = WgpuCandidateRenderer::new(width as f32, height as f32);
            let mut scene = match preview_kind {
                PreviewKind::Assistant(sample) => sample.scene([width, height], &chrome),
                PreviewKind::Panel => {
                    renderer.build_panel_scene(&snapshot, &chrome, None, None, None, None)
                }
                PreviewKind::Orb => renderer.build_compact_scene(&snapshot, &chrome, false, false),
                PreviewKind::Settings => renderer.build_settings_scene(&chrome, None),
            };
            let mut atlas = create_font_atlas(
                &device,
                &queue,
                &bindings,
                face,
                chrome.text_smoothing,
                language,
            );
            let mut characters: Vec<_> = scene.atlas_glyphs.iter().map(|glyph| glyph.ch).collect();
            atlas.ensure_glyphs(&queue, language, &scene.atlas_glyphs);
            for _ in 0..4 {
                if let Some(metadata) = scene.settings_scroll_metadata {
                    height = (metadata.preferred_window_height.ceil() as u32).clamp(220, 680);
                    renderer = WgpuCandidateRenderer::new(width as f32, height as f32);
                }
                scene =
                    suzaku_map::ime::gpu::with_font_metrics(atlas.layout_metrics.clone(), || {
                        match preview_kind {
                            PreviewKind::Assistant(sample) => {
                                sample.scene([width, height], &chrome)
                            }
                            PreviewKind::Panel => {
                                // Measure and draw with the same font revision, just as
                                // the panel's floating and docked window sizing does.
                                height =
                                    renderer.preferred_input_panel_height(&chrome).ceil() as u32;
                                renderer = WgpuCandidateRenderer::new(width as f32, height as f32);
                                renderer
                                    .build_panel_scene(&snapshot, &chrome, None, None, None, None)
                            }
                            PreviewKind::Orb => {
                                renderer.build_compact_scene(&snapshot, &chrome, false, false)
                            }
                            PreviewKind::Settings => renderer.build_settings_scene(&chrome, None),
                        }
                    });
                characters = scene.atlas_glyphs.iter().map(|glyph| glyph.ch).collect();
                let revision = atlas.layout_revision;
                atlas.ensure_glyphs(&queue, language, &scene.atlas_glyphs);
                let height_settled = scene.settings_scroll_metadata.is_none_or(|metadata| {
                    height == (metadata.preferred_window_height.ceil() as u32).clamp(220, 680)
                });
                if revision == atlas.layout_revision && height_settled {
                    break;
                }
            }
            if let Some(notice) = &chrome.prediction_notice {
                use suzaku_map::ime::gpu::TextRole;
                let title = &scene
                    .text_sections
                    .iter()
                    .find(|s| s.role == TextRole::InputLabel)
                    .unwrap()
                    .layouts[0];
                assert!(
                    !title.truncated && !title.lines.is_empty(),
                    "{ui_language:?}: {notice:?}"
                );
                if width == 320 && matches!(notice, PredictionNotice::DeepWaiting) {
                    assert_eq!(title.lines, [ui_language.tr("Deep…")]);
                }
                if let PredictionNotice::Suggestion {
                    number: Some(n), ..
                } = notice
                {
                    assert!(title.lines[0].contains(&n.to_string()));
                    assert!(*n <= chrome.sentence_candidates.len());
                }
                if width >= 720 {
                    // At this width the English timeout diagnostic can be
                    // longer than the title, even with the default face.
                    let full = notice.render(ui_language);
                    if matches!(
                        notice,
                        PredictionNotice::Error(suzaku_map::prediction::PredictionError::Timeout)
                    ) {
                        assert!(
                            title.lines == [full]
                                || title.lines == [ui_language.tr("Timed out · Local input")],
                            "timeout must also identify the local fallback: {:?}",
                            title.lines
                        );
                    } else {
                        assert_eq!(title.lines, [full]);
                    }
                }
                assert!(!scene.hit_targets.is_empty());
                assert_eq!(scene.hit_targets.len(), chrome.sentence_candidates.len());
            }
            if let Some(metadata) = scene.settings_scroll_metadata {
                assert_eq!(
                    height,
                    (metadata.preferred_window_height as u32).clamp(220, 680)
                );
                if metadata.preferred_window_height <= 680.0 {
                    assert_eq!(metadata.max_scroll_offset, 0.0);
                }
                for category in SettingsCategory::ALL {
                    assert!(
                        scene
                            .text_sections
                            .iter()
                            .flat_map(|section| &section.layouts)
                            .any(|layout| layout.lines == [ui_language.tr(category.label())]
                                && !layout.truncated)
                    );
                }
            }
            if preview_kind == PreviewKind::Panel && expanded {
                use suzaku_map::ime::gpu::TextRole;
                let headers = match mode {
                    InputMode::VirtualKeyboard => {
                        Some((TextRole::KeyboardKey, "Keyboard input", "Tap to type"))
                    }
                    InputMode::Dictation => {
                        Some((TextRole::VoiceLabel, "Voice input", "Ready to insert"))
                    }
                    InputMode::Handwriting => Some((
                        TextRole::HandwritingLabel,
                        "Handwrite input",
                        "Trace on canvas",
                    )),
                    InputMode::Translation => None,
                };
                if let Some((role, title, status)) = headers {
                    let layouts: Vec<_> = scene
                        .text_sections
                        .iter()
                        .flat_map(|section| &section.layouts)
                        .filter(|layout| layout.role == role)
                        .take(2)
                        .collect();
                    assert_eq!(layouts.len(), 2);
                    for (layout, key) in layouts.iter().zip([title, status]) {
                        let compact = |text: &str| {
                            text.chars()
                                .filter(|ch| !ch.is_whitespace())
                                .collect::<String>()
                        };
                        assert!(
                            !layout.truncated,
                            "{ui_language:?}/{mode:?}/{width}/{text_scale:?}/{key}: {:?}",
                            layout.lines
                        );
                        assert_eq!(
                            compact(&layout.lines.concat()),
                            compact(ui_language.tr(key))
                        );
                        assert!(layout.bounds[0] + layout.bounds[2] <= width as f32 + 0.01);
                        assert!(layout.bounds[1] + layout.bounds[3] <= height as f32 + 0.01);
                    }
                    let a = layouts[0].bounds;
                    let b = layouts[1].bounds;
                    assert!(
                        !(a[0] < b[0] + b[2] - 0.01
                            && b[0] < a[0] + a[2] - 0.01
                            && a[1] < b[1] + b[3] - 0.01
                            && b[1] < a[1] + a[3] - 0.01),
                        "localized headers overlap: {ui_language:?}/{mode:?}/{width}"
                    );
                }
            }
            assert!(
                atlas.missing.is_empty(),
                "visible glyphs lack font coverage for {language}"
            );
            for ch in snapshot
                .candidate_labels
                .iter()
                .flat_map(|text| text.chars())
            {
                if unicode_width::UnicodeWidthChar::width(ch) == Some(2) && characters.contains(&ch)
                {
                    let glyph = scene
                        .atlas_glyphs
                        .iter()
                        .find(|glyph| glyph.ch == ch)
                        .unwrap();
                    assert_ne!(
                        atlas.quad_for(glyph).1,
                        atlas.uv_map[&FontAtlas::fallback_key()].uv
                    );
                }
            }
            let slots = atlas.uv_map.len();
            let mapping = atlas.uv_map.clone();
            atlas.ensure_glyphs(&queue, language, &scene.atlas_glyphs);
            assert_eq!(
                slots,
                atlas.uv_map.len(),
                "cached frame must not rasterize or allocate"
            );
            assert_eq!(mapping, atlas.uv_map, "cached UVs must remain stable");
            if !checked_size_reuse && let Some(glyph) = scene.atlas_glyphs.first() {
                checked_size_reuse = true;
                let original = RasterKey::for_glyph(glyph).unwrap();
                let original_uv = atlas.uv_map[&original].uv;
                let revision = atlas.layout_revision;
                let metrics = atlas.layout_metrics.clone();
                let mut larger = glyph.clone();
                larger.rect[3] *= 1.5;
                atlas.ensure_glyphs(&queue, language, [&larger]);
                let larger_key = RasterKey::for_glyph(&larger).unwrap();
                assert_ne!(larger_key, original);
                assert_ne!(atlas.uv_map[&larger_key].uv, original_uv);
                assert_eq!(atlas.uv_map[&original].uv, original_uv);
                assert_eq!(
                    atlas.layout_revision, revision,
                    "DPI/zoom must not alter advances"
                );
                assert!(Arc::ptr_eq(&atlas.layout_metrics, &metrics));
                atlas.clear_rasters(&queue);
                assert_eq!(
                    atlas.layout_revision, revision,
                    "raster eviction must not relayout text"
                );
                atlas.ensure_glyphs(&queue, language, &scene.atlas_glyphs);
                assert!(Arc::ptr_eq(&atlas.layout_metrics, &metrics));
            }
            for glyph in &scene.atlas_glyphs {
                let (rect, uv) = atlas.quad_for(glyph);
                assert_eq!(rect[0].fract(), 0.0, "native ink x must align to pixels");
                assert_eq!(rect[1].fract(), 0.0, "native ink y must align to pixels");
                assert!(
                    ((uv[2] - uv[0]) * atlas.page.dimension as f32 - rect[2]).abs() < 0.01,
                    "{language} {scale}x {:?}: glyph width must not be resampled",
                    glyph.ch
                );
                assert!(
                    ((uv[3] - uv[1]) * atlas.page.dimension as f32 - rect[3]).abs() < 0.01,
                    "{language} {scale}x {:?}: glyph height must not be resampled",
                    glyph.ch
                );
            }
            let vertices =
                build_frame_vertices(&scene, &[], width as f32, height as f32, |glyph| {
                    atlas.quad_for(glyph)
                });
            let shape_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&vertices.shapes),
                usage: wgpu::BufferUsages::VERTEX,
            });
            let text_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&vertices.text),
                usage: wgpu::BufferUsages::VERTEX,
            });
            let output = device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let view = output.create_view(&Default::default());
            let stride = (width * 4).div_ceil(256) * 256;
            let readback = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: u64::from(stride) * u64::from(height),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut encoder = device.create_command_encoder(&Default::default());
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(crate::render::surface_clear_color(
                                wgpu::CompositeAlphaMode::PreMultiplied,
                                floating || preview_kind == PreviewKind::Orb,
                                wgpu::Color::WHITE,
                            )),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                for layer in vertices.layers {
                    pass.set_pipeline(&pipelines[0]);
                    pass.set_vertex_buffer(0, shape_buffer.slice(..));
                    pass.draw(layer.shapes, 0..1);
                    if !layer.text.is_empty() {
                        pass.set_pipeline(&pipelines[1]);
                        pass.set_bind_group(0, &atlas.bind_group, &[]);
                        pass.set_vertex_buffer(0, text_buffer.slice(..));
                        pass.draw(layer.text, 0..1);
                    }
                }
            }
            encoder.copy_texture_to_buffer(
                output.as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: &readback,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(stride),
                        rows_per_image: Some(height),
                    },
                },
                wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
            );
            queue.submit([encoder.finish()]);
            let (tx, rx) = std::sync::mpsc::channel();
            readback
                .slice(..)
                .map_async(wgpu::MapMode::Read, move |result| {
                    tx.send(result).unwrap();
                });
            device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: Some(std::time::Duration::from_secs(15)),
                })
                .unwrap();
            rx.recv_timeout(std::time::Duration::from_secs(1))
                .unwrap()
                .unwrap();
            let bytes = readback.slice(..).get_mapped_range();
            assert!(
                bytes.iter().any(|byte| *byte != 255),
                "GPU output must contain actual pixels"
            );
            if floating || preview_kind == PreviewKind::Orb {
                for (x, y) in [
                    (0, 0),
                    (width - 1, 0),
                    (0, height - 1),
                    (width - 1, height - 1),
                ] {
                    assert_eq!(
                        bytes[(y * stride + x * 4 + 3) as usize],
                        0,
                        "{preview_kind:?} {theme:?}: exterior corner {x},{y} must be transparent"
                    );
                }
                assert!(
                    bytes
                        .chunks_exact(4)
                        .any(|pixel| pixel[3] > 0 && pixel[3] < 255),
                    "curves need antialiased edge coverage"
                );
            }
            if floating {
                let opaque_pixels = bytes
                    .chunks(stride as usize)
                    .flat_map(|row| row[..width as usize * 4].chunks_exact(4))
                    .filter(|pixel| pixel[3] == 255)
                    .count();
                assert!(
                    opaque_pixels > (width * height / 4) as usize,
                    "transparency must not turn the content into a translucent glass sheet"
                );
            }
            if let Some(directory) = std::env::var_os("SUZAKU_GLYPH_QA_DIR") {
                let directory = PathBuf::from(directory);
                std::fs::create_dir_all(&directory).unwrap();
                write_bitmap(
                    &directory.join(format!(
                        "{language}-{scale}-{expanded}-{mode:?}-{text_scale:?}-{preview_kind:?}-{theme:?}{}{}-{ui_language:?}.bmp",
                        if floating { "-Floating" } else { "" },
                        if preview_kind == PreviewKind::Settings {
                            format!("-{settings_category:?}")
                        } else {
                            String::new()
                        },
                    )),
                    width,
                    height,
                    stride,
                    &bytes,
                    floating,
                );
            }
            println!(
                "{language} {scale}x {mode:?} {text_scale:?}: {} cached glyphs, {}, missing={}",
                atlas.uv_map.len(),
                atlas.font_label,
                atlas.missing.len()
            );
            drop(bytes);
            readback.unmap();
            // One full pressure/recovery pass is enough; the real page now holds
            // thousands of small native-size glyphs, rather than a few large cells.
            if !checked_eviction {
                checked_eviction = true;
                let pressure: Vec<_> = (0x3400..0x3400 + 5000)
                    .filter_map(char::from_u32)
                    .map(|ch| AtlasGlyph {
                        ch,
                        rect: [0.0, 0.0, 18.0, 18.0],
                        color: [1.0; 4],
                        clip_rect: None,
                    })
                    .collect();
                atlas.ensure_glyphs(&queue, language, &pressure);
                assert!(atlas.fonts.len() <= MAX_GLYPHS && atlas.uv_map.len() <= MAX_GLYPHS);
                let revision = atlas.layout_revision;
                let uploads = atlas.uploads;
                let missing = atlas.visible_missing;
                assert!(missing > 0);
                atlas.ensure_glyphs(&queue, language, &pressure);
                assert_eq!(
                    atlas.uploads - uploads,
                    0,
                    "unchanged overflow re-uploaded glyphs"
                );
                assert_eq!(atlas.layout_revision, revision);
                assert_eq!(atlas.visible_missing, missing);
                let storage = atlas.texture.clone();
                let smoothing = match chrome.text_smoothing {
                    TextSmoothing::Sharp => TextSmoothing::Smooth,
                    TextSmoothing::Smooth => TextSmoothing::Sharp,
                };
                atlas.configure(&device, &queue, &bindings, face, smoothing);
                atlas.ensure_glyphs(&queue, language, &pressure);
                assert_eq!(atlas.texture, storage);
                assert_eq!(atlas.uploads, uploads);

                // A changed locale needs fresh glyphs even for the same keys.
                let other_language = if atlas.japanese { "zh-Hans" } else { "ja" };
                atlas.ensure_glyphs(&queue, other_language, &pressure);
                assert!(atlas.uploads > uploads);
                assert_eq!(atlas.texture, storage);
                atlas.ensure_glyphs(&queue, language, &scene.atlas_glyphs);
                assert_eq!(atlas.visible_missing, 0);
                assert!(atlas.overflow.is_none());
                assert!(
                    scene
                        .atlas_glyphs
                        .iter()
                        .all(|glyph| !atlas.missing.contains(&glyph.ch))
                );
                let new_face = if face == FontFaceChoice::Auto {
                    FontFaceChoice::Monaco
                } else {
                    FontFaceChoice::Auto
                };
                let revision = atlas.layout_revision;
                atlas.configure(&device, &queue, &bindings, new_face, smoothing);
                assert_eq!(atlas.texture, storage);
                assert_ne!(atlas.layout_revision, revision);
                assert_eq!(atlas.uv_map.len(), 1);
            }
        }
        assert!(device.pop_error_scope().await.is_none());
    });
}
