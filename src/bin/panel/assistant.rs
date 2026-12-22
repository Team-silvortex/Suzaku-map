//! A local proposal is not execution authority. Only a matching, successfully
//! presented non-focusing main-panel gesture authorizes one native operation.
use super::assistant_plan::{self, AssistantPlan, SettingsTask};
use super::assistant_view::PointerSource;
use super::{PanelState, PanelWindowKind};
use suzaku_map::ime::{
    companion::NativeComposition,
    gpu::{
        CandidateQuad, PanelChromeState, RenderScene, TextAlign, TextBlock, TextLayout, TextRole,
        TextSection,
    },
};
use suzaku_map::languages::BuiltinLanguage;
use suzaku_map::leselang::settings::SettingsPreview;
use suzaku_map::prediction::PredictionOutput;

const RETURN_TO_TARGET: &str = "Return to a public target field";

#[derive(Clone, PartialEq, Eq)]
struct Target {
    host: String,
    context: u64,
    revision: u64,
}

impl From<&NativeComposition> for Target {
    fn from(frame: &NativeComposition) -> Self {
        Self {
            host: frame.host.clone(),
            context: frame.context,
            revision: frame.revision,
        }
    }
}

#[derive(Default)]
pub(super) struct AssistantControl {
    pub enabled: bool,
    pub open_requested: bool,
    plan: Option<AssistantPlan>,
    generation: u64,
    awaiting_mode: Option<(u64, PredictionOutput)>,
    input_language: Option<BuiltinLanguage>,
    language_revision: u64,
    awaiting_language: Option<(u64, BuiltinLanguage)>,
    owned_input: bool,
    owned_context: Option<(String, u64)>,
    pub status: Option<&'static str>,
    pub output: Option<String>,
    #[cfg(target_os = "linux")]
    session: Option<suzaku_map::leselang::native_session::NativeSession>,
    strip: Strip,
}

/// Bound to the presented proposal and settings, never to an input field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SettingsReview {
    proposal: u64,
    revision: u64,
    current: PredictionOutput,
    pub task: SettingsTask,
    pub translation_active: bool,
    pub ready: bool,
}

impl SettingsReview {
    /// Only describe a change when the host has confirmed the starting mode.
    pub(super) fn completion_change(self, ui: suzaku_map::ui::UiLanguage) -> Option<String> {
        let SettingsTask::SetCompletion(next) = self.task else {
            return None;
        };
        (self.ready && self.current != next).then(|| {
            format!(
                "{} → {}",
                ui.tr(completion_status(self.current)),
                ui.tr(completion_status(next))
            )
        })
    }
}

impl AssistantControl {
    pub fn settings_task(&self) -> Option<SettingsTask> {
        self.plan.as_ref()?.settings_task()
    }

    pub fn observe_input_language(&mut self, language: BuiltinLanguage) {
        if self.input_language != Some(language) {
            self.input_language = Some(language);
            self.language_revision = self.language_revision.wrapping_add(1);
        }
    }

    pub fn settings_review(
        &self,
        chrome: &PanelChromeState,
        ready: bool,
    ) -> Option<SettingsReview> {
        let task = self.settings_task()?;
        // Reconfiguring input invalidates a translation. Keep a pending request
        // or a result the user is reviewing until they finish it explicitly.
        use suzaku_map::ime::gpu::TranslationPhase;
        let translation_active = matches!(task, SettingsTask::InputLanguage(id) if self.input_language != Some(id))
            && matches!(
                chrome.translation.phase,
                TranslationPhase::Pending | TranslationPhase::Ready
            );
        let (revision, available) = match task {
            SettingsTask::InputLanguage(_) => (
                self.language_revision,
                self.input_language.is_some() && self.awaiting_language.is_none(),
            ),
            SettingsTask::Translation(_) => (self.generation, true),
            _ => (
                chrome.completion_edit_generation,
                !chrome.completion_pending,
            ),
        };
        Some(SettingsReview {
            proposal: self.generation,
            revision,
            current: chrome.completion_mode,
            task,
            translation_active,
            ready: self.enabled && ready && available && !translation_active,
        })
    }

