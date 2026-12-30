//! Layout and painting only. A scene prepares hit targets. The window
//! still has to present the scene before the view can use them.
use super::history::history_rows;
use super::*;
use suzaku_map::ime::gpu::{
    CandidateQuad, TextAlign, TextBlock, TextLayout, TextRole, TextSection,
};

const MAX_HISTORY_COLUMNS: usize = 120;
const MAX_HISTORY_ROWS: usize = 32;

impl LineGeometry {
    fn draw(
        scene: &mut RenderScene,
        line: TextBlock,
        rect: [f32; 4],
        index: usize,
        width: f32,
        caret_color: Option<[f32; 4]>,
    ) -> Self {
        let (layout, caret, stops) = line.layout_input_line_with_stops(rect, index, width);
        push_layout(scene, layout, rect);
        if let Some(color) = caret_color {
            scene.quads.push(CandidateQuad::rounded(caret, color, 0.0));
        }
        Self {
            caret,
            right: rect[0] + rect[2],
            stops: stops.into(),
        }
    }
}

impl AssistantView {
    pub(super) fn prepare_scene(
        &mut self,
        size: [u32; 2],
        chrome: &PanelChromeState,
    ) -> RenderScene {
        let key = SceneKey {
            size,
            language: chrome.ui_language.resolved(),
            scale: chrome.text_scale,
            theme: chrome.theme_preset,
        };
        if self.key != Some(key) {
            self.invalidate();
            self.key = Some(key);
        }
        let mut scene = empty_scene();
        let [width, height] = size.map(|value| value as f32);
        if width < 80.0 || height < 80.0 {
            self.invalidate();
            return scene;
        }
        let viewport = [0.0, 0.0, width, height];
        let ui = key.language;
        let scale = (width / 640.0).clamp(0.85, 1.1);
        let px = chrome.text_scale.label_pixel_size() * scale;
        let line = px * 7.0 + 3.0 * scale;
        let gap = 6.0 * scale;
        let margin = 14.0 * scale;
        let inner = (width - 2.0 * margin).max(1.0);
        let mut row = (line + 10.0 * scale).max(28.0 * scale);
        if self.model_settings_open {
            // Give fields extra height in tall windows, without requiring a
            // taller window to reach the controls in the first place.
            row = row.max((height * 0.07).min(row + 10.0 * scale));
        }
        let (surface, text, accent) = chrome.theme_preset.tooltip_colors();
        scene.quads.push(CandidateQuad::rounded(
            viewport,
            chrome.theme_preset.page_background(),
            0.0,
        ));
        let mut y = margin;
        let title = ui.tr(if self.model_settings_open {
            "Model settings"
        } else {
            TITLE
        });
        let header = [margin, y, inner, line * 1.2];
        let heading = block(title, header, px * 1.1, text, TextRole::HeaderTitle).layout();
        let status = ui.tr(self.model_status());
        let status_px = px * 0.85;
        let metrics = block(status, header, status_px, text, TextRole::HeaderStatus).layout();
        let inline = !metrics.truncated
            && !heading.truncated
            && heading.bounds[2] + 3.0 * gap + metrics.bounds[2] <= inner;
        push_layout(&mut scene, heading, header);
        if inline {
            let x = margin + inner - metrics.bounds[2];
            scene.quads.push(CandidateQuad::rounded(
                [x - gap * 2.0, y + line * 0.45, gap, gap],
                accent,
                gap * 0.5,
            ));
            let rect = [x, y + px, metrics.bounds[2] + 1.0, line];
            label(
                &mut scene,
                status,
                rect,
                status_px,
                text,
                TextRole::HeaderStatus,
            );
            y += line * 1.2 + gap;
        } else {
            y += line * 1.2 + gap;
            let area = [margin, y, inner, line * 3.0];
            let layout = block(status, area, status_px, text, TextRole::HeaderStatus).layout();
            y += layout.bounds[3].max(line) + gap;
            push_layout(&mut scene, layout, area);
        }
        let mut targets = Vec::new();
        let actions_y = height - margin - row;
        if !self.model_settings_open {
            let storage_height = block(
                ui.tr(self.storage_status),
                [margin, y, inner, line * 3.0],
                px * 0.78,
                text,
                TextRole::HeaderStatus,
            )
            .layout()
            .bounds[3]
                .max(line)
                .min(line * 3.0);
            if y + storage_height + gap <= actions_y {
                label(
                    &mut scene,
                    ui.tr(self.storage_status),
                    [margin, y, inner, storage_height],
                    px * 0.78,
                    text,
                    TextRole::HeaderStatus,
                );
                y += storage_height + gap;
            }
        }
        if y + row + gap <= actions_y {
            let chip = (inner - 2.0 * gap) / 3.0;
            for (index, (action, caption)) in [
                (
                    AssistantUiAction::ToggleModelSettings,
                    if self.model_settings_open {
                        "Back to conversation"
                    } else {
                        "Model settings"
                    },
                ),
                (
                    AssistantUiAction::UseInputConnection,
                    "Use input connection",
                ),
                (
                    AssistantUiAction::ToggleModelEnabled,
                    if self.model_config.enabled {
                        "Disable assistant model"
                    } else {
                        "Enable assistant model"
                    },
                ),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    &mut scene,
                    &mut targets,
                    action,
                    ui.tr(caption),
                    [margin + index as f32 * (chip + gap), y, chip, row],
                    px * 0.8,
                    surface,
                    text,
                    accent,
                    match action {
                        AssistantUiAction::ToggleModelSettings => true,
                        AssistantUiAction::ToggleModelEnabled => self.can_toggle_model(),
                        _ => !self.storage_busy,
                    },
                );
            }
            y += row + gap;
        }
        if self.model_settings_open {
            self.settings_scene(
                &mut scene,
                targets,
                ui,
                [margin, y, inner, (actions_y - gap - y).max(0.0)],
                actions_y,
                row,
                line,
                gap,
                px,
                scale,
                surface,
                text,
                accent,
            );
            clip_scene(&mut scene, viewport);
            return scene;
        }
        let review_y = y;
        if self.settings_review.is_some() {
            y += row + gap;
        } else if self.transcript.plan().is_some() {
            let notice = block(
                ui.tr(BOUNDARY),
                [margin, y, inner, line * 6.0],
                px * 0.88,
                text,
                TextRole::ToolLabel,
            );
            let notice_height = notice.layout().bounds[3].min(line * 6.0).max(line);
            label(
                &mut scene,
                ui.tr(BOUNDARY),
                [margin, y, inner, notice_height],
                px * 0.88,
                text,
                TextRole::ToolLabel,
            );
            y += notice_height + gap;
        }

