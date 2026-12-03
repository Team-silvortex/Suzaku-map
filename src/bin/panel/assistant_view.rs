//! Memory-only local-operation proposals. This view never evaluates or executes.
use suzaku_map::{
    ime::gpu::{
        CandidateQuad, DisplayTextScale, PanelChromeState, RenderScene, TextAlign, TextBlock,
        TextRole, TextSection, ThemePreset,
    },
    ui::UiLanguage,
};
use winit::event::DeviceId;

const MAX_COMPOSER_BYTES: usize = 2048;
const MAX_COMPOSER_SCALARS: usize = 512;
const MAX_MESSAGE_BYTES: usize = 4096;
const MAX_MESSAGE_SCALARS: usize = 1024;
const MAX_MESSAGES: usize = 16;
const TITLE: &str = "Local operation assistant";
const MODEL: &str = "Model not connected";
const BOUNDARY: &str = "Return to target field and authorize once in candidate panel";
const READY: &str = "Ready to prepare a local proposal";
const QUICK: [(&str, &str); 6] = [
    ("Read draft", "/draft"),
    ("List candidates", "/candidates"),
    ("Next candidate", "/next"),
    ("Backspace", "/backspace"),
    ("Continue", "/continue"),
    ("Clear", "/clear"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AssistantUiAction {
    Prepare,
    Quick(&'static str),
    Cancel,
    Close,
    FocusComposer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PointerSource {
    Mouse,
    Touch(DeviceId, u64),
}

#[derive(Clone, Copy, PartialEq)]
struct Target {
    action: AssistantUiAction,
    rect: [f32; 4],
}

#[derive(Clone)]
struct Geometry {
    generation: u64,
    targets: Vec<Target>,
    composer: Option<[f32; 4]>,
}

struct Press {
    target: Target,
    source: PointerSource,
    generation: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct SceneKey {
    size: [u32; 2],
    language: UiLanguage,
    scale: DisplayTextScale,
    theme: ThemePreset,
}

// Intentionally not Debug/Serialize: neither the composer nor the in-memory
// conversation belongs in diagnostic output, preferences or a model request.
struct Message {
    role: &'static str,
    text: String,
}

pub(super) struct AssistantView {
    composer: String,
    preedit: String,
    preedit_cursor: usize,
    /// IME ownership is not inferred from retained preview text: an oversized
    /// nonempty preedit is discarded but must still suppress command keys.
    ime_active: bool,
    messages: Vec<Message>,
    plan: Option<String>,
    status: &'static str,
    generation: u64,
    key: Option<SceneKey>,
    prepared: Option<Geometry>,
    visible: Option<Geometry>,
    press: Option<Press>,
}

impl AssistantView {
    pub(super) fn new() -> Self {
        Self {
            composer: String::new(),
            preedit: String::new(),
            preedit_cursor: 0,
            ime_active: false,
            messages: Vec::new(),
            plan: None,
            status: READY,
            generation: 0,
            key: None,
            prepared: None,
            visible: None,
            press: None,
        }
    }

    pub(super) fn composer(&self) -> &str {
        &self.composer
    }

    pub(super) fn append(&mut self, text: &str) -> bool {
        if text.is_empty()
            || self.is_composing()
            || !valid_composer(text)
            || self.composer.len() + text.len() > MAX_COMPOSER_BYTES
            || self.composer.chars().count() + text.chars().count() > MAX_COMPOSER_SCALARS
        {
            return false;
        }
        self.composer.push_str(text);
        self.invalidate();
        true
    }

    pub(super) fn backspace(&mut self) -> bool {
        if self.is_composing() || self.composer.pop().is_none() {
            return false;
        }
        self.invalidate();
        true
    }

    pub(super) fn clear_preedit(&mut self) {
        if self.ime_active || !self.preedit.is_empty() || self.preedit_cursor != 0 {
            self.preedit.clear();
            self.preedit_cursor = 0;
            self.ime_active = false;
            self.invalidate();
        }
    }

    pub(super) fn set_preedit(&mut self, text: &str, cursor: Option<(usize, usize)>) -> bool {
        if !valid_composer(text)
            || self.composer.len() + text.len() > MAX_COMPOSER_BYTES
            || self.composer.chars().count() + text.chars().count() > MAX_COMPOSER_SCALARS
        {
            // Do not retain rejected text, or leave an older visible preview.
            // Its nonempty IME ownership still blocks Enter/Backspace until an
            // explicit empty preedit, Commit, Disabled or focus cleanup.
            self.preedit.clear();
            self.preedit_cursor = 0;
            self.ime_active = !text.is_empty();
            self.invalidate();
            return false;
        }
        let mut offset = cursor
            .map_or(text.len(), |(start, _)| start)
            .min(text.len());
        while !text.is_char_boundary(offset) {
            offset -= 1;
        }
        let cursor = text[..offset].chars().count();
        let active = !text.is_empty();
        if self.preedit == text && self.preedit_cursor == cursor && self.ime_active == active {
            return false;
        }
        self.preedit = text.into();
        self.preedit_cursor = cursor;
        self.ime_active = active;
        self.invalidate();
        true
    }

    pub(super) fn is_composing(&self) -> bool {
        self.ime_active
    }

    pub(super) fn set_status(&mut self, status: &'static str) {
        if self.status != status {
            self.status = status;
            self.invalidate();
        }
    }

    pub(super) fn add_message(&mut self, role: &'static str, text: &str) {
        let role = match role {
            "user" | "You" => "You",
            "assistant" | "Assistant" => "Assistant",
            _ => "System",
        };
        if self.messages.len() == MAX_MESSAGES {
            self.messages.remove(0);
        }
        self.messages.push(Message {
            role,
            text: bounded_body(text),
        });
        self.invalidate();
    }

    pub(super) fn set_plan(&mut self, plan: Option<&str>) {
        let plan = plan.map(bounded_body);
        if self.plan != plan {
            self.plan = plan;
            self.invalidate();
        }
    }

    pub(super) fn invalidate(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.prepared = None;
        self.visible = None;
        self.press = None;
    }

    pub(super) fn presented(&mut self) {
        self.visible = self.prepared.clone();
    }

    pub(super) fn unpresent(&mut self) {
        // Ordinary redraw temporarily retires the shown geometry, not a valid
        // press. The owner uses invalidate() for a failed surface or content
        // transition. A release without a fresh presentation still fails.
        self.visible = None;
    }

    pub(super) fn composer_rect(&self) -> Option<[f32; 4]> {
        self.visible.as_ref()?.composer
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn test_last_message(&self) -> Option<(&str, &str)> {
        self.messages
            .last()
            .map(|message| (message.role, message.text.as_str()))
    }

    #[cfg(test)]
    pub(super) fn test_action_rect(&self, action: AssistantUiAction) -> Option<[f32; 4]> {
        self.visible
            .as_ref()?
            .targets
            .iter()
            .find(|target| target.action == action)
            .map(|target| target.rect)
    }

    pub(super) fn press(&mut self, point: [f32; 2], source: PointerSource) -> bool {
        if self.press.take().is_some() {
            return false;
        }
        let Some(geometry) = &self.visible else {
            return false;
        };
        let Some(target) = geometry
            .targets
            .iter()
            .find(|target| inside(point, target.rect))
        else {
            return false;
        };
        self.press = Some(Press {
            target: *target,
            source,
            generation: geometry.generation,
        });
        true
    }

    pub(super) fn release(
        &mut self,
        point: [f32; 2],
        source: PointerSource,
    ) -> Option<AssistantUiAction> {
        let press = self.press.take()?;
        let geometry = self.visible.as_ref()?;
        (press.source == source
            && press.generation == geometry.generation
            && geometry.targets.contains(&press.target)
            && inside(point, press.target.rect))
        .then_some(press.target.action)
    }

    pub(super) fn scene(&mut self, size: [u32; 2], chrome: &PanelChromeState) -> RenderScene {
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
        let scale = (width / 640.0).clamp(0.72, 1.1);
        let px = chrome.text_scale.label_pixel_size() * scale;
        let line = px * 7.0 + 3.0 * scale;
        let gap = 6.0 * scale;
        let margin = 10.0 * scale;
        let inner = (width - 2.0 * margin).max(1.0);
        let row = (line + 10.0 * scale).max(28.0 * scale);
        let (surface, text, accent) = chrome.theme_preset.tooltip_colors();
        scene.quads.push(CandidateQuad::rounded(
            viewport,
            chrome.theme_preset.page_background(),
            0.0,
        ));
        let mut y = margin;
        label(
            &mut scene,
            ui.tr(TITLE),
            [margin, y, inner, line * 1.2],
            px * 1.1,
            text,
            TextRole::HeaderTitle,
        );
        y += line * 1.2 + gap;
        label(
            &mut scene,
            ui.tr(MODEL),
            [margin, y, inner, line],
            px * 0.88,
            text,
            TextRole::HeaderStatus,
        );
        y += line + gap;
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

        let mut targets = Vec::new();
        let actions_y = height - margin - row;
        let status_height = line * 1.5;
        let status_y = actions_y - gap - status_height;
        let mut composer_height = line * 2.0 + 16.0 * scale;
        let mut composer_y = status_y - gap - composer_height;
        let quick_height = row * 2.0 + gap;
        let mut quick_y = composer_y - gap - quick_height;
        let show_quick = quick_y >= y + gap;
        if !show_quick {
            composer_height = line + 14.0 * scale;
            composer_y = status_y - gap - composer_height;
            quick_y = composer_y;
        }

        // A very short viewport remains closable, but does not expose an active
        // Prepare control while the explanation and composer cannot both fit.
        let enough_room = composer_y >= y + gap && actions_y >= margin;
        if enough_room {
            let history_bottom = if show_quick {
                quick_y - gap
            } else {
                composer_y - gap
            };
            self.history(
                &mut scene,
                ui,
                [margin, y, inner, (history_bottom - y).max(0.0)],
                px * 0.92,
                line,
                text,
            );
            if show_quick {
                let chip = (inner - 2.0 * gap) / 3.0;
                for (index, (caption, command)) in QUICK.iter().enumerate() {
                    let rect = [
                        margin + (index % 3) as f32 * (chip + gap),
                        quick_y + (index / 3) as f32 * (row + gap),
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
                        true,
                    );
                }
            }
            let composer_rect = [margin, composer_y, inner, composer_height];
            scene
                .quads
                .push(CandidateQuad::rounded(composer_rect, surface, 6.0 * scale));
            scene.quads.push(CandidateQuad::outline(
                composer_rect,
                accent,
                6.0 * scale,
                0.8,
            ));
            let input = [
                margin + gap,
                composer_y + gap,
                inner - gap * 2.0,
                composer_height - gap * 2.0,
            ];
            let preview = format!("{}{}", self.composer, self.preedit);
            if preview.is_empty() {
                label(
                    &mut scene,
                    ui.tr("Assistant input"),
                    input,
                    px,
                    text,
                    TextRole::InputLabel,
                );
            } else {
                let caret_index = self.composer.chars().count() + self.preedit_cursor;
                let (layout, caret) = block(&preview, input, px, text, TextRole::InputValue)
                    .layout_input_line(input, caret_index, 1.2 * scale);
                push_layout(&mut scene, layout, input);
                scene.quads.push(CandidateQuad::rounded(caret, accent, 0.0));
            }
            targets.push(Target {
                action: AssistantUiAction::FocusComposer,
                rect: composer_rect,
            });
            label(
                &mut scene,
                ui.tr(self.status),
                [margin, status_y, inner, status_height],
                px * 0.8,
                text,
                TextRole::HeaderStatus,
            );
            let action_width = (inner - 2.0 * gap) / 3.0;
            for (index, (action, caption)) in [
                (AssistantUiAction::Prepare, "Prepare proposal"),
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
                    action != AssistantUiAction::Prepare
                        || (!self.composer.trim().is_empty() && !self.is_composing()),
                );
            }
            self.prepared = Some(Geometry {
                generation: self.generation,
                targets,
                composer: Some(composer_rect),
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
            });
        }
        clip_scene(&mut scene, viewport);
        scene
    }

    fn history(
        &self,
        scene: &mut RenderScene,
        ui: UiLanguage,
        rect: [f32; 4],
        px: f32,
        line: f32,
        color: [f32; 4],
    ) {
        if rect[3] < line * 2.0 {
            return;
        }
        // Only recent, individually bounded text is laid out. Neither history
        // growth nor hidden messages can cause an unbounded glyph allocation.
        let messages = self.messages.iter().rev().take(3).collect::<Vec<_>>();
        let slots = messages.len() + usize::from(self.plan.is_some());
        if slots == 0 {
            label(
                scene,
                ui.tr("Proposals do not run in this window"),
                rect,
                px,
                color,
                TextRole::ToolLabel,
            );
            return;
        }
        let slot = rect[3] / slots as f32;
        let mut y = rect[1];
        for message in messages.into_iter().rev() {
            label(
                scene,
                ui.tr(message.role),
                [rect[0], y, rect[2], line],
                px * 0.84,
                color,
                TextRole::ToolLabel,
            );
            label(
                scene,
                &message.text,
                [rect[0], y + line, rect[2], (slot - line).max(0.0)],
                px,
                color,
                TextRole::VoiceTranscript,
            );
            y += slot;
        }
        if let Some(plan) = &self.plan {
            label(
                scene,
                ui.tr("Proposed local operation"),
                [rect[0], y, rect[2], line],
                px * 0.84,
                color,
                TextRole::ToolLabel,
            );
            label(
                scene,
                plan,
                [rect[0], y + line, rect[2], (slot - line).max(0.0)],
                px,
                color,
                TextRole::VoiceTranscript,
            );
        }
    }
}

fn valid_composer(text: &str) -> bool {
    text.len() <= MAX_COMPOSER_BYTES
        && text.chars().count() <= MAX_COMPOSER_SCALARS
        && !text.chars().any(char::is_control)
}

fn bounded_body(text: &str) -> String {
    let mut result = String::new();
    for ch in text.chars().take(MAX_MESSAGE_SCALARS) {
        let ch = if ch.is_control() { ' ' } else { ch };
        if result.len() + ch.len_utf8() > MAX_MESSAGE_BYTES {
            break;
        }
        result.push(ch);
    }
    result
}

fn inside([x, y]: [f32; 2], [left, top, width, height]: [f32; 4]) -> bool {
    x.is_finite() && y.is_finite() && x >= left && x < left + width && y >= top && y < top + height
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
        max_lines: ((rect[3] / (px * 7.0 + 2.0)).floor() as usize).max(1),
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
    scene.quads.push(CandidateQuad::rounded(rect, surface, 5.0));
    scene.quads.push(CandidateQuad::outline(
        rect,
        accent,
        5.0,
        if enabled { 0.8 } else { 0.35 },
    ));
    let mut label_block = block(text, rect, px, color, TextRole::ToolButton);
    label_block.align = TextAlign::Center;
    label_block.max_lines = 2;
    push_layout(scene, label_block.layout_in_rect(rect, [3.0, 2.0]), rect);
    if enabled {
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
        settings_scroll_metadata: None,
        settings_focus_targets: Vec::new(),
        labels: Vec::new(),
        selected_label: None,
        draft_text: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prepared() -> AssistantView {
        let mut view = AssistantView::new();
        assert!(view.append("/draft"));
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        view
    }

    fn point(view: &AssistantView, action: AssistantUiAction) -> [f32; 2] {
        let rect = view
            .visible
            .as_ref()
            .unwrap()
            .targets
            .iter()
            .find(|target| target.action == action)
            .unwrap()
            .rect;
        [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5]
    }

    #[test]
    fn composer_preserves_literal_spaces_and_unicode_with_scalar_backspace() {
        let mut view = AssistantView::new();
        assert!(view.append("  日本😀e\u{301}  "));
        assert_eq!(view.composer(), "  日本😀e\u{301}  ");
        assert!(view.backspace());
        assert!(view.backspace());
        assert!(view.backspace());
        assert_eq!(view.composer(), "  日本😀e");
        assert!(!view.append("\n"));
        assert!(!view.append("\r"));
        assert!(!view.append("\t"));
        assert!(!view.append("\0"));
        assert_eq!(view.composer(), "  日本😀e");
    }

    #[test]
    fn composer_limits_are_atomic_in_bytes_and_scalars() {
        let mut view = AssistantView::new();
        assert!(view.append(&"😀".repeat(512)));
        assert_eq!(view.composer().len(), 2048);
        assert!(!view.append("x"));
        assert_eq!(view.composer().chars().count(), 512);
        let mut ascii = AssistantView::new();
        assert!(ascii.append(&"x".repeat(512)));
        assert!(!ascii.append("x"));
        assert!(!AssistantView::new().append(&"x".repeat(513)));
    }

    #[test]
    fn preedit_is_render_only_and_byte_cursor_never_slices_a_scalar() {
        let mut view = AssistantView::new();
        view.append("literal ");
        assert!(view.set_preedit("😀日本", Some((1, usize::MAX))));
        assert_eq!(view.preedit_cursor, 0);
        assert_eq!(view.composer(), "literal ");
        assert!(view.is_composing());
        assert!(!view.append("duplicate"));
        assert!(!view.backspace());
        assert!(view.set_preedit("😀日本", Some((5, 5))));
        assert_eq!(view.preedit_cursor, 1);
        view.clear_preedit();
        assert!(!view.is_composing());
        assert!(view.append("😀日本"));
        assert_eq!(view.composer(), "literal 😀日本");
    }

    #[test]
    fn invalid_or_overbudget_preedit_cannot_leave_an_old_composition() {
        let mut view = AssistantView::new();
        view.set_preedit("pending", None);
        assert!(!view.set_preedit("\n", None));
        assert!(view.preedit.is_empty());
        assert!(view.is_composing());
        assert!(!view.append("must not become a physical-key duplicate"));
        assert!(!view.backspace());
        view.clear_preedit();
        assert!(!view.is_composing());
        view.append(&"x".repeat(511));
        assert!(!view.set_preedit("two", None));
        assert!(view.preedit.is_empty());
        assert!(view.is_composing());
        assert_eq!(view.composer().len(), 511);
        assert!(view.set_preedit("", None));
        assert!(!view.is_composing());
        assert_eq!(view.composer().len(), 511);
    }

    #[test]
    fn rejected_nonempty_preedit_still_disables_prepare_and_retires_old_presses() {
        for invalid in ["\n".to_string(), "x".repeat(MAX_COMPOSER_SCALARS + 1)] {
            let mut view = prepared();
            let at = point(&view, AssistantUiAction::Prepare);
            assert!(view.press(at, PointerSource::Mouse));
            assert!(!view.set_preedit(&invalid, None));
            assert!(view.is_composing());
            assert!(view.preedit.is_empty());
            assert_eq!(view.composer(), "/draft");
            view.scene([640, 560], &PanelChromeState::default());
            view.presented();
            assert_eq!(view.release(at, PointerSource::Mouse), None);
            assert!(
                !view
                    .visible
                    .as_ref()
                    .unwrap()
                    .targets
                    .iter()
                    .any(|target| target.action == AssistantUiAction::Prepare)
            );
            view.clear_preedit();
            assert!(!view.is_composing());
            view.scene([640, 560], &PanelChromeState::default());
            view.presented();
            assert!(
                view.visible
                    .as_ref()
                    .unwrap()
                    .targets
                    .iter()
                    .any(|target| target.action == AssistantUiAction::Prepare)
            );
        }
    }

    #[test]
    fn messages_and_plan_are_bounded_memory_not_grants_or_source_execution() {
        let mut view = AssistantView::new();
        let raw = "😀".repeat(5000);
        for _ in 0..100 {
            view.add_message("assistant", &raw);
        }
        view.set_plan(Some(&raw));
        assert_eq!(view.messages.len(), MAX_MESSAGES);
        assert!(
            view.messages
                .iter()
                .all(|message| message.text.len() <= MAX_MESSAGE_BYTES
                    && message.text.chars().count() <= MAX_MESSAGE_SCALARS)
        );
        assert_eq!(view.plan.as_ref().unwrap().len(), MAX_MESSAGE_BYTES);
        assert!(view.composer().is_empty());
        view.add_message("unknown", "unsafe\0body");
        assert_eq!(view.messages.last().unwrap().role, "System");
        assert!(!view.messages.last().unwrap().text.contains('\0'));
    }

    #[test]
    fn gestures_need_presented_geometry_and_the_matching_pointer() {
        let mut view = prepared();
        let at = point(&view, AssistantUiAction::Prepare);
        view.unpresent();
        assert!(!view.press(at, PointerSource::Mouse));
        view.presented();
        assert!(view.press(at, PointerSource::Touch(DeviceId::dummy(), 7)));
        assert_eq!(
            view.release(at, PointerSource::Touch(DeviceId::dummy(), 8)),
            None
        );
        assert!(view.press(at, PointerSource::Mouse));
        assert_eq!(
            view.release(at, PointerSource::Mouse),
            Some(AssistantUiAction::Prepare)
        );
        assert_eq!(view.release(at, PointerSource::Mouse), None);
    }

    #[test]
    fn content_resize_and_surface_failure_retire_pressed_intent() {
        for mutation in 0..5 {
            let mut view = prepared();
            let at = point(&view, AssistantUiAction::Prepare);
            assert!(view.press(at, PointerSource::Mouse));
            match mutation {
                0 => {
                    view.append(" ");
                }
                1 => view.set_plan(Some("proposal")),
                2 => view.set_status("Proposal ready"),
                3 => {
                    view.scene([650, 560], &PanelChromeState::default());
                }
                _ => view.invalidate(),
            }
            view.presented();
            assert_eq!(view.release(at, PointerSource::Mouse), None);
        }
    }

    #[test]
    fn ordinary_redraw_keeps_a_matching_press_but_unpresented_release_fails() {
        let mut view = prepared();
        let at = point(&view, AssistantUiAction::Prepare);
        assert!(view.press(at, PointerSource::Mouse));
        view.unpresent();
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert_eq!(
            view.release(at, PointerSource::Mouse),
            Some(AssistantUiAction::Prepare)
        );
        assert!(view.press(at, PointerSource::Mouse));
        view.unpresent();
        assert_eq!(view.release(at, PointerSource::Mouse), None);
        view.presented();
        assert_eq!(view.release(at, PointerSource::Mouse), None);
    }

    #[test]
    fn quick_buttons_only_return_fixed_prepare_intents() {
        let mut view = prepared();
        for (_, command) in QUICK {
            let action = AssistantUiAction::Quick(command);
            let at = point(&view, action);
            assert!(view.press(at, PointerSource::Mouse));
            assert_eq!(view.release(at, PointerSource::Mouse), Some(action));
            assert_eq!(view.composer(), "/draft");
        }
        assert!(!view.press([f32::NAN, 0.0], PointerSource::Mouse));
    }

    #[test]
    fn prepare_is_disabled_for_empty_or_pending_ime_text() {
        let mut view = AssistantView::new();
        view.append("  ");
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(
            !view
                .visible
                .as_ref()
                .unwrap()
                .targets
                .iter()
                .any(|target| target.action == AssistantUiAction::Prepare)
        );
        view.append("/draft");
        view.set_preedit("未確定", None);
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(
            !view
                .visible
                .as_ref()
                .unwrap()
                .targets
                .iter()
                .any(|target| target.action == AssistantUiAction::Prepare)
        );
    }

    #[test]
    fn scenes_clip_multilingual_content_and_targets_to_the_viewport() {
        for language in UiLanguage::ALL.into_iter().skip(1) {
            for size in [[400, 220], [480, 420], [640, 560], [960, 800]] {
                for scale in [
                    DisplayTextScale::Small,
                    DisplayTextScale::Medium,
                    DisplayTextScale::Large,
                ] {
                    let mut view = AssistantView::new();
                    view.add_message("user", "中文 日本語 한국어 français português e\u{301}");
                    view.add_message("assistant", "Local text only");
                    view.set_plan(Some("suzaku.candidates.next(revision: 7)"));
                    view.append("  日本😀  ");
                    let chrome = PanelChromeState {
                        ui_language: language,
                        text_scale: scale,
                        ..Default::default()
                    };
                    let scene = view.scene(size, &chrome);
                    view.presented();
                    assert!(
                        view.visible
                            .as_ref()
                            .unwrap()
                            .targets
                            .iter()
                            .any(|target| target.action == AssistantUiAction::Close)
                    );
                    for target in &view.visible.as_ref().unwrap().targets {
                        assert!(target.rect[0] >= 0.0 && target.rect[1] >= 0.0);
                        assert!(target.rect[0] + target.rect[2] <= size[0] as f32 + 0.001);
                        assert!(target.rect[1] + target.rect[3] <= size[1] as f32 + 0.001);
                    }
                    for glyph in scene.atlas_glyphs {
                        let clip = glyph
                            .clip_rect
                            .expect("every assistant glyph has a viewport");
                        assert!(clip.iter().all(|value| value.is_finite()));
                        assert!(clip[0] >= 0.0 && clip[1] >= 0.0);
                        assert!(clip[0] + clip[2] <= size[0] as f32 + 0.001);
                        assert!(clip[1] + clip[3] <= size[1] as f32 + 0.001);
                    }
                }
            }
        }
    }

    #[test]
    fn zero_size_has_no_prepared_or_presented_action() {
        let mut view = prepared();
        let scene = view.scene([0, 0], &PanelChromeState::default());
        view.presented();
        assert!(scene.quads.is_empty());
        assert!(view.visible.is_none());
        assert!(view.composer_rect().is_none());
    }

    #[test]
    fn composer_scene_keeps_spaces_and_ime_preview_without_mutating_committed_text() {
        let mut view = AssistantView::new();
        view.append("  日本  ");
        view.set_preedit("😀", Some((4, 4)));
        let scene = view.scene([640, 560], &PanelChromeState::default());
        let input = scene
            .text_sections
            .iter()
            .find(|section| section.role == TextRole::InputValue)
            .unwrap();
        assert_eq!(input.layouts[0].lines, ["  日本  😀"]);
        assert_eq!(view.composer(), "  日本  ");
        assert!(scene.atlas_glyphs.iter().any(|glyph| glyph.ch == '日'));
        assert!(scene.atlas_glyphs.iter().any(|glyph| glyph.ch == '😀'));
    }

    #[test]
    fn every_assistant_owned_label_has_seven_translations() {
        let catalog = include_str!("../../ui/catalog.tsv");
        for key in [
            TITLE,
            MODEL,
            BOUNDARY,
            READY,
            "Assistant input",
            "Prepare proposal",
            "Close assistant",
            "Proposals do not run in this window",
            "Proposed local operation",
            "You",
            "Assistant",
            "Authorize once",
            "Cancel assistant action",
            "Proposal ready",
            "Unsupported local command",
            "Return to a public target field",
            "Native operation pending",
            "Operation confirmed",
            "Operation unconfirmed; prepare again",
            "Proposal cancelled",
            "Native target changed",
            "Native assistant unavailable on this platform",
            "Read draft",
            "Read seed",
            "List candidates",
            "Next candidate",
            "Previous candidate",
            "Select candidate",
            "Adopt candidate",
            "Append text",
            "Replace draft",
            "Clear draft",
            "Backspace",
            "Continue input",
            "Read language",
            "Read revision",
            "Count candidates",
            "Read selected candidate index",
            "Read composition mode",
            "Read candidate kind",
            "Read candidate source",
            "Read candidate ranking weight",
        ] {
            let rows = catalog
                .lines()
                .filter(|row| row.split('\t').next() == Some(key))
                .collect::<Vec<_>>();
            assert_eq!(
                rows.len(),
                1,
                "missing or duplicate assistant resource: {key}"
            );
            let fields = rows[0].split('\t').collect::<Vec<_>>();
            assert_eq!(
                fields.len(),
                8,
                "assistant resource needs seven translations: {key}"
            );
            for (index, language) in UiLanguage::ALL.into_iter().skip(2).enumerate() {
                assert!(!fields[index + 1].trim().is_empty());
                assert_eq!(
                    language.tr(key),
                    fields[index + 1],
                    "assistant lookup failed: {} / {key}",
                    language.id()
                );
            }
        }
        let mut view = AssistantView::new();
        view.add_message("user", "Model not connected");
        assert_eq!(
            view.messages[0].text, "Model not connected",
            "user text must never be localized"
        );
    }
}