    /// Consume a fresh review once. Return true only when the owner must
    /// perform the displayed action after successful settings admission.
    pub fn confirm_settings(
        &mut self,
        chrome: &mut PanelChromeState,
        review: SettingsReview,
        ready: bool,
    ) -> bool {
        if !review.ready || self.settings_review(chrome, ready) != Some(review) {
            return false;
        }
        let Some(plan) = self.plan.take() else {
            return false;
        };
        self.generation = self.generation.wrapping_add(1);
        self.strip.invalidate();
        let mut settings = SettingsPreview::new(review.current, review.revision);
        if settings
            .dispatch(
                plan.operation(),
                &plan.arguments(review.revision),
                &[plan.capability().into()],
            )
            .is_err()
        {
            self.status = Some("Operation unconfirmed; prepare again");
            return false;
        }
        if let Some(language) = settings.input_language() {
            if self.input_language == Some(language) {
                self.status = Some("Input language already selected");
                return false;
            }
            self.awaiting_language = Some((self.generation, language));
            self.status = Some("Switching input language");
            return true;
        }
        if settings.translation_target().is_some() {
            return true;
        }
        if settings.mode() == review.current {
            self.status = Some(completion_status(review.current));
            return false;
        }
        chrome.request_completion_mode(settings.mode());
        self.awaiting_mode = Some((self.generation, settings.mode()));
        self.status = Some("Saving completion mode");
        true
    }

    pub fn finish_completion(&mut self, confirmed: Option<PredictionOutput>) {
        if let Some((generation, expected)) = self.awaiting_mode.take()
            && generation == self.generation
        {
            self.status = Some(if confirmed == Some(expected) {
                completion_status(expected)
            } else {
                "Operation unconfirmed; prepare again"
            });
        }
    }

    pub fn finish_language(&mut self, language: BuiltinLanguage, success: bool) {
        if let Some((generation, expected)) = self.awaiting_language.take()
            && self.generation == generation
        {
            self.status = Some(
                if success && expected == language && self.input_language == Some(language) {
                    "Input language switched"
                } else {
                    "Operation unconfirmed; prepare again"
                },
            );
        }
    }

    pub fn prepare(&mut self, text: &str) -> Result<&'static str, &'static str> {
        if self.pending() {
            return Err("Native operation pending");
        }
        let plan = match assistant_plan::parse(text) {
            Ok(plan) => plan,
            Err(_) => {
                self.cancel_proposal();
                self.status = Some("Unsupported local command");
                return Err("Unsupported local command");
            }
        };
        let label = plan.label();
        self.plan = Some(plan);
        self.generation = self.generation.wrapping_add(1);
        self.status = Some("Proposal ready");
        self.strip.invalidate();
        Ok(label)
    }