        let change = self
            .settings_review
            .filter(|_| self.status == "Proposal ready")
            .and_then(|review| review.completion_change(ui))
            .map(|change| format!("{} · {change}", ui.tr(self.status)));
        let status_text = change.as_deref().unwrap_or_else(|| ui.tr(self.status));
        let status_height = block(
            status_text,
            [margin, 0.0, inner, line * 4.0],
            px * 0.8,
            text,
            TextRole::HeaderStatus,
        )
        .layout()
        .bounds[3]
            .max(line * 1.5);
        let status_y = actions_y - gap - status_height;
        let mut composer_height = line * 2.0 + 16.0 * scale;
        let mut composer_y = status_y - gap - composer_height;
        let quick_height = row * 2.0 + gap;
        let mut quick_y = composer_y - gap - quick_height;
        let history_px = px * 0.92;
        // Adding quick actions as the window grows must not take away the
        // only visible transcript row or the controls for reviewing a plan.
        let history_min = if self.transcript.is_empty() {
            0.0
        } else {
            row + gap + history_row_height(history_px)
        };
        let show_quick = quick_y - gap - y >= history_min;
        if !show_quick {
            composer_height = line + 14.0 * scale;
            composer_y = status_y - gap - composer_height;
            quick_y = composer_y;
        }