    pub fn plan_label(&self) -> Option<&'static str> {
        self.plan.as_ref().map(AssistantPlan::label)
    }

    pub fn prepare_model(
        &mut self,
        proposal: &suzaku_map::assistant::AssistantProposal,
    ) -> Result<(), &'static str> {
        if self.pending() {
            return Err("Native operation pending");
        }
        let plan = assistant_plan::from_proposal(proposal)
            .map_err(|_| "Invalid assistant operation proposal")?;
        self.plan = Some(plan);
        self.generation = self.generation.wrapping_add(1);
        self.status = Some("Proposal ready");
        self.strip.invalidate();
        Ok(())
    }

    pub fn plan_preview(&self) -> Option<String> {
        self.plan.as_ref().map(AssistantPlan::preview)
    }

    pub fn pending(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            self.session
                .as_ref()
                .is_some_and(|session| session.is_pending())
        }
        #[cfg(not(target_os = "linux"))]
        {
            false
        }
    }

    pub fn cancel(&mut self) {
        #[cfg(target_os = "linux")]
        if let Some(session) = &mut self.session {
            session.cancel();
        }
        self.strip.invalidate();
    }

    pub fn cancel_proposal(&mut self) {
        let awaiting_receipt = self.pending()
            || self
                .awaiting_mode
                .is_some_and(|(id, _)| id == self.generation)
            || self
                .awaiting_language
                .is_some_and(|(id, _)| id == self.generation);
        self.cancel();
        if self.plan.take().is_some() {
            self.status = Some("Proposal cancelled");
        } else if awaiting_receipt {
            // The action was already handed off. Retiring its receipt cannot
            // establish that the host cancelled or rolled back the change.
            self.status = Some("Operation unconfirmed; prepare again");
        }
        self.generation = self.generation.wrapping_add(1);
    }

    pub fn own_input(&mut self, owned: bool, frame: Option<&NativeComposition>) {
        if owned || self.owned_input {
            self.observe_owned(frame);
        }
        if self.owned_input != owned {
            self.owned_input = owned;
            self.cancel();
        }
    }

    pub(super) fn editing_in_suzaku(&self) -> bool {
        self.enabled && self.owned_input
    }

    fn observe_owned(&mut self, frame: Option<&NativeComposition>) {
        if let Some(frame) = frame {
            match &mut self.owned_context {
                Some((host, context)) if *host == frame.host => {
                    *context = (*context).max(frame.context)
                }
                target => *target = Some((frame.host.clone(), frame.context)),
            }
        }
    }

    fn observe(&mut self, frame: Option<&NativeComposition>) {
        if self.owned_input {
            self.observe_owned(frame);
        }
        #[cfg(target_os = "linux")]
        if let Some(session) = &mut self.session {
            if let Some(frame) = frame {
                if session.observe_frame(frame).is_err() && session.is_uncertain() {
                    self.status = Some("Native target changed");
                }
            } else {
                session.cancel();
                self.status = Some("Native target changed");
            }
        }
        if frame.is_none() {
            self.strip.invalidate();
        }
    }

    fn eligible(&self, frame: &NativeComposition) -> bool {
        self.check_target(frame).is_ok()
    }

    fn check_target(&self, frame: &NativeComposition) -> Result<(), &'static str> {
        if !cfg!(target_os = "linux")
            || !self.enabled
            || self.settings_task().is_some()
            || self.owned_input
            || self.pending()
            || !frame.focused
            || frame.private
            || self
                .owned_context
                .as_ref()
                .is_some_and(|(host, context)| *host == frame.host && frame.context <= *context)
        {
            return Err(RETURN_TO_TARGET);
        }
        if let Some(plan) = &self.plan {
            // The undo buffer stays private to the input engine. A nonempty
            // seed is necessary, but only that owner can confirm an undo.
            if plan.requires_existing_draft() && frame.seed.is_empty() {
                return Err("No active draft");
            }
            let unavailable =
                |index: usize| frame.seed.is_empty() || index >= frame.candidates.len();
            if plan.needs_highlight() && unavailable(frame.selected) {
                return Err("Highlight a candidate first");
            }
            if plan.candidate_index().is_some_and(unavailable) {
                return Err("Candidate unavailable");
            }
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    fn execute(&mut self, frame: &NativeComposition) -> Result<(), &'static str> {
        use suzaku_map::leselang::native_session::{NativeDispatch, NativeSession};
        self.check_target(frame)?;
        let Some(plan) = self.plan.take() else {
            return Err("Proposal cancelled");
        };
        self.generation = self.generation.wrapping_add(1);
        self.strip.invalidate();
        // Each authorization is single-use, including a rejected operation.
        // Script/model text cannot supply grants or choose a different target.
        self.session = None;
        let path = suzaku_map::platform::linux_ime_sync::socket_path().ok_or(RETURN_TO_TARGET)?;
        let mut session = NativeSession::new_at(&path, frame, &[plan.capability().into()])
            .map_err(|_| "Operation unconfirmed; prepare again")?;
        let outcome = session
            .dispatch(plan.operation(), &plan.arguments(frame.revision), frame)
            .map_err(|_| "Operation unconfirmed; prepare again")?;
        match outcome {
            NativeDispatch::Read(value) => {
                self.output = Some(display_result(value));
                self.status = Some("Operation confirmed");
            }
            NativeDispatch::Queued => {
                self.status = Some("Native operation pending");
                self.session = Some(session);
            }
        }
        Ok(())
    }

    #[cfg(not(target_os = "linux"))]
    fn execute(&mut self, _: &NativeComposition) -> Result<(), &'static str> {
        Err("Native assistant unavailable on this platform")
    }

    pub fn poll(&mut self) -> Option<NativeComposition> {
        #[cfg(target_os = "linux")]
        if let Some(session) = self.session.as_mut() {
            match session.poll() {
                Ok(Some(receipt)) => {
                    self.status = Some("Operation confirmed");
                    self.session = None;
                    self.strip.invalidate();
                    return Some(receipt.frame);
                }
                Err(_) => {
                    self.status = Some("Operation unconfirmed; prepare again");
                    if !session.is_pending() {
                        self.session = None;
                    }
                    self.strip.invalidate();
                }
                Ok(None) => {}
            }
        }
        None
    }
}

fn completion_status(mode: PredictionOutput) -> &'static str {
    match mode {
        PredictionOutput::CompleteDraftReplacement => "Standard completion",
        PredictionOutput::SentenceContinuation => "Deep completion",
    }
}

#[cfg(target_os = "linux")]
fn display_result(value: serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text,
        serde_json::Value::Array(values) => values
            .into_iter()
            .enumerate()
            .filter_map(|(index, value)| {
                value.as_str().map(|text| format!("{}. {text}", index + 1))
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Button {
    Open,
    InsertDraft,
    Review,
    Execute,
    Cancel,
}

#[derive(Clone, PartialEq)]
struct Geometry {
    generation: u64,
    local_draft: Option<std::sync::Arc<str>>,
    target: Option<Target>,
    rectangles: Vec<(Button, [f32; 4])>,
}

#[derive(Default)]
struct Strip {
    prepared: Option<Geometry>,
    presented: Option<Geometry>,
    press: Option<(Button, PointerSource, Geometry)>,
}

impl Strip {
    fn invalidate(&mut self) {
        self.prepared = None;
        self.presented = None;
        self.press = None;
    }
    fn press(&mut self, point: [f32; 2], source: PointerSource) -> bool {
        if self.press.take().is_some() {
            return false;
        }
        let Some(geometry) = &self.presented else {
            return false;
        };
        let button = geometry
            .rectangles
            .iter()
            .find(|(_, rect)| contains(*rect, point))
            .map(|(button, _)| *button);
        self.press = button.map(|button| (button, source, geometry.clone()));
        button.is_some()
    }
    fn release(
        &mut self,
        point: [f32; 2],
        source: PointerSource,
    ) -> Option<(Button, Option<Target>)> {
        let (button, owner, geometry) = self.press.take()?;
        if owner != source || self.presented.as_ref() != Some(&geometry) {
            return None;
        }
        geometry
            .rectangles
            .iter()
            .any(|(candidate, rect)| *candidate == button && contains(*rect, point))
            .then_some((button, geometry.target))
    }
}

fn contains(rect: [f32; 4], point: [f32; 2]) -> bool {
    point[0].is_finite()
        && point[1].is_finite()
        && point[0] >= rect[0]
        && point[1] >= rect[1]
        && point[0] < rect[0] + rect[2]
        && point[1] < rect[1] + rect[3]
}

pub(super) enum StripAction {
    Open,
    InsertDraft,
    Execute,
    Cancel,
}

impl PanelState {
    pub(super) fn assistant_observe_native(&mut self, frame: Option<&NativeComposition>) {
        self.assistant_control.observe(frame);
    }
    pub(super) fn assistant_edit_pending(&self) -> bool {
        self.assistant_control.pending()
    }
    pub(super) fn assistant_cancel_native(&mut self) {
        self.assistant_control.cancel();
    }

    /// Receipt admission and presentation occupancy are separate transitions:
    /// a subscription may already have installed the receipt's revision, and
    /// an unsuccessful completion has no frame to install at all.
    pub(super) fn poll_assistant_native(&mut self) -> bool {
        let was_pending = self.assistant_edit_pending();
        let receipt = self.assistant_control.poll();
        let received = receipt.is_some();
        if let Some(frame) = receipt {
            self.receive_native_frame(Some(frame));
            self.update_native_position();
        }
        let busy_changed = self.sync_native_candidate_busy();
        received || busy_changed || was_pending != self.assistant_edit_pending()
    }

    pub(super) fn assistant_strip_height(&self) -> f32 {
        if self.kind == PanelWindowKind::Main
            && self.assistant_control.enabled
            && !self.chrome.compact_mode
        {
            let height = 42.0 * self.window_scale.clamp(0.65, 1.55);
            if self.bottom_layout_enabled()
                && let Some(monitor) = self.window.current_monitor()
            {
                let fits = suzaku_map::ime::gpu::with_font_metrics(
                    self.font_atlas.layout_metrics.clone(),
                    || {
                        super::bottom_layout::dock_reserve_fits(
                            monitor.size(),
                            self.window.scale_factor(),
                            self.window_scale,
                            &self.chrome,
                            height.ceil() as u32,
                        )
                    },
                );
                if !fits {
                    return 0.0;
                }
            }
            height
        } else {
            0.0
        }
    }

    fn chat_source(&self) -> Option<&str> {
        let draft = self.chrome.seed_text.as_str();
        (self.kind == PanelWindowKind::Main
            && self.assistant_control.enabled
            && self.assistant_control.plan.is_none()
            && !self.assistant_control.pending()
            && !self.native.showing
            && self.chrome.native_candidate_page.is_none()
            && !self.native_candidates_busy()
            && !self.chrome.compact_mode
            && !self.chrome.settings_open
            && !self.input_dispatch_guard
            && !self.text_input.composing()
            && !draft.trim().is_empty()
            && draft.chars().count() <= 512
            && !draft.chars().any(char::is_control))
        .then_some(draft)
    }

    pub(super) fn assistant_strip_scene(&mut self, scene: &mut RenderScene) {
        let height = self.assistant_strip_height();
        if height == 0.0 || self.size.height as f32 <= height + 40.0 {
            self.assistant_control.strip.invalidate();
            return;
        }
        let width = self.size.width as f32;
        let y = self.size.height as f32 - height;
        let available =
            !self.native_candidates_busy() && !self.is_focused && self.runs_without_window_focus;
        let bounds = [0.0, y, width, height];
        let (mut geometry, mut labels) = self.assistant_control.strip_layout(
            &self.chrome,
            bounds,
            self.native.frame.as_ref().filter(|_| available),
            self.runs_without_window_focus,
        );
        // Only a user gesture on a presented standalone draft may move it
        // into the private composer. No input connection or model call here.
        if let Some(draft) = self.chat_source() {
            let open = geometry.rectangles[0].1;
            let start = open[0] + open[2] + open[0];
            let end = width - open[0];
            let w = ((end - start) * 0.6).min(214.0);
            let rect = [end - w, open[1], w, open[3]];
            let ui = self.chrome.ui_language;
            let label = strip_label(
                &self.chrome,
                rect,
                ui.tr("Insert into chat"),
                TextRole::ToolButton,
            );
            if !label.truncated {
                geometry.local_draft = Some(draft.into());
                geometry.rectangles.push((Button::InsertDraft, rect));
                labels.truncate(1);
                if let Some(status) = self.assistant_control.status {
                    labels.push(strip_label(
                        &self.chrome,
                        [
                            start,
                            open[1],
                            (rect[0] - start - open[0]).max(0.0),
                            open[3],
                        ],
                        ui.tr(status),
                        TextRole::ToolLabel,
                    ));
                }
                labels.push(label);
            }
        }
        let (surface, _, accent) = self.chrome.theme_preset.tooltip_colors();
        scene.quads.push(CandidateQuad {
            rect: bounds,
            color: surface,
            ..Default::default()
        });
        // Paint exactly the targets available to this frame. Instructions and
        // failure messages are plain text, never a button with a dead hit area.
        for (_, rect) in &geometry.rectangles {
            scene.quads.push(CandidateQuad::rounded(
                *rect,
                self.chrome.theme_preset.page_background(),
                5.0,
            ));
            scene
                .quads
                .push(CandidateQuad::outline(*rect, accent, 5.0, 1.0));
        }
        for layout in labels {
            scene.text_quads.extend(layout.quads.iter().copied());
            scene
                .atlas_glyphs
                .extend(layout.atlas_glyphs.iter().cloned());
            scene.text_sections.push(TextSection {
                role: layout.role,
                layouts: vec![layout],
            });
        }
        let strip = &mut self.assistant_control.strip;
        if strip.prepared.as_ref() != Some(&geometry) {
            strip.press = None;
            strip.prepared = Some(geometry);
        }
    }

    pub(super) fn assistant_strip_presented(&mut self) {
        self.assistant_control.strip.presented = self.assistant_control.strip.prepared.clone();
    }
    pub(super) fn assistant_strip_unpresent(&mut self) {
        self.assistant_control.strip.presented = None;
    }
    pub(super) fn assistant_strip_invalidate(&mut self) {
        self.assistant_control.strip.invalidate();
    }

    pub(super) fn assistant_strip_contains(&self, point: [f32; 2]) -> bool {
        let height = self.assistant_strip_height();
        height > 0.0
            && contains(
                [
                    0.0,
                    self.size.height as f32 - height,
                    self.size.width as f32,
                    height,
                ],
                point,
            )
    }

    pub(super) fn assistant_strip_press(&mut self, point: [f32; 2], source: PointerSource) -> bool {
        self.assistant_control.strip.press(point, source)
    }
    pub(super) fn assistant_strip_release(
        &mut self,
        point: [f32; 2],
        source: PointerSource,
    ) -> Option<StripAction> {
        let (button, target) = self.assistant_control.strip.release(point, source)?;
        match button {
            Button::Open | Button::Review => Some(StripAction::Open),
            Button::Cancel => Some(StripAction::Cancel),
            Button::InsertDraft
                if self.chat_source().is_some_and(|current| {
                    self.assistant_control
                        .strip
                        .presented
                        .as_ref()
                        .is_some_and(|shown| {
                            shown.generation == self.assistant_control.generation
                                && shown.local_draft.as_deref() == Some(current)
                        })
                }) =>
            {
                Some(StripAction::InsertDraft)
            }
            Button::Execute
                if !self.is_focused
                    && self.runs_without_window_focus
                    && !self.native_candidates_busy()
                    && self.native.frame.as_ref().is_some_and(|frame| {
                        Some(Target::from(frame)) == target
                            && self.assistant_control.eligible(frame)
                    }) =>
            {
                Some(StripAction::Execute)
            }
            _ => None,
        }
    }

    pub(super) fn execute_assistant_proposal(&mut self) {
        let result = if self.native_candidates_busy()
            || self.is_focused
            || !self.runs_without_window_focus
        {
            Err(RETURN_TO_TARGET)
        } else if let Some(frame) = &self.native.frame {
            self.assistant_control.execute(frame)
        } else {
            Err(RETURN_TO_TARGET)
        };
        if let Err(code) = result {
            self.assistant_control.status = Some(code);
        }
        self.sync_native_candidate_busy();
        self.window.request_redraw();
    }
}

impl AssistantControl {
    fn strip_layout(
        &self,
        chrome: &PanelChromeState,
        [x, y, width, height]: [f32; 4],
        frame: Option<&NativeComposition>,
        runs_without_focus: bool,
    ) -> (Geometry, Vec<TextLayout>) {
        let native = cfg!(target_os = "linux") && runs_without_focus;
        let approval = frame
            .filter(|_| native)
            .ok_or(RETURN_TO_TARGET)
            .and_then(|f| self.check_target(f).map(|()| f));
        let mut geometry = Geometry {
            generation: self.generation,
            local_draft: None,
            target: approval.ok().map(Target::from),
            rectangles: Vec::with_capacity(2),
        };
        let ui = chrome.ui_language;
        let pad = (height * 0.1).min(5.0);
        let top = y + pad;
        let h = height - 2.0 * pad;
        let open = [x + pad, top, (width * 0.21).min(110.0), h];
        let start = open[0] + open[2] + pad;
        let end = x + width - pad;
        let mut labels = vec![strip_label(
            chrome,
            open,
            ui.tr("Assistant"),
            TextRole::ToolButton,
        )];
        geometry.rectangles.push((Button::Open, open));

        let (action, caption) = if self.pending() {
            (Some(Button::Cancel), "Cancel assistant action")
        } else if self.settings_task().is_some() {
            (Some(Button::Review), "Review in Assistant")
        } else if self.plan.is_none() {
            // Leave all remaining space for the latest result. The absence of
            // a proposal tells us nothing about whether a model is connected.
            let status = self.status.unwrap_or(if native {
                "Ready to prepare a local proposal"
            } else {
                "Native assistant unavailable on this platform"
            });
            labels.push(strip_label(
                chrome,
                [start, top, end - start, h],
                ui.tr(status),
                TextRole::ToolLabel,
            ));
            return (geometry, labels);
        } else if !native {
            (None, "Native assistant unavailable on this platform")
        } else if let Err(reason) = approval {
            (None, reason)
        } else {
            (Some(Button::Execute), "Authorize once")
        };
        let run_width = (width * 0.35).min(185.0);
        let run = [end - run_width, top, run_width, h];
        let middle = [start, top, (run[0] - start - pad).max(0.0), h];
        let key = self
            .plan_label()
            .or(self.status)
            .unwrap_or("Native operation pending");
        let summary = ui.tr(key);
        // Only an eligible public frame can supply a live highlight. Never
        // copy candidate contents or model arguments into the strip.
        let index = self.plan.as_ref().and_then(|plan| {
            if plan.needs_highlight() {
                approval.ok().map(|frame| frame.selected)
            } else {
                plan.candidate_index()
            }
        });
        let numbered = index.map(|i| format!("#{} {summary}", i + 1));
        let mut summary = strip_label(
            chrome,
            middle,
            numbered.as_deref().unwrap_or(summary),
            TextRole::ToolLabel,
        );
        if summary.truncated
            && matches!(key, "Adopt candidate" | "Adopt highlighted candidate")
            && let Some(i) = index
        {
            summary = strip_label(
                chrome,
                middle,
                &format!("#{} {}", i + 1, ui.tr("Adopt")),
                TextRole::ToolLabel,
            );
        }
        let role = if action.is_some() {
            TextRole::ToolButton
        } else {
            TextRole::ToolLabel
        };
        let mut label = strip_label(chrome, run, ui.tr(caption), role);
        if action == Some(Button::Cancel) && label.truncated {
            label = strip_label(chrome, run, ui.tr("Cancel"), role);
        }
        if let Some(button) = action {
            if label.truncated || (button == Button::Execute && summary.truncated) {
                // An abbreviated operation is not enough to grant an edit.
                label = strip_label(
                    chrome,
                    run,
                    ui.tr("Enlarge window scale"),
                    TextRole::ToolLabel,
                );
            } else {
                geometry.rectangles.push((button, run));
            }
        }
        labels.extend([summary, label]);
        (geometry, labels)
    }
}

fn strip_label(
    chrome: &PanelChromeState,
    rect: [f32; 4],
    text: &str,
    role: TextRole,
) -> TextLayout {
    let mut block = TextBlock {
        text: text.into(),
        origin: [0.0; 2],
        max_width: rect[2],
        pixel_size: chrome.text_scale.label_pixel_size(),
        letter_spacing: 0.0,
        line_gap: 0.0,
        max_lines: 2,
        color: chrome.theme_preset.tooltip_colors().1,
        align: TextAlign::Center,
        role,
    };
    let mut layout = block.layout_in_rect(rect, [3.0, 1.0]);
    if layout.truncated {
        // Fit two rows when necessary, keeping short single-line labels at
        // the user's preferred size. Use the live font metrics for both.
        block.pixel_size = block.pixel_size.min((rect[3] - 2.0) / 14.0);
        layout = block.layout_in_rect(rect, [3.0, 1.0]);
        if layout.truncated && block.pixel_size > 1.5 {
            block.pixel_size = 1.5;
            layout = block.layout_in_rect(rect, [3.0, 1.0]);
        }
    }
    layout
}

#[cfg(test)]
#[path = "assistant_test.rs"]
mod tests;