        // A very short viewport remains closable, but does not expose an active
        // Prepare control while the explanation and composer cannot both fit.
        let enough_room = composer_y >= y + gap && actions_y >= margin;
        if enough_room {
            if let Some(review) = self.settings_review {
                let caption = if review.ready {
                    review.task.confirmation_label(ui)
                } else if review.translation_active {
                    ui.tr("Finish translation before switching input")
                        .to_owned()
                } else if !cfg!(target_os = "linux") {
                    ui.tr("Native assistant unavailable on this platform")
                        .to_owned()
                } else {
                    ui.tr("Waiting for input settings").to_owned()
                };
                button(
                    &mut scene,
                    &mut targets,
                    AssistantUiAction::ConfirmSettings(review),
                    &caption,
                    [margin, review_y, inner, row],
                    px * 0.88,
                    surface,
                    text,
                    accent,
                    review.ready && !self.is_composing(),
                );
            }
            // Keep the two-row action grid anchored above the composer. Short
            // windows retain the original controls and space to review a plan.
            let tabs_y = quick_y - gap - row;
            let show_tabs = show_quick && tabs_y - gap - y >= history_min.max(line * 2.0);
            let history_bottom = if show_tabs {
                tabs_y - gap
            } else if show_quick {
                quick_y - gap
            } else {
                composer_y - gap
            };
            self.history(
                &mut scene,
                &mut targets,
                ui,
                [margin, y, inner, (history_bottom - y).max(0.0)],
                history_px,
                row,
                gap,
                surface,
                text,
                accent,
            );
            if show_tabs {
                let chip = (inner - 3.0 * gap) / 4.0;
                for (index, (group, caption)) in QuickGroup::TABS.into_iter().enumerate() {
                    let x = margin + index as f32 * (chip + gap);
                    button(
                        &mut scene,
                        &mut targets,
                        AssistantUiAction::ChooseGroup(group),
                        ui.tr(caption),
                        [x, tabs_y, chip, row],
                        px * 0.82,
                        surface,
                        text,
                        accent,
                        true,
                    );
                    if group == self.quick_group {
                        scene.quads.push(CandidateQuad::rounded(
                            [
                                x + gap,
                                tabs_y + row - 2.0 * scale,
                                chip - 2.0 * gap,
                                2.0 * scale,
                            ],
                            accent,
                            scale,
                        ));
                    }
                }
            }
            if show_quick {
                let commands = if show_tabs {
                    self.quick_group.commands()
                } else {
                    &QUICK
                };
                let columns = commands.len() / 2;
                let chip = (inner + gap) / columns as f32 - gap;
                for (index, (caption, command)) in commands.iter().enumerate() {
                    let rect = [
                        margin + (index % columns) as f32 * (chip + gap),
                        quick_y + (index / columns) as f32 * (row + gap),
                        chip,
                        row,
                    ];
                    button(
                        &mut scene,
                        &mut targets,
                        AssistantUiAction::Quick(command),
                        ui.tr(caption),
                        rect,
                        px * 0.83,
                        surface,
                        text,
                        accent,
                        !self.is_composing(),
                    );
                }
            }
            let composer_rect = [margin, composer_y, inner, composer_height];
            scene
                .quads
                .push(CandidateQuad::rounded(composer_rect, surface, 6.0 * scale));
            scene.quads.push(CandidateQuad::outline(
                composer_rect,
                if self.editor_focused {
                    accent
                } else {
                    [text[0], text[1], text[2], 0.24]
                },
                6.0 * scale,
                if self.editor_focused { 1.2 } else { 0.8 },
            ));
            let mut input = [
                margin + gap,
                composer_y + gap,
                inner - gap * 2.0,
                composer_height - gap * 2.0,
            ];
            if !self.editor_focused {
                let hint = ui.tr(TAB_EDIT);
                let hint_px = px * 0.76;
                let mut key = block(hint, input, hint_px, accent, TextRole::ToolLabel);
                key.max_lines = 1;
                let measurement = key.layout();
                let w = measurement.bounds[2] + 2.0 * gap;
                if !measurement.truncated && w <= input[2] * 0.45 {
                    input[2] -= w + gap;
                    let rect = [input[0] + input[2] + gap, input[1], w, input[3]];
                    key.align = TextAlign::Center;
                    push_layout(&mut scene, key.layout_in_rect(rect, [0.0; 2]), rect);
                }
            }
            let (preview, caret_index) = self.preview();
            let edit_line = if preview.is_empty() {
                let hint = block(
                    ui.tr("Assistant input"),
                    input,
                    px,
                    text,
                    TextRole::InputLabel,
                );
                push_layout(&mut scene, hint.layout_in_rect(input, [0.0; 2]), input);
                Some(LineGeometry {
                    caret: [input[0], input[1], 1.2 * scale, input[3]],
                    right: input[0] + input[2],
                    stops: std::rc::Rc::from([input[0]]),
                })
            } else {
                Some(LineGeometry::draw(
                    &mut scene,
                    block(&preview, input, px, text, TextRole::InputValue),
                    input,
                    caret_index,
                    1.2 * scale,
                    self.editor_focused.then_some(accent),
                ))
            };
            targets.push(Target {
                action: AssistantUiAction::FocusComposer,
                rect: composer_rect,
            });
            label(
                &mut scene,
                status_text,
                [margin, status_y, inner, status_height],
                px * 0.8,
                text,
                TextRole::HeaderStatus,
            );
            let action_width = (inner - 2.0 * gap) / 3.0;
            let local_command = self.composer.trim_start().starts_with('/');
            for (index, (action, caption)) in [
                (
                    AssistantUiAction::Prepare,
                    if local_command {
                        "Prepare proposal"
                    } else {
                        "Send"
                    },
                ),
                (AssistantUiAction::Cancel, "Cancel"),
                (AssistantUiAction::Close, "Close assistant"),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    &mut scene,
                    &mut targets,
                    action,
                    ui.tr(caption),
                    [
                        margin + index as f32 * (action_width + gap),
                        actions_y,
                        action_width,
                        row,
                    ],
                    px * 0.85,
                    surface,
                    text,
                    accent,
                    action != AssistantUiAction::Prepare || self.can_prepare(),
                );
            }
            self.prepared = Some(Geometry {
                generation: self.generation,
                targets,
                composer: Some(composer_rect),
                line: edit_line,
            });
        } else {
            let rect = [
                margin,
                actions_y.max(margin),
                inner,
                row.min((height - margin * 2.0).max(0.0)),
            ];
            button(
                &mut scene,
                &mut targets,
                AssistantUiAction::Close,
                ui.tr("Close assistant"),
                rect,
                px * 0.85,
                surface,
                text,
                accent,
                true,
            );
            self.prepared = Some(Geometry {
                generation: self.generation,
                targets,
                composer: None,
                line: None,
            });
        }
        clip_scene(&mut scene, viewport);
        scene
    }

    #[allow(clippy::too_many_arguments)]
    fn settings_scene(
        &mut self,
        scene: &mut RenderScene,
        mut targets: Vec<Target>,
        ui: UiLanguage,
        rect: [f32; 4],
        actions_y: f32,
        row: f32,
        line: f32,
        gap: f32,
        px: f32,
        scale: f32,
        surface: [f32; 4],
        text: [f32; 4],
        accent: [f32; 4],
    ) {
        let [left, mut y, inner, available] = rect;
        let mut input_rect = None;
        let mut edit_line = None;
        let draft = self.model_connection_draft().ok();
        let storage_message = self.form_status(draft.as_ref());
        let storage_height = block(
            ui.tr(storage_message),
            [left, y, inner, line * 3.0],
            px * 0.8,
            text,
            TextRole::HeaderStatus,
        )
        .layout()
        .bounds[3]
            .max(line)
            .min(line * 3.0);
        if available >= storage_height {
            label(
                scene,
                ui.tr(storage_message),
                [left, y, inner, storage_height],
                px * 0.8,
                text,
                TextRole::HeaderStatus,
            );
            y += storage_height + gap;
        }
        let storage_controls_fit = available >= storage_height + gap + row;
        if storage_controls_fit {
            let half = (inner - gap) / 2.0;
            for (index, (action, caption)) in [
                (
                    AssistantUiAction::ReloadModelSettings,
                    "Reload saved settings",
                ),
                (
                    AssistantUiAction::ClearModelSettings,
                    "Clear saved settings",
                ),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    scene,
                    &mut targets,
                    action,
                    ui.tr(caption),
                    [left + index as f32 * (half + gap), y, half, row],
                    px * 0.8,
                    surface,
                    text,
                    accent,
                    !self.storage_busy,
                );
            }
            y += row + gap;
        }
        // On short windows keep the navigation and Close controls available.
        // Editable targets exist only when all field labels and actions fit.
        let form_height =
            storage_height + gap + row + gap + row + gap + 3.0 * (line + row + gap) + row;
        if available >= form_height {
            let half = (inner - gap) / 2.0;
            for (index, (action, caption)) in [
                (
                    AssistantUiAction::CycleModelScope,
                    match self.model_draft.scope {
                        ModelScope::Local => "Scope: Local",
                        ModelScope::Cloud => "Scope: Cloud",
                    },
                ),
                (
                    AssistantUiAction::CycleModelProtocol,
                    match self.model_draft.protocol {
                        ModelProtocol::Auto => "Protocol: Auto",
                        ModelProtocol::Ollama => "Protocol: Ollama",
                        ModelProtocol::OpenAiCompatible => "Protocol: OpenAI compatible",
                        ModelProtocol::ChatCompletions => "Protocol: Chat completions",
                        ModelProtocol::ChatCompletionsReasoning => "Protocol: Chat completions low",
                    },
                ),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    scene,
                    &mut targets,
                    action,
                    ui.tr(caption),
                    [left + index as f32 * (half + gap), y, half, row],
                    px * 0.8,
                    surface,
                    text,
                    accent,
                    !self.storage_busy,
                );
            }
            y += row + gap;
            for field in ModelField::ORDER {
                label(
                    scene,
                    ui.tr(field.label()),
                    [left, y, inner, line],
                    px * 0.78,
                    text,
                    TextRole::InputLabel,
                );
                y += line;
                let field_rect = [left, y, inner, row];
                let focused = self.editor_focused
                    && self.focused_model_field == Some(field)
                    && !self.storage_busy;
                scene
                    .quads
                    .push(CandidateQuad::rounded(field_rect, surface, 5.0));
                scene.quads.push(CandidateQuad::outline(
                    field_rect,
                    accent,
                    5.0,
                    if focused { 1.2 } else { 0.5 },
                ));
                let input = [
                    left + gap,
                    y + 2.0 * scale,
                    inner - gap * 2.0,
                    row - 4.0 * scale,
                ];
                if focused {
                    let (preview, caret_index) = self.preview();
                    edit_line = Some(LineGeometry::draw(
                        scene,
                        block(&preview, input, px * 0.86, text, TextRole::InputValue),
                        input,
                        caret_index,
                        1.2 * scale,
                        Some(accent),
                    ));
                    input_rect = Some(field_rect);
                } else {
                    let mut field_value = block(
                        self.model_draft.field(field),
                        input,
                        px * 0.86,
                        text,
                        TextRole::InputValue,
                    );
                    field_value.max_lines = 1;
                    push_layout(scene, field_value.layout_in_rect(input, [0.0; 2]), input);
                }
                if !self.storage_busy {
                    targets.push(Target {
                        action: AssistantUiAction::FocusModelField(field),
                        rect: field_rect,
                    });
                }
                y += row + gap;
            }
            let cloud = self
                .model_config
                .connection
                .as_ref()
                .is_some_and(|connection| connection.scope == ModelScope::Cloud);
            let consent_available = cloud
                && (self.model_config.cloud_consent
                    || draft.as_ref() == self.model_config.connection.as_ref());
            button(
                scene,
                &mut targets,
                AssistantUiAction::ToggleCloudConsent,
                ui.tr(if self.model_config.cloud_consent {
                    "Revoke assistant cloud consent"
                } else {
                    "Allow assistant cloud requests"
                }),
                [left, y, inner, row],
                px * 0.8,
                surface,
                text,
                accent,
                consent_available && !self.storage_busy,
            );
            let hint_y = y + row + gap;
            if !self.storage_busy && actions_y - hint_y >= line + gap {
                let area = [left, hint_y, inner, actions_y - hint_y - gap];
                let layout = block(
                    ui.tr(FIELD_KEYS),
                    area,
                    px * 0.76,
                    text,
                    TextRole::ToolLabel,
                )
                .layout();
                if !layout.truncated && layout.bounds[3] <= area[3] {
                    push_layout(scene, layout, area);
                }
            }
        } else if rect[1] + available - y >= line {
            label(
                scene,
                ui.tr("Enlarge this window to edit model settings"),
                [left, y, inner, (rect[1] + available - y).max(0.0)],
                px * 0.85,
                text,
                TextRole::ToolLabel,
            );
        }
        let half = (inner - gap) / 2.0;
        for (index, (action, caption)) in [
            (
                AssistantUiAction::ApplyModelSettings,
                "Apply and save settings",
            ),
            (AssistantUiAction::Close, "Close assistant"),
        ]
        .into_iter()
        .enumerate()
        {
            let enabled = action == AssistantUiAction::Close
                || (available >= form_height && !self.storage_busy && draft.is_some());
            button(
                scene,
                &mut targets,
                action,
                ui.tr(caption),
                [
                    left + index as f32 * (half + gap),
                    actions_y.max(left),
                    half,
                    row,
                ],
                px * 0.8,
                surface,
                text,
                accent,
                enabled,
            );
        }
        self.prepared = Some(Geometry {
            generation: self.generation,
            targets,
            composer: input_rect,
            line: edit_line,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn history(
        &mut self,
        scene: &mut RenderScene,
        targets: &mut Vec<Target>,
        ui: UiLanguage,
        rect: [f32; 4],
        px: f32,
        row: f32,
        gap: f32,
        surface: [f32; 4],
        color: [f32; 4],
        accent: [f32; 4],
    ) {
        if self.transcript.is_empty() {
            let intro = block(
                ui.tr(if cfg!(target_os = "linux") {
                    "Try /completion or /completion deep"
                } else {
                    "Proposals do not run in this window"
                }),
                rect,
                px,
                color,
                TextRole::ToolLabel,
            )
            .layout();
            let mut y = rect[1] + intro.bounds[3] + 2.0 * gap;
            push_layout(scene, intro, rect);
            let key_width = px * 19.0;
            let height = (px * 7.0 + gap * 2.0).max(row * 0.8);
            for (key, caption, show) in [
                ("Tab", RESUME, !self.editor_focused),
                ("F6", RETURN_PANEL, self.panel_available),
                ("Esc", DISCARD_CHAT, true),
            ] {
                if !show || self.is_composing() || y + height > rect[1] + rect[3] {
                    continue;
                }
                let key_rect = [rect[0], y, key_width, height];
                let detail = [
                    rect[0] + key_width + gap,
                    y,
                    rect[2] - key_width - gap,
                    height,
                ];
                if detail[2] <= 0.0 {
                    break;
                }
                let mut description = block(
                    ui.tr(caption),
                    detail,
                    px * 0.86,
                    color,
                    TextRole::ToolLabel,
                );
                description.max_lines = 1;
                let layout = description.layout_in_rect(detail, [0.0; 2]);
                if layout.truncated {
                    continue;
                }
                let mut shortcut = block(key, key_rect, px * 0.82, accent, TextRole::ToolLabel);
                shortcut.align = TextAlign::Center;
                scene
                    .quads
                    .push(CandidateQuad::rounded(key_rect, surface, 4.0));
                push_layout(scene, shortcut.layout_in_rect(key_rect, [0.0; 2]), key_rect);
                push_layout(scene, layout, detail);
                y += height + gap;
            }
            return;
        }
        // Reserve navigation before body layout. Tiny windows expose no hidden
        // paging targets, and never let transcript glyphs enter the composer.
        let navigation_y = rect[1] + rect[3] - row;
        let inset = gap.min((rect[3] - row - gap - history_row_height(px)).max(0.0) * 0.5);
        let body = [
            rect[0] + gap,
            rect[1] + inset,
            rect[2] - gap * 2.0,
            (rect[3] - row - gap - inset * 2.0).max(0.0),
        ];
        let row_height = history_row_height(px);
        // Stable line and page boundaries while the atlas learns new glyphs.
        // The renderer uses the real advances within each row.
        let cell_width = px * 5.5;
        let columns = ((body[2] / cell_width).floor() as usize).min(MAX_HISTORY_COLUMNS);
        let rows = ((body[3] / row_height).floor() as usize).min(MAX_HISTORY_ROWS);
        if columns == 0 || rows == 0 || navigation_y < rect[1] {
            return;
        }
        if self.transcript.reflow(ui, columns, rows) {
            self.invalidate();
        }
        let page_count = self.page_count();
        scene.quads.push(CandidateQuad::rounded(
            if page_count == 1 {
                rect
            } else {
                [rect[0], rect[1], rect[2], rect[3] - row - gap]
            },
            surface,
            gap,
        ));
        history_body(
            scene,
            self.transcript.current_page(),
            body,
            columns,
            row_height,
            px,
            color,
        );
        if page_count == 1 {
            return;
        }
        let third = (rect[2] - gap * 2.0) / 3.0;
        for (index, action, caption, enabled) in [
            (
                0,
                AssistantUiAction::PreviousPage,
                "Previous page",
                self.page_index() > 0,
            ),
            (
                2,
                AssistantUiAction::NextPage,
                "Next page",
                self.page_index() + 1 < page_count,
            ),
        ] {
            button(
                scene,
                targets,
                action,
                ui.tr(caption),
                [
                    rect[0] + index as f32 * (third + gap),
                    navigation_y,
                    third,
                    row,
                ],
                px * 0.82,
                surface,
                color,
                accent,
                enabled,
            );
        }
        let page = ui.tr("Page {}").replace(
            "{}",
            &format!("{} / {}", self.page_index() + 1, self.page_count()),
        );
        let counter = [rect[0] + third + gap, navigation_y, third, row];
        let mut label = block(&page, counter, px * 0.8, color, TextRole::ToolLabel);
        label.align = TextAlign::Center;
        push_layout(scene, label.layout_in_rect(counter, [0.0, 0.0]), counter);
    }
}

fn history_row_height(px: f32) -> f32 {
    px * 7.0 + 2.0
}

fn history_body(
    scene: &mut RenderScene,
    text: &str,
    rect: [f32; 4],
    columns: usize,
    row_height: f32,
    px: f32,
    color: [f32; 4],
) {
    let mut combined = TextLayout {
        quads: Vec::new(),
        atlas_glyphs: Vec::new(),
        lines: Vec::new(),
        truncated: false,
        bounds: rect,
        role: TextRole::VoiceTranscript,
    };
    for (index, line) in history_rows(text, columns).enumerate() {
        let line = line.strip_suffix('\n').unwrap_or(line);
        let bounds = [
            rect[0],
            rect[1] + index as f32 * row_height,
            rect[2],
            row_height,
        ];
        let layout = block(line, bounds, px, color, combined.role).layout_literal_line();
        combined.lines.extend(layout.lines);
        combined.quads.extend(layout.quads);
        combined.atlas_glyphs.extend(layout.atlas_glyphs);
    }
    push_layout(scene, combined, rect);
}

fn clip_scene(scene: &mut RenderScene, viewport: [f32; 4]) {
    let intersect = |rect: [f32; 4]| {
        let left = rect[0].max(viewport[0]).min(viewport[0] + viewport[2]);
        let top = rect[1].max(viewport[1]).min(viewport[1] + viewport[3]);
        [
            left,
            top,
            ((rect[0] + rect[2]).min(viewport[0] + viewport[2]) - left).max(0.0),
            ((rect[1] + rect[3]).min(viewport[1] + viewport[3]) - top).max(0.0),
        ]
    };
    for quad in scene.quads.iter_mut().chain(&mut scene.text_quads) {
        quad.clip_rect = Some(intersect(quad.clip_rect.unwrap_or(viewport)));
    }
    for glyph in &mut scene.atlas_glyphs {
        glyph.clip_rect = Some(intersect(glyph.clip_rect.unwrap_or(viewport)));
    }
}

fn block(text: &str, rect: [f32; 4], px: f32, color: [f32; 4], role: TextRole) -> TextBlock {
    TextBlock {
        text: text.into(),
        origin: [rect[0], rect[1]],
        max_width: rect[2].max(0.0),
        pixel_size: px,
        letter_spacing: 0.0,
        line_gap: 2.0,
        // Layout height has a gap between lines, never after the last one.
        // The second pass must fit the same number of lines it measured.
        max_lines: (((rect[3] + 2.0) / (px * 7.0 + 2.0) + 0.0001).floor() as usize).max(1),
        color,
        align: TextAlign::Left,
        role,
    }
}

fn push_layout(
    scene: &mut RenderScene,
    mut layout: suzaku_map::ime::gpu::TextLayout,
    rect: [f32; 4],
) {
    for quad in &mut layout.quads {
        quad.clip_rect = Some(rect);
    }
    for glyph in &mut layout.atlas_glyphs {
        glyph.clip_rect = Some(rect);
    }
    scene.text_quads.extend(layout.quads.iter().copied());
    scene
        .atlas_glyphs
        .extend(layout.atlas_glyphs.iter().cloned());
    scene.text_sections.push(TextSection {
        role: layout.role,
        layouts: vec![layout],
    });
}

fn label(
    scene: &mut RenderScene,
    text: &str,
    rect: [f32; 4],
    px: f32,
    color: [f32; 4],
    role: TextRole,
) {
    if rect[2] <= 0.0 || rect[3] <= 0.0 {
        return;
    }
    push_layout(scene, block(text, rect, px, color, role).layout(), rect);
}

#[allow(clippy::too_many_arguments)]
fn button(
    scene: &mut RenderScene,
    targets: &mut Vec<Target>,
    action: AssistantUiAction,
    text: &str,
    rect: [f32; 4],
    px: f32,
    surface: [f32; 4],
    color: [f32; 4],
    accent: [f32; 4],
    enabled: bool,
) {
    let primary = matches!(
        action,
        AssistantUiAction::ConfirmSettings(_)
            | AssistantUiAction::ApplyModelSettings
            | AssistantUiAction::Prepare
    );
    let emphasis = primary && enabled;
    // Theme colors are linear. Choose the higher-contrast foreground on the
    // accent surface, including the dark and high-contrast presets.
    let ink = if emphasis {
        let brightness = 0.2126 * accent[0] + 0.7152 * accent[1] + 0.0722 * accent[2];
        if brightness < 0.179 {
            [1.0; 4]
        } else {
            [0.0, 0.0, 0.0, 1.0]
        }
    } else {
        color
    };
    let mut label_block = block(text, rect, px, ink, TextRole::ToolButton);
    label_block.align = TextAlign::Center;
    label_block.max_lines = 2;
    let mut layout = label_block.layout_in_rect(rect, [3.0, 2.0]);
    if layout.truncated && rect[3] >= 22.0 {
        label_block.pixel_size = px.min((rect[3] - 6.0) / 14.0);
        layout = label_block.layout_in_rect(rect, [3.0, 2.0]);
    }
    let incomplete_review =
        matches!(action, AssistantUiAction::ConfirmSettings(_)) && layout.truncated;
    let actionable = enabled && !incomplete_review;
    if actionable {
        scene.quads.push(CandidateQuad::rounded(
            rect,
            if primary { accent } else { surface },
            6.0,
        ));
    } else {
        label_block.color = [color[0], color[1], color[2], 0.68];
        layout = label_block.layout_in_rect(rect, [3.0, 2.0]);
    }
    if !primary || !actionable {
        let border = [
            color[0],
            color[1],
            color[2],
            if actionable { 0.25 } else { 0.12 },
        ];
        scene
            .quads
            .push(CandidateQuad::outline(rect, border, 6.0, 0.85));
    }
    push_layout(scene, layout, rect);
    if actionable {
        targets.push(Target { action, rect });
    }
}

fn empty_scene() -> RenderScene {
    RenderScene {
        quads: Vec::new(),
        text_quads: Vec::new(),
        atlas_glyphs: Vec::new(),
        text_sections: Vec::new(),
        hit_targets: Vec::new(),
        interactive_targets: Vec::new(),
        sentence_candidate_truncated: Vec::new(),
        next_token_candidate_truncated: Vec::new(),
        handwriting_candidate_truncated: Vec::new(),
        settings_option_truncated: Vec::new(),
        candidate_viewport: None,
        settings_scroll_metadata: None,
        settings_focus_targets: Vec::new(),
        labels: Vec::new(),
        selected_label: None,
        draft_text: String::new(),
    }
}
