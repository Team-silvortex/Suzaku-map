#![cfg(feature = "gpu")]

use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[path = "panel/app_state.rs"]
mod app_state;
#[path = "panel/assistant.rs"]
mod assistant;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/assistant_completion_native_test.rs"]
mod assistant_completion_native_test;
#[path = "panel/assistant_focus.rs"]
mod assistant_focus;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/assistant_native_test.rs"]
mod assistant_native_test;
#[path = "panel/assistant_plan.rs"]
mod assistant_plan;
#[path = "panel/assistant_settings.rs"]
mod assistant_settings;
#[path = "panel/assistant_view.rs"]
mod assistant_view;
#[path = "panel/assistant_window.rs"]
mod assistant_window;
#[path = "panel/bottom_layout.rs"]
mod bottom_layout;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/candidate_keyboard_native_test.rs"]
mod candidate_keyboard_native_test;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/candidates_native_test.rs"]
mod candidates_native_test;
#[path = "panel/composition.rs"]
mod composition;
#[path = "panel/controller.rs"]
mod controller;
#[path = "panel/controller_hints.rs"]
mod controller_hints;
#[path = "panel/font_atlas.rs"]
mod font_atlas;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/functional_network_audit_test.rs"]
mod functional_network_audit_test;
#[path = "panel/gpu_init.rs"]
mod gpu_init;
#[path = "panel/handwriting.rs"]
mod handwriting;
#[path = "panel/helpers.rs"]
mod helpers;
#[path = "panel/input.rs"]
mod input;
#[cfg(target_os = "linux")]
#[path = "panel/input_method.rs"]
mod input_method;
#[path = "panel/instance.rs"]
mod instance;
#[path = "panel/keyboard.rs"]
mod keyboard;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/keyboard_native_test.rs"]
mod keyboard_native_test;
#[path = "panel/native_position.rs"]
mod native_position;
#[path = "panel/native_presentation.rs"]
mod native_presentation;
#[path = "panel/native_sync.rs"]
mod native_sync;
#[path = "panel/prediction_feedback.rs"]
mod prediction_feedback;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/prediction_feedback_native_test.rs"]
mod prediction_feedback_native_test;
#[path = "panel/prediction_settings.rs"]
mod prediction_settings;
#[path = "panel/quick_start.rs"]
mod quick_start;
#[path = "panel/render.rs"]
mod render;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/report_native_test.rs"]
mod report_native_test;
#[path = "panel/report_view.rs"]
mod report_view;
#[path = "panel/report_window.rs"]
mod report_window;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/settings_chain_audit_test.rs"]
mod settings_chain_audit_test;
#[path = "panel/settings_keyboard.rs"]
mod settings_keyboard;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/settings_native_test.rs"]
mod settings_native_test;
#[path = "panel/settings_sync.rs"]
mod settings_sync;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/status_native_test.rs"]
mod status_native_test;
#[cfg(test)]
#[path = "panel/tests.rs"]
mod tests;
#[path = "panel/translation.rs"]
mod translation;
#[path = "panel/tray.rs"]
mod tray;
#[cfg(target_os = "linux")]
#[path = "panel/tray_data.rs"]
mod tray_data;
#[path = "panel/voice.rs"]
mod voice;
#[path = "panel/windowing.rs"]
mod windowing;
#[cfg(all(test, target_os = "linux"))]
#[path = "panel/windowing_native_test.rs"]
mod windowing_native_test;

use crate::app_state::{
    FIRST_LAUNCH_WINDOW_SCALE, VoiceInputController, apply_display_settings, load_display_settings,
    normalize_pointer_stability_settings,
};
use crate::input::handle_panel_window_event;
use crate::instance::{InstanceLaunch, SingleInstanceGuard, claim_single_instance};
use crate::render::{FontAtlas, PanelVertex, TextVertex, create_font_atlas};
use crate::tray::{SystemTray, start_system_tray};
use suzaku_map::ime::gpu::{
    CandidateDensity, DisplayTextScale, FontFaceChoice, InputMode, InteractionKind, LlmModelPreset,
    LlmTemperaturePreset, PANEL_SCALE_MAX, PANEL_SCALE_MIN, PANEL_SCALE_STEP, PanelChromeState,
    PreviewStyle, TextSmoothing, TextSpacing, VoiceCaptureState, VoicePermissionState,
    WgpuCandidateRenderer,
};
use suzaku_map::ime::{EngineConfig, InputSource, SignalState, XRTabletImeEngine};
use suzaku_map::languages::BuiltinLanguage;
use suzaku_map::platform::gpu_host::{
    configure_event_loop_builder, decorate_main_window_attributes,
    decorate_settings_window_attributes, finish_main_window_creation,
    finish_settings_window_creation, main_window_runs_without_focus,
};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::dpi::PhysicalPosition;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::ModifiersState;
use winit::window::{Window, WindowAttributes, WindowId};

const DEFAULT_PANEL_INNER_WIDTH: f64 = 900.0;
const DEFAULT_PANEL_INNER_HEIGHT: f64 = 480.0;
const MIN_PANEL_INNER_WIDTH: f64 = 420.0;
const MIN_PANEL_INNER_HEIGHT: f64 = 72.0;
const MAX_PANEL_INNER_WIDTH: f64 = 1395.0;
const MAX_PANEL_INNER_HEIGHT: f64 = 806.0;
const COMPACT_PANEL_INNER_WIDTH: f64 = 92.0;
const COMPACT_PANEL_INNER_HEIGHT: f64 = 92.0;
const UI_FRAME_INTERVAL: Duration = Duration::from_millis(16);
const MIN_STREAMING_VERTEX_BUFFER_CAPACITY: usize = 256;

fn periodic_frame_schedule(now: Instant, scheduled: Option<Instant>) -> (bool, Instant) {
    let deadline = scheduled.unwrap_or(now);
    if now >= deadline {
        (true, now + UI_FRAME_INTERVAL)
    } else {
        (false, deadline)
    }
}

#[derive(Clone, Copy, Default)]
struct PanelPollState {
    translation_pending: bool,
    prediction_pending: bool,
    tooltip_deadline: Option<Instant>,
}

fn panel_wake_deadline(
    now: Instant,
    assistant_pending: bool,
    presentation_active: bool,
    states: &[PanelPollState],
) -> Option<Instant> {
    // Every active owner keeps its own cadence. A later window or lease must
    // not postpone an earlier receipt poll or tooltip transition.
    [
        assistant_pending.then_some(now + Duration::from_millis(20)),
        presentation_active.then_some(now + Duration::from_millis(200)),
    ]
    .into_iter()
    .chain(states.iter().flat_map(|state| {
        [
            state
                .translation_pending
                .then_some(now + Duration::from_millis(40)),
            state
                .prediction_pending
                .then_some(now + Duration::from_millis(30)),
            state.tooltip_deadline,
        ]
    }))
    .flatten()
    .min()
}

fn next_vertex_buffer_capacity(current: usize, required: usize) -> usize {
    if required <= current {
        current
    } else {
        required
            .max(MIN_STREAMING_VERTEX_BUFFER_CAPACITY)
            .next_power_of_two()
    }
}

fn advance_commit_feedback_state(ticks: u8) -> (u8, bool) {
    if ticks == 0 {
        return (0, false);
    }
    let next = ticks - 1;
    (next, next == 0)
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PanelUserEvent {
    ShowPanel,
    HidePanel,
    PrepareInputMethodActivation,
    OpenSettings,
    OpenAssistant,
    ResetPanelPosition,
    InputMethodSettingsChanged(suzaku_map::ime::settings::ImeSettings),
    #[cfg(target_os = "linux")]
    RegistrationNeeded,
    InputMethodError(String),
    ShowReportDetails(report_view::ReportSnapshot),
    PanelImeSettingsFinished {
        settings: Option<suzaku_map::ime::settings::ImeSettings>,
        acknowledged: bool,
    },
    #[cfg(target_os = "linux")]
    AssistantLanguageApplied {
        sequence: u64,
        language: BuiltinLanguage,
        settings: Option<suzaku_map::ime::settings::ImeSettings>,
        acknowledged: bool,
    },
    NativeCompositionReady,
    NativeActionFinished {
        host: String,
        revision: u64,
        result: Result<bool, String>,
    },
    NativeKeyboardFinished {
        host: String,
        revision: u64,
        result: Result<suzaku_map::ime::companion::NativeComposition, String>,
    },
    Quit,
}

const SHADER: &str = include_str!("panel/shapes.wgsl");

const TEXT_SHADER: &str = r#"
struct VsIn {
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
};

struct VsOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@group(0) @binding(0) var atlas_texture: texture_2d<f32>;
@group(0) @binding(1) var atlas_sampler: sampler;

@vertex
fn vs_main(input: VsIn) -> VsOut {
    var out: VsOut;
    out.position = vec4<f32>(input.position, 0.0, 1.0);
    out.uv = input.uv;
    out.color = input.color;
    return out;
}

@fragment
fn fs_main(input: VsOut) -> @location(0) vec4<f32> {
    let alpha = textureSample(atlas_texture, atlas_sampler, input.uv).r;
    return vec4<f32>(input.color.rgb, input.color.a * alpha);
}
"#;

fn main() -> Result<(), Box<dyn Error>> {
    #[cfg(target_os = "linux")]
    let _data_lease =
        suzaku_map::data::files::DataLease::current_shared().map_err(std::io::Error::other)?;
    let event_loop = build_event_loop()?;
    let event_proxy = event_loop.create_proxy();
    let instance = match claim_single_instance(event_proxy.clone()).map_err(|error| {
        std::io::Error::new(
            error.kind(),
            format!(
                "Suzaku single-instance control unavailable; refusing an unguarded panel: {error}"
            ),
        )
    })? {
        InstanceLaunch::Primary(instance) => Some(instance),
        InstanceLaunch::ExistingSignaled => return Ok(()),
    };
    suzaku_map::lexicon::packs::initialize_current();
    let mut app = PanelApp::new(event_proxy, instance);
    event_loop.run_app(&mut app)?;
    Ok(())
}

fn build_event_loop() -> Result<EventLoop<PanelUserEvent>, winit::error::EventLoopError> {
    let mut builder = EventLoop::<PanelUserEvent>::with_user_event();
    configure_event_loop_builder(&mut builder);
    builder.build()
}

fn panel_window_icon() -> Option<winit::window::Icon> {
    let mut rgba = suzaku_map::ime::gpu::suzaku_icon_argb(64);
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.rotate_left(1);
    }
    winit::window::Icon::from_rgba(rgba, 64, 64).ok()
}

fn panel_window_attributes() -> WindowAttributes {
    let settings = load_display_settings();
    let scale = settings
        .as_ref()
        .map(|settings| settings.window_scale)
        .unwrap_or(FIRST_LAUNCH_WINDOW_SCALE)
        .clamp(PANEL_SCALE_MIN, PANEL_SCALE_MAX);
    let mut chrome = PanelChromeState {
        input_modes_expanded: true,
        ..Default::default()
    };
    if let Some(settings) = settings.as_ref() {
        apply_display_settings(&mut chrome, settings);
    }
    let width = DEFAULT_PANEL_INNER_WIDTH * scale as f64;
    let height =
        WgpuCandidateRenderer::new(width as f32, 1.0).preferred_input_panel_height(&chrome) as f64;
    let attrs = WindowAttributes::default()
        .with_title(helpers::window_title(chrome.ui_language, false))
        .with_window_icon(panel_window_icon())
        .with_transparent(true)
        .with_decorations(!chrome.hide_system_titlebar)
        .with_inner_size(LogicalSize::new(
            width,
            height.clamp(MIN_PANEL_INNER_HEIGHT, MAX_PANEL_INNER_HEIGHT),
        ))
        .with_max_inner_size(LogicalSize::new(
            MAX_PANEL_INNER_WIDTH,
            MAX_PANEL_INNER_HEIGHT,
        ))
        .with_min_inner_size(LogicalSize::new(
            MIN_PANEL_INNER_WIDTH,
            MIN_PANEL_INNER_HEIGHT,
        ))
        .with_resizable(true);
    decorate_main_window_attributes(attrs)
}

fn settings_window_attributes(chrome: &PanelChromeState) -> WindowAttributes {
    let attrs = WindowAttributes::default()
        .with_title(format!(
            "Suzaku · {}",
            chrome.ui_language.tr("Panel Settings")
        ))
        .with_window_icon(panel_window_icon())
        .with_transparent(true)
        .with_decorations(!chrome.hide_system_titlebar)
        .with_inner_size(LogicalSize::new(620.0, 460.0))
        .with_min_inner_size(LogicalSize::new(400.0, 220.0))
        .with_max_inner_size(LogicalSize::new(960.0, 800.0))
        .with_visible(false)
        .with_resizable(true);
    decorate_settings_window_attributes(attrs)
}

fn create_auxiliary_window(
    event_loop: &ActiveEventLoop,
    chrome: PanelChromeState,
) -> Result<PanelState, String> {
    let window = Arc::new(
        event_loop
            .create_window(settings_window_attributes(&chrome))
            .map_err(|error| format!("create auxiliary window: {error}"))?,
    );
    pollster::block_on(PanelState::new_settings(window, chrome))
        .map_err(|error| format!("initialize auxiliary window: {error}"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PanelWindowKind {
    Main,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DockEdge {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Debug)]
struct CommitAttempt {
    selected_index: usize,
    text: String,
    timestamp: Instant,
}

struct PanelApp {
    panel: Option<PanelState>,
    settings: Option<PanelState>,
    assistant: Option<PanelState>,
    assistant_switch: Option<assistant_focus::Switch>,
    assistant_model: Option<suzaku_map::assistant::AssistantRuntime>,
    assistant_model_config: suzaku_map::assistant::AssistantConfig,
    assistant_settings: Option<assistant_settings::AssistantSettings>,
    next_frame_at: Option<Instant>,
    event_proxy: EventLoopProxy<PanelUserEvent>,
    instance: Option<SingleInstanceGuard>,
    tray: Option<SystemTray>,
    panel_visible: bool,
    ime_settings_sync: prediction_settings::PanelImeSettingsSync,
    assistant_language_sequence: u64,
    pending_assistant_language: Option<BuiltinLanguage>,
    last_native_ime_settings: Option<suzaku_map::ime::settings::ImeSettings>,
    native_sync: Option<native_sync::NativeSync>,
    native_presentation: Option<native_presentation::NativePresentation>,
    native_auto_shown: bool,
    native_hidden_context: Option<(String, u64)>,
}

impl PanelApp {
    fn request_quit(&self, event_loop: &ActiveEventLoop) {
        if !self.tray.as_ref().is_some_and(SystemTray::request_quit) {
            event_loop.exit();
        }
    }

    fn new(
        event_proxy: EventLoopProxy<PanelUserEvent>,
        instance: Option<SingleInstanceGuard>,
    ) -> Self {
        Self {
            panel: None,
            settings: None,
            assistant: None,
            assistant_switch: None,
            assistant_model: None,
            assistant_model_config: Default::default(),
            assistant_settings: None,
            next_frame_at: None,
            event_proxy,
            instance,
            tray: None,
            panel_visible: false,
            ime_settings_sync: Default::default(),
            assistant_language_sequence: 0,
            pending_assistant_language: None,
            last_native_ime_settings: None,
            native_sync: None,
            native_presentation: None,
            native_auto_shown: false,
            native_hidden_context: None,
        }
    }

    fn set_panel_visible(&mut self, visible: bool) {
        if !visible {
            // Explicit Hide closes auxiliary windows; native auto-hide below
            // may hide candidates without interrupting a read-only report.
            self.settings = None;
            self.close_assistant();
        }
        // Only an explicit user hide suppresses future updates from this field.
        if !visible
            && let Some(panel) = self.panel.as_ref()
            && let Some(frame) = panel
                .native
                .frame
                .as_ref()
                .filter(|f| f.visible() || panel.native_composition_visible())
        {
            self.native_hidden_context = Some((frame.host.clone(), frame.context));
        }
        self.apply_panel_visibility(visible);
    }

    fn apply_panel_visibility(&mut self, visible: bool) {
        self.native_auto_shown = false;
        let Some(panel) = self.panel.as_mut() else {
            return;
        };

        panel.close_requested = false;
        panel.native.presented = None;
        if visible {
            self.native_hidden_context = None;
        }
        if !visible {
            panel.cancel_translation();
            panel.finish_text_editing();
            panel.cancel_primary_interaction();
        }
        panel.window.set_visible(visible);
        self.panel_visible = visible;
        if visible {
            panel.constrain_expanded_window_position();
            panel.window.request_redraw();
        } else {
            panel.clear_pointer_hover();
            panel.chrome.settings_open = false;
            if self
                .settings
                .as_ref()
                .is_none_or(|state| state.report_view.is_none())
            {
                self.settings = None;
            }
            self.next_frame_at = None;
        }
        if let Some(tray) = self.tray.as_ref() {
            tray.set_panel_visible(visible);
        }
    }

    fn native_presentation_target(&self) -> Option<native_presentation::PresentationTarget> {
        self.panel
            .as_ref()
            .filter(|_| self.panel_visible)
            .and_then(PanelState::presented_native_target)
    }

    fn prepare_input_method_activation(&mut self) {
        let Some(panel) = self.panel.as_ref() else {
            return;
        };
        // Queued tray work must not interrupt a newer panel/settings edit.
        if panel.has_local_panel_interaction() {
            self.native_auto_shown = false;
            return;
        }
        let manually_hidden = panel.native.frame.as_ref().is_some_and(|frame| {
            self.native_hidden_context.as_ref() == Some(&(frame.host.clone(), frame.context))
        });
        let visible = panel.runs_without_window_focus
            && panel.native_composition_visible()
            && !manually_hidden;
        // Native updates and tray events have independent producers. If a first
        // draft has already arrived, keep it visible now rather than waiting for
        // another key; otherwise wait for input without suppressing its context.
        self.apply_panel_visibility(visible);
        self.native_auto_shown = visible;
    }

    fn apply_native_settings(
        &mut self,
        ime_settings: suzaku_map::ime::settings::ImeSettings,
        write_finished: bool,
    ) {
        let language = ime_settings.language;
        let previous_settings = self.last_native_ime_settings.replace(ime_settings.clone());
        let context_changed = previous_settings.as_ref().is_none_or(|previous| {
            previous.language != language
                || !previous.provider.same_identity(&ime_settings.provider)
        });
        if let Some(panel) = self.panel.as_mut() {
            let active_language = panel.engine.snapshot().active_language;
            let configuration_changed = prediction_settings::configuration_changed(
                previous_settings.as_ref(),
                &ime_settings,
                &active_language,
                panel.chrome.llm_enabled,
                panel.confirmed_model_config.as_ref(),
            );
            if std::mem::take(&mut panel.intro.registration_needed) {
                panel.last_scene = None;
                panel.window.request_redraw();
            }
            // Use this acknowledged snapshot, never a separately reread disk configuration.
            let mode_changed = (write_finished
                || !self.ime_settings_sync.awaiting_completion_ack())
                && panel.confirmed_completion_mode != ime_settings.completion_mode;
            if mode_changed {
                panel.confirmed_completion_mode = ime_settings.completion_mode;
            }
            panel.confirmed_model_config = Some(ime_settings.provider.clone());
            let previous = (panel.chrome.llm_enabled, panel.chrome.llm_temperature);
            let previous_shortcuts = (
                panel.chrome.shortcut_profile,
                panel.chrome.shortcut_bindings,
                panel.chrome.native_shortcuts,
            );
            if configuration_changed {
                panel.cancel_translation();
            }
            panel.chrome.translation.cloud =
                ime_settings.provider.scope == suzaku_map::model::ModelScope::Cloud;
            if write_finished {
                self.ime_settings_sync
                    .finish(Some(&ime_settings), &mut panel.chrome);
            } else {
                self.ime_settings_sync
                    .observe(&ime_settings, &mut panel.chrome);
            }
            if configuration_changed
                || previous != (panel.chrome.llm_enabled, panel.chrome.llm_temperature)
            {
                if context_changed {
                    // The standalone engine owns its own commit history; the
                    // host clearing its context does not clear this instance.
                    panel.engine.clear_prediction_context();
                }
                // Configuration changes also invalidate a suspended standalone
                // draft's adoption history. The manual-edit helper deliberately
                // skips native views so ordinary host typing cannot erase it.
                panel.completion_history.clear();
                panel.engine.set_language(language.id());
                panel.reconfigure_model_provider();
                panel.persist_display_settings();
                if self.panel_visible {
                    panel.window.request_redraw();
                }
            } else if mode_changed && panel.chrome.llm_enabled && !panel.native.showing {
                // Only the task changed. Keep a highlighted choice available to
                // Space and Enter without replaying an edit or losing adoption undo.
                panel
                    .engine
                    .set_prediction_output(panel.confirmed_completion_mode);
                panel.refresh_composition_candidates();
                if self.panel_visible {
                    panel.window.request_redraw();
                }
            }
            if previous_shortcuts
                != (
                    panel.chrome.shortcut_profile,
                    panel.chrome.shortcut_bindings,
                    panel.chrome.native_shortcuts,
                )
            {
                panel.last_scene = None;
                panel.window.request_redraw();
            }
            if let Some(settings) = self.settings.as_mut() {
                settings.chrome.llm_enabled = panel.chrome.llm_enabled;
                settings.chrome.llm_temperature = panel.chrome.llm_temperature;
                settings.chrome.prediction_edit_generation =
                    panel.chrome.prediction_edit_generation;
                settings.chrome.completion_mode = panel.chrome.completion_mode;
                settings.chrome.completion_edit_generation =
                    panel.chrome.completion_edit_generation;
                settings.chrome.completion_pending = panel.chrome.completion_pending;
                settings.chrome.shortcut_profile = panel.chrome.shortcut_profile;
                settings.chrome.shortcut_bindings = panel.chrome.shortcut_bindings;
                settings.chrome.shortcut_edit_generation = panel.chrome.shortcut_edit_generation;
                settings.chrome.settings_save_failed = panel.chrome.settings_save_failed;
                settings.last_scene = None;
                settings.window.request_redraw();
            }
        }
        self.observe_assistant_input_settings(write_finished);
    }

    fn finish_panel_ime_settings(
        &mut self,
        settings: Option<suzaku_map::ime::settings::ImeSettings>,
        acknowledged: bool,
    ) {
        if !acknowledged || settings.is_none() {
            // A read after a lost reply can reconcile the controls but cannot
            // prove who saved them, even when it matches the requested mode.
            self.assistant_completion_unconfirmed();
        }
        if let Some(settings) = settings.or_else(|| self.last_native_ime_settings.clone()) {
            self.apply_native_settings(settings, true);
        }
    }

    fn assistant_language_pending(&self) -> bool {
        self.pending_assistant_language.is_some()
    }

    fn request_assistant_language(&mut self, language: BuiltinLanguage) {
        if self.assistant_language_pending() {
            return;
        }
        self.assistant_language_sequence = self.assistant_language_sequence.wrapping_add(1);
        self.pending_assistant_language = Some(language);
        if !self.tray.as_ref().is_some_and(|tray| {
            tray.set_assistant_language(self.assistant_language_sequence, language)
        }) {
            self.finish_assistant_language(language, None, false);
        }
    }

    // A notification from another settings writer cannot complete a language request.
    // A status refresh after an uncertain write reconciles the UI but proves no success.
    fn finish_assistant_language(
        &mut self,
        language: BuiltinLanguage,
        settings: Option<suzaku_map::ime::settings::ImeSettings>,
        acknowledged: bool,
    ) {
        if self.pending_assistant_language != Some(language) {
            return;
        }
        self.pending_assistant_language = None;
        let success = acknowledged && settings.as_ref().is_some_and(|s| s.language == language);
        if let Some(settings) = settings {
            self.apply_native_settings(settings, false);
        }
        self.assistant_language_finished(language, success);
    }

    fn push_panel_ime_settings(&mut self) {
        if self.assistant_language_pending() {
            return;
        }
        if let (Some(panel), Some(tray)) = (&self.panel, &self.tray)
            && let Some(patch) = self.ime_settings_sync.next_patch(&panel.chrome)
            && !tray.set_panel_ime_settings(patch)
        {
            self.finish_panel_ime_settings(None, false);
        }
    }

    fn reset_panel_position(&mut self, event_loop: &ActiveEventLoop) {
        let Some(panel) = self.panel.as_mut() else {
            return;
        };

        panel.close_requested = false;
        panel.chrome.settings_open = false;
        self.settings = None;
        finish_main_window_creation(&panel.window, event_loop);
        panel.note_expanded_window_position();
        panel.window.set_visible(true);
        panel.window.request_redraw();
        self.panel_visible = true;
        if let Some(tray) = self.tray.as_ref() {
            tray.set_panel_visible(true);
        }
    }

    fn open_settings(&mut self, event_loop: &ActiveEventLoop) {
        self.set_panel_visible(true);
        let Some(panel) = self.panel.as_mut() else {
            return;
        };

        if panel.chrome.compact_mode {
            panel.last_compact_toggle = None;
            panel.apply_compact_mode(false);
        }
        panel.chrome.settings_open = true;
        panel.window.request_redraw();
        let chrome = panel.chrome.clone();
        if let Some(settings) = self.settings.as_mut() {
            settings.end_report_details();
            settings.text_input.inherit_owned_holds(&panel.text_input);
            panel.suspend_native_keyboard();
            panel.sync_text_input_permission();
            if mirror_settings_chrome(&mut settings.chrome, &chrome) {
                settings.apply_window_decorations();
                settings.window.request_redraw();
            }
            settings.window.set_visible(true);
            settings.window.focus_window();
            return;
        }

        self.sync_settings_window(event_loop);
    }

    fn sync_settings_window(&mut self, event_loop: &ActiveEventLoop) {
        let Some(panel) = self.panel.as_mut() else {
            return;
        };
        if self
            .settings
            .as_ref()
            .is_some_and(|state| state.report_view.is_some())
        {
            // Reports remain independent of main-window visibility and layout.
            return;
        }
        if panel.chrome.compact_mode {
            panel.chrome.settings_open = false;
            self.settings = None;
            panel.sync_text_input_permission();
            return;
        }
        if !panel.chrome.settings_open {
            self.settings = None;
            panel.sync_text_input_permission();
            return;
        }
        if self.settings.is_none() {
            match create_auxiliary_window(event_loop, panel.chrome.clone()) {
                Ok(mut settings) => {
                    // A failed auxiliary window must not block retained host edits.
                    settings.text_input.inherit_owned_holds(&panel.text_input);
                    panel.suspend_native_keyboard();
                    panel.sync_text_input_permission();
                    finish_settings_window_creation(&settings.window, &panel.window, event_loop);
                    settings.window.request_redraw();
                    self.settings = Some(settings);
                }
                Err(error) => {
                    // Clear the request so ordinary redraws cannot retry forever.
                    panel.chrome.settings_open = false;
                    panel.sync_text_input_permission();
                    self.show_auxiliary_window_error("settings", error);
                    return;
                }
            }
        }
        if let Some(settings) = self.settings.as_mut()
            && mirror_settings_chrome(&mut settings.chrome, &panel.chrome)
        {
            settings.apply_window_decorations();
            settings.window.request_redraw();
        }
    }

    fn show_auxiliary_window_error(&mut self, context: &str, error: String) {
        let feedback = format!("Input method error: Could not open {context}: {error}");
        eprintln!("{feedback}");
        if let Some(panel) = self.panel.as_mut() {
            panel.last_commit_feedback = Some(feedback);
            panel.commit_feedback_ticks = 180;
            panel.window.request_redraw();
        }
    }

    fn show_report_details(
        &mut self,
        event_loop: &ActiveEventLoop,
        snapshot: report_view::ReportSnapshot,
    ) {
        let Some(panel) = self.panel.as_ref() else {
            return;
        };
        if let Some(settings) = self.settings.as_mut() {
            let return_to_settings =
                settings.report_view.is_none() || settings.report_return_to_settings;
            settings.begin_report_details(snapshot, return_to_settings);
            settings.window.set_visible(true);
            return;
        }
        // A report is independent of input ownership: never unfold, show, focus,
        // or suspend the main panel merely to read an operation's result.
        let mut settings = match create_auxiliary_window(event_loop, panel.chrome.clone()) {
            Ok(settings) => settings,
            Err(error) => {
                self.show_auxiliary_window_error("report", error);
                return;
            }
        };
        settings.begin_report_details(snapshot, false);
        finish_settings_window_creation(&settings.window, &panel.window, event_loop);
        self.settings = Some(settings);
    }

    fn close_report_details(&mut self) {
        let Some(settings) = self.settings.as_mut() else {
            return;
        };
        if settings.report_return_to_settings {
            if let Some(panel) = self.panel.as_ref() {
                settings.refresh_settings_after_report(&panel.chrome);
            }
            settings.end_report_details();
        } else {
            self.settings = None;
        }
    }

    fn show_input_method_error(&mut self, error: String) {
        // Keep failures beside the controls the user is working with. Showing
        // an unrelated main window can obscure the focused settings window.
        if let Some(settings) = self.settings.as_mut().filter(|state| state.is_focused) {
            if let Some(report) = settings.report_view.as_mut() {
                // A report owns only newly delivered errors, never feedback
                // retained from settings or a previous input delivery.
                report.show_input_method_error(&error);
            } else {
                settings.last_commit_feedback = Some(format!("Input method error: {error}"));
                settings.commit_feedback_ticks = 180;
            }
            settings.window.request_redraw();
            return;
        }
        let feedback = format!("Input method error: {error}");
        if let Some(panel) = self.panel.as_mut() {
            panel.last_commit_feedback = Some(feedback);
            panel.commit_feedback_ticks = 180;
            // A compact bubble has no room for error text. This is an explicit
            // error reveal, not a second tap; do not let the toggle debounce
            // swallow an error immediately after the user folds the panel.
            if panel.chrome.compact_mode {
                panel.last_compact_toggle = None;
                panel.apply_compact_mode(false);
            }
        }
        self.set_panel_visible(true);
    }
}

#[derive(Default)]
struct PanelInteractionState {
    hovered_interaction: Option<suzaku_map::ime::gpu::InteractionKind>,
    pointer_cursor: winit::window::CursorIcon,
    tooltip: controller_hints::HoverTooltipState,
    pressed_interaction: Option<suzaku_map::ime::gpu::InteractionKind>,
    held_completion: Option<controller::HeldCompletion>,
    held_rewind: Option<controller::HeldRewind>,
    press_target_rect: Option<[f32; 4]>,
    press_start_cursor: Option<(f32, f32)>,
    press_start_instant: Option<Instant>,
    touch_tap_pending: bool,
    touch_start_position: Option<(f32, f32)>,
    // A second contact must never move or finish the first contact's gesture.
    touch_owner: Option<(winit::event::DeviceId, u64)>,
    handwriting_dragging: bool,
    compact_hovered: bool,
    panel_dragging: bool,
    panel_drag_moved: bool,
    panel_drag_start_cursor: Option<(f32, f32)>,
    panel_drag_start_instant: Option<Instant>,
    panel_drag_start_window_pos: Option<PhysicalPosition<i32>>,
    scale_dragging: bool,
    scale_drag_start_cursor_x: Option<f32>,
    scale_drag_start_scale: f32,
    last_input_was_touch: bool,
    sentence_candidate_scroll_index: Option<usize>,
    sentence_candidate_scroll_started_at: Option<Instant>,
    next_token_candidate_scroll_index: Option<usize>,
    next_token_candidate_scroll_started_at: Option<Instant>,
    handwriting_candidate_scroll_index: Option<usize>,
    handwriting_candidate_scroll_started_at: Option<Instant>,
    handwriting_last_sample: Option<Instant>,
    handwriting_last_sample_position: Option<[f32; 2]>,
    settings_option_text_scroll_target: Option<InteractionKind>,
    settings_option_text_scroll_started_at: Option<Instant>,
    settings_scroll_dragging: bool,
    settings_scroll_drag_start_y: Option<f32>,
    settings_scroll_drag_start_offset: f32,
    settings_scroll_drag_range: f32,
    settings_scroll_track_rect: Option<[f32; 4]>,
    settings_scroll_handle_rect: Option<[f32; 4]>,
    settings_scroll_max_offset: f32,
    settings_scroll_visible_height: f32,
    settings_scroll_content_height: f32,
}

impl ApplicationHandler<PanelUserEvent> for PanelApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.panel.is_some() {
            return;
        }

        let window = Arc::new(
            event_loop
                .create_window(panel_window_attributes())
                .expect("create panel window"),
        );
        let mut state =
            pollster::block_on(PanelState::new(window)).expect("initialize panel state");
        state.intro = quick_start::Intro::at_launch();
        finish_main_window_creation(&state.window, event_loop);
        self.native_sync = native_sync::start(self.event_proxy.clone());
        if self.native_sync.is_some() {
            self.native_presentation = native_presentation::start();
        }
        state.native.sender = self.native_sync.as_ref().map(|sync| sync.sender.clone());
        state.note_expanded_window_position();
        state.window.request_redraw();
        self.panel = Some(state);
        self.panel_visible = true;
        if self.tray.is_none() {
            let theme = self
                .panel
                .as_ref()
                .expect("initialized panel")
                .chrome
                .theme_preset;
            self.tray = start_system_tray(
                self.event_proxy.clone(),
                true,
                theme,
                self.panel.as_ref().unwrap().chrome.ui_language,
            );
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        (|| {
            let known = self
                .panel
                .as_ref()
                .is_some_and(|state| state.window.id() == window_id)
                || self
                    .settings
                    .as_ref()
                    .is_some_and(|state| state.window.id() == window_id)
                || self
                    .assistant
                    .as_ref()
                    .is_some_and(|state| state.window.id() == window_id);
            if !known {
                return;
            }
            if self.route_assistant_focus(event_loop, window_id, &event) {
                return;
            }
            if matches!(event, WindowEvent::Focused(true))
                && let Some(panel) = self.panel.as_mut()
            {
                // Revoke on the window event, before a possibly coalesced IBus frame.
                panel
                    .assistant_control
                    .own_input(true, panel.native.frame.as_ref());
            }
            if let Some(state) = self.assistant.as_mut()
                && state.window.id() == window_id
            {
                state.handle_assistant_window_event(event_loop, event);
                self.refresh_assistant_input_owner();
                self.handle_assistant_request();
                return;
            }
            if self
                .panel
                .as_ref()
                .is_some_and(|state| state.window.id() == window_id)
            {
                let panel = self.panel.as_mut().unwrap();
                let (consumed, action) = panel.handle_assistant_strip_event(&event);
                if consumed {
                    match action {
                        Some(assistant::StripAction::Open) => self.open_assistant(event_loop),
                        Some(assistant::StripAction::Execute) => {
                            self.panel.as_mut().unwrap().execute_assistant_proposal()
                        }
                        Some(assistant::StripAction::Cancel) => self
                            .panel
                            .as_mut()
                            .unwrap()
                            .assistant_control
                            .cancel_proposal(),
                        None => {}
                    }
                    self.sync_assistant_view();
                    if let Some(state) = &self.assistant {
                        state.window.request_redraw();
                    }
                    return;
                }
            }
            let Some(panel) = self.panel.as_mut() else {
                return;
            };

            // A release queued before the focus handoff can still reach the source
            // window. Retire its inherited hold too, but never treat backend focus
            // synthesis, stale window ids or rejected reentrant input as a release.
            if let WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } = &event
                && event.state == winit::event::ElementState::Released
            {
                if panel.window.id() == window_id && !panel.input_dispatch_guard {
                    if let Some(settings) = self.settings.as_mut() {
                        settings
                            .text_input
                            .consume_recorded_hold(event.physical_key, false);
                    }
                } else if self.settings.as_ref().is_some_and(|settings| {
                    settings.window.id() == window_id && !settings.input_dispatch_guard
                }) {
                    panel
                        .text_input
                        .consume_recorded_hold(event.physical_key, false);
                }
            }

            if let Some(settings) = self.settings.as_mut()
                && settings.window.id() == window_id
            {
                if settings.report_view.is_some() {
                    if matches!(event, WindowEvent::CloseRequested) {
                        panel.chrome.settings_open = false;
                        self.settings = None;
                        panel.sync_text_input_permission();
                        panel.window.request_redraw();
                    } else if settings.handle_report_window_event(event_loop, event) {
                        self.close_report_details();
                    }
                    return;
                }
                self.native_auto_shown = false;
                match event {
                    WindowEvent::CloseRequested => {
                        panel.chrome.settings_open = false;
                        self.settings = None;
                        panel.sync_text_input_permission();
                        panel.window.request_redraw();
                    }
                    _ => {
                        handle_panel_window_event(settings, event_loop, event, false);
                        panel.chrome.settings_open = settings.chrome.settings_open;
                        if panel.adopt_settings_from(&settings.chrome) {
                            panel.window.request_redraw();
                        }
                        self.ime_settings_sync
                            .update_completion_pending(&mut panel.chrome);
                        if std::mem::take(&mut settings.settings_save_requested) {
                            panel.persist_display_settings();
                            panel.window.request_redraw();
                        }
                        if panel.chrome.settings_open {
                            if mirror_settings_chrome(&mut settings.chrome, &panel.chrome) {
                                settings.apply_window_decorations();
                                settings.window.request_redraw();
                            }
                        } else {
                            self.settings = None;
                            panel.sync_text_input_permission();
                            panel.window.request_redraw();
                        }
                    }
                }
                return;
            }

            if panel.window.id() != window_id {
                return;
            }

            if !handle_panel_window_event(panel, event_loop, event, true) {
                return;
            }
            let settings_window_request = panel.settings_window_request.take();
            let open_guide = std::mem::take(&mut panel.intro.requested);
            // Opening settings or taking over the seed is an explicit interaction,
            // not a transient candidate popup. Retain that ownership after editing
            // ends as well, until the user explicitly hides the panel again.
            if panel.has_local_panel_interaction() {
                self.native_auto_shown = false;
            }
            if panel.quit_requested {
                panel.quit_requested = false;
                self.request_quit(event_loop);
                return;
            }
            if panel.close_requested {
                panel.close_requested = false;
                if self.tray.as_ref().is_some_and(SystemTray::has_icon) {
                    self.native_auto_shown = false;
                    if let Some(frame) = panel
                        .native
                        .frame
                        .as_ref()
                        .filter(|f| f.visible() || panel.native_composition_visible())
                    {
                        self.native_hidden_context = Some((frame.host.clone(), frame.context));
                    }
                    panel.cancel_translation();
                    panel.finish_text_editing();
                    panel.clear_pointer_hover();
                    panel.chrome.settings_open = false;
                    panel.window.set_visible(false);
                    self.settings = None;
                    self.next_frame_at = None;
                    self.panel_visible = false;
                    if let Some(tray) = self.tray.as_ref() {
                        tray.set_panel_visible(false);
                    }
                } else {
                    self.request_quit(event_loop);
                }
                self.close_assistant();
                return;
            }

            if open_guide {
                self.show_report_details(event_loop, report_view::ReportSnapshot::QuickStart);
                return;
            }
            match settings_window_request {
                Some(true) => self.open_settings(event_loop),
                Some(false) => {
                    self.settings = None;
                    if let Some(panel) = self.panel.as_mut() {
                        panel.sync_text_input_permission();
                        panel.window.request_redraw();
                    }
                }
                None => self.sync_settings_window(event_loop),
            }
        })();
        self.refresh_assistant_input_owner();
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: PanelUserEvent) {
        match event {
            PanelUserEvent::ShowPanel => self.set_panel_visible(true),
            PanelUserEvent::HidePanel => self.set_panel_visible(false),
            PanelUserEvent::PrepareInputMethodActivation => self.prepare_input_method_activation(),
            PanelUserEvent::OpenSettings => self.open_settings(event_loop),
            PanelUserEvent::OpenAssistant => self.open_assistant(event_loop),
            PanelUserEvent::ResetPanelPosition => self.reset_panel_position(event_loop),
            PanelUserEvent::InputMethodSettingsChanged(ime_settings) => {
                self.apply_native_settings(ime_settings, false);
            }
            #[cfg(target_os = "linux")]
            PanelUserEvent::RegistrationNeeded => {
                if let Some(panel) = self.panel.as_mut()
                    && panel.native.frame.is_none()
                {
                    panel.intro.registration_needed = true;
                    panel.last_scene = None;
                    panel.window.request_redraw();
                }
            }
            PanelUserEvent::InputMethodError(error) => {
                self.show_input_method_error(error);
            }
            PanelUserEvent::ShowReportDetails(snapshot) => {
                self.show_report_details(event_loop, snapshot);
            }
            PanelUserEvent::PanelImeSettingsFinished {
                settings,
                acknowledged,
            } => self.finish_panel_ime_settings(settings, acknowledged),
            #[cfg(target_os = "linux")]
            PanelUserEvent::AssistantLanguageApplied {
                sequence,
                language,
                settings,
                acknowledged,
            } => {
                if self.assistant_language_sequence == sequence {
                    self.finish_assistant_language(language, settings, acknowledged);
                }
            }
            PanelUserEvent::NativeCompositionReady => {
                self.refresh_assistant_input_owner();
                let assistant_owns_input = self
                    .assistant
                    .as_ref()
                    .is_some_and(|state| state.is_focused || state.assistant_editor_focused());
                if let Some((disconnected, update)) = self
                    .native_sync
                    .as_ref()
                    .and_then(|sync| sync.take_update_with_boundary())
                    && let Some(panel) = self.panel.as_mut()
                {
                    // Capture local ownership before the snapshot updates view
                    // state, including the gap before Focused(true) is delivered.
                    if panel.has_local_panel_interaction() {
                        self.native_auto_shown = false;
                    }
                    if disconnected {
                        panel.assistant_cancel_native();
                    }
                    panel.receive_native_display(update);
                    panel.update_native_position();
                    // A public empty snapshot may only be the intermediate
                    // deletion/commit: queued screen-keyboard input can already
                    // have started a new draft. Keep that visible until settled.
                    let visible = panel.native_composition_visible();
                    let manually_hidden = panel.native.frame.as_ref().is_some_and(|frame| {
                        self.native_hidden_context.as_ref()
                            == Some(&(frame.host.clone(), frame.context))
                    });
                    let can_show = !manually_hidden
                        && !assistant_owns_input
                        && panel.runs_without_window_focus
                        && !panel.has_local_panel_interaction();
                    // The mailbox can coalesce an empty transition between two
                    // fields. Wake from the current context, not an observed
                    // invisible-to-visible edge; manual hiding is context-bound.
                    if visible && !self.panel_visible && can_show {
                        self.apply_panel_visibility(true);
                        self.native_auto_shown = true;
                    } else if !visible && self.native_auto_shown {
                        self.apply_panel_visibility(false);
                    }
                }
            }
            PanelUserEvent::NativeActionFinished {
                host,
                revision,
                result,
            } => {
                if let Some(panel) = self.panel.as_mut() {
                    panel.native_action_finished(host, revision, result);
                }
            }
            PanelUserEvent::NativeKeyboardFinished {
                host,
                revision,
                result,
            } => {
                let assistant_owns_input = self
                    .assistant
                    .as_ref()
                    .is_some_and(|state| state.is_focused || state.assistant_editor_focused());
                if let Some(panel) = self.panel.as_mut() {
                    panel.native_keyboard_finished(host, revision, result);
                    panel.update_native_position();
                    let visible = panel.native_composition_visible();
                    let manually_hidden = panel.native.frame.as_ref().is_some_and(|frame| {
                        self.native_hidden_context.as_ref()
                            == Some(&(frame.host.clone(), frame.context))
                    });
                    let can_show = !manually_hidden
                        && !assistant_owns_input
                        && panel.runs_without_window_focus
                        && !panel.has_local_panel_interaction();
                    if visible && !self.panel_visible && can_show {
                        self.apply_panel_visibility(true);
                        self.native_auto_shown = true;
                    } else if !visible && self.native_auto_shown {
                        self.apply_panel_visibility(false);
                    }
                }
            }
            PanelUserEvent::Quit => event_loop.exit(),
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.close_assistant();
        // No input is handled after exiting. Give the last explicit settings
        // write a bounded shutdown grace period, never an unbounded thread join.
        if let Some(settings) = &mut self.assistant_settings
            && !settings.finish(Duration::from_secs(2))
        {
            eprintln!("Assistant settings durability was not confirmed before shutdown");
        }
        self.native_presentation = None;
        self.native_sync = None;
        if let Some(panel) = self.panel.as_mut() {
            panel.cancel_translation();
            panel.finish_text_editing();
        }
        if let Some(tray) = self.tray.take() {
            tray.shutdown();
        }
        if let Some(instance) = self.instance.take() {
            instance.shutdown();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        self.focus_mapped_assistant(now);
        self.refresh_assistant_input_owner();
        let assistant_pending = self.poll_assistant();
        self.push_panel_ime_settings();
        if let (Some(tray), Some(panel)) = (self.tray.as_mut(), self.panel.as_ref()) {
            tray.set_theme(panel.chrome.theme_preset);
            tray.set_ui_language(panel.chrome.ui_language);
        }
        // Only a successfully presented candidate frame may replace the system
        // popup. The worker needs UI-thread heartbeats, so a stalled UI cannot
        // keep renewing the lease just because its process/socket is alive.
        let presentation_target = self.native_presentation_target();
        let presentation_active =
            self.native_presentation.is_some() && presentation_target.is_some();
        if let Some(presentation) = &self.native_presentation {
            presentation.update(presentation_target);
        }
        let mut poll_states = [PanelPollState::default(); 2];
        for (poll_state, state) in poll_states.iter_mut().zip(
            self.panel
                .iter_mut()
                .filter(|_| self.panel_visible)
                .chain(self.settings.iter_mut()),
        ) {
            if state.report_view.is_some() {
                continue;
            }
            if state.poll_translation() {
                state.window.request_redraw();
            }
            poll_state.translation_pending =
                state.chrome.translation.phase == suzaku_map::ime::gpu::TranslationPhase::Pending;
            if !state.native.showing {
                let update = prediction_feedback::poll(&mut state.engine);
                if update.candidates_changed {
                    state.refresh_composition_candidates();
                }
                if update.changed() {
                    state.window.request_redraw();
                }
            }
            poll_state.prediction_pending =
                !state.native.showing && state.engine.prediction_pending();
            state.fit_window_to_content();
            state.update_native_position();
            if state.interaction.tooltip.advance(now) {
                state.window.request_redraw();
            }
            poll_state.tooltip_deadline = state.interaction.tooltip.deadline();
        }
        let tooltip_deadline =
            panel_wake_deadline(now, assistant_pending, presentation_active, &poll_states);
        let panel_needs_frame = self.panel_visible
            && self
                .panel
                .as_ref()
                .is_some_and(PanelState::needs_periodic_frame);
        let settings_needs_frame = self
            .settings
            .as_ref()
            .is_some_and(PanelState::needs_periodic_frame);
        if !panel_needs_frame && !settings_needs_frame {
            self.next_frame_at = None;
            event_loop.set_control_flow(
                tooltip_deadline.map_or(ControlFlow::Wait, ControlFlow::WaitUntil),
            );
            return;
        }

        let (should_advance, next_frame_at) = periodic_frame_schedule(now, self.next_frame_at);
        if should_advance
            && panel_needs_frame
            && let Some(panel) = self.panel.as_mut()
        {
            panel.advance_periodic_frame();
            panel.window.request_redraw();
        }
        if should_advance
            && settings_needs_frame
            && let Some(settings) = self.settings.as_mut()
        {
            settings.advance_periodic_frame();
            settings.window.request_redraw();
        }
        self.next_frame_at = Some(next_frame_at);
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            tooltip_deadline.map_or(next_frame_at, |deadline| deadline.min(next_frame_at)),
        ));
    }
}

struct PanelState {
    kind: PanelWindowKind,
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    shape_pipeline: wgpu::RenderPipeline,
    text_pipeline: wgpu::RenderPipeline,
    shape_vertex_buffer: wgpu::Buffer,
    shape_vertex_capacity: usize,
    text_vertex_buffer: wgpu::Buffer,
    text_vertex_capacity: usize,
    font_atlas: FontAtlas,
    size: winit::dpi::PhysicalSize<u32>,
    renderer: WgpuCandidateRenderer,
    engine: XRTabletImeEngine,
    /// Startup configuration, then snapshots acknowledged by the host/reload channel.
    confirmed_model_config: Option<suzaku_map::model::ModelProviderConfig>,
    confirmed_completion_mode: suzaku_map::prediction::PredictionOutput,
    chrome: PanelChromeState,
    voice: VoiceInputController,
    translation: translation::PanelTranslation,
    cursor_position: Option<(f32, f32)>,
    modifiers: ModifiersState,
    interaction: PanelInteractionState,
    voice_progress: voice::VoiceTranscriptProgress,
    handwriting_generation: u64,
    last_handwriting_summary: Option<String>,
    last_commit_feedback: Option<String>,
    settings_save_requested: bool,
    /// A main-window command, consumed after auxiliary creation succeeds or fails.
    settings_window_request: Option<bool>,
    intro: quick_start::Intro,
    report_view: Option<report_view::ReportView>,
    report_return_to_settings: bool,
    report_close_key: Option<winit::keyboard::PhysicalKey>,
    assistant_control: assistant::AssistantControl,
    assistant_view: Option<assistant_view::AssistantView>,
    assistant_request: Option<assistant_window::AssistantRequest>,
    assistant_escape_action: Option<assistant_view::AssistantUiAction>,
    assistant_pointer_capture: Option<assistant_view::PointerSource>,
    commit_feedback_ticks: u8,
    completion_history: suzaku_map::panel_support::CompletionHistory,
    next_token_completions: Vec<suzaku_map::panel_support::NextTokenCompletion>,
    local_sentence_frame: Option<composition::LocalSentenceFrame>,
    expanded_window_size: Option<LogicalSize<f64>>,
    expanded_window_base_size: Option<LogicalSize<f64>>,
    expanded_window_pos: Option<PhysicalPosition<i32>>,
    applied_window_decorations: Option<bool>,
    window_scale: f32,
    window_resize_state: windowing::WindowResizeState,
    compact_dock_edge: Option<DockEdge>,
    last_compact_toggle: Option<Instant>,
    is_focused: bool,
    runs_without_window_focus: bool,
    text_focus: suzaku_map::platform::panel_text_focus::PanelTextFocus,
    text_input: keyboard::TextInputState,
    native: native_sync::NativeView,
    native_position: native_position::NativePosition,
    bottom_layout: bottom_layout::BottomLayoutState,
    input_dispatch_guard: bool,
    last_commit_attempt: Option<CommitAttempt>,
    last_interaction_action: Option<(suzaku_map::ime::gpu::InteractionKind, Instant)>,
    last_scene: Option<suzaku_map::ime::gpu::RenderScene>,
    presented_pointer_scene: Option<controller::PresentedPointerScene>,
    last_window_title: String,
    last_frame_diagnostic: Option<String>,
    close_requested: bool,
    quit_requested: bool,
}

impl PanelState {
    async fn new(window: Arc<Window>) -> Result<Self, Box<dyn Error>> {
        Self::new_with_kind(window, PanelWindowKind::Main, None).await
    }

    async fn new_settings(
        window: Arc<Window>,
        mut chrome: PanelChromeState,
    ) -> Result<Self, Box<dyn Error>> {
        chrome.shortcut_recording = None;
        chrome.shortcut_recording_error.clear();
        Self::new_with_kind(window, PanelWindowKind::Settings, Some(chrome)).await
    }

    async fn new_with_kind(
        window: Arc<Window>,
        kind: PanelWindowKind,
        initial_chrome: Option<PanelChromeState>,
    ) -> Result<Self, Box<dyn Error>> {
        let size = window.inner_size();
        // Auxiliary windows inherit the live preview, including unsaved settings.
        let persisted_settings = if kind == PanelWindowKind::Main {
            load_display_settings()
        } else {
            None
        };
        let initial_window_scale = if kind == PanelWindowKind::Main {
            persisted_settings
                .as_ref()
                .map(|settings| settings.window_scale)
                .unwrap_or(FIRST_LAUNCH_WINDOW_SCALE)
        } else {
            1.0
        };
        let initial_base_size = if kind == PanelWindowKind::Main {
            let logical_size = size.to_logical::<f64>(window.scale_factor());
            Some(LogicalSize::new(
                logical_size.width / initial_window_scale as f64,
                logical_size.height / initial_window_scale as f64,
            ))
        } else {
            None
        };
        let is_focused = window.has_focus();
        let runs_without_window_focus =
            kind == PanelWindowKind::Main && main_window_runs_without_focus();
        let mut gpu_init = gpu_init::Initialization::new(kind);
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let surface = gpu_init
            .stage("create-surface")
            .finish(instance.create_surface(window.clone()))?;
        let adapter_stage = gpu_init.stage("request-adapter");
        let mut adapter = adapter_stage.finish(
            instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: Some(&surface),
                    force_fallback_adapter: false,
                })
                .await,
        )?;

        let device_descriptor = wgpu::DeviceDescriptor {
            label: Some("suzaku-panel-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::Performance,
            experimental_features: Default::default(),
            trace: Default::default(),
        };
        let current_alpha =
            render::surface_alpha_mode(&surface.get_capabilities(&adapter).alpha_modes);
        // Hybrid-GPU Linux may prefer opaque discrete GLES over integrated Vulkan
        // with native alpha. Prefer alpha-capable hardware, never software solely
        // for transparent corners, and keep the working adapter on device failure.
        let transparent_adapter =
            if cfg!(target_os = "linux") && !render::surface_supports_alpha(current_alpha) {
                instance
                    .enumerate_adapters(wgpu::Backends::all())
                    .into_iter()
                    .filter(|candidate| candidate.is_surface_supported(&surface))
                    .find(|candidate| {
                        render::prefer_transparent_adapter(
                            current_alpha,
                            candidate.get_info().device_type,
                            &surface.get_capabilities(candidate).alpha_modes,
                        )
                    })
            } else {
                None
            };
        let transparent_device = if let Some(candidate) = transparent_adapter {
            match gpu_init
                .request_device(&candidate, &device_descriptor, "alpha-preference")
                .await
            {
                Ok(device) => {
                    adapter = candidate;
                    Some(device)
                }
                Err(_) => None,
            }
        } else {
            None
        };
        let (device, queue) = match transparent_device {
            Some(device) => device,
            None => {
                gpu_init
                    .request_device(&adapter, &device_descriptor, "selected-adapter")
                    .await?
            }
        };

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .unwrap_or(caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            desired_maximum_frame_latency: 2,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: render::surface_alpha_mode(&caps.alpha_modes),
            view_formats: vec![],
        };
        surface.configure(&device, &config);
        if std::env::var_os("SUZAKU_PANEL_SURFACE_DIAGNOSTICS").is_some() {
            eprintln!(
                "Suzaku {kind:?} surface: {:?} ({:?}); format={format:?}; supported alpha={:?}; selected alpha={:?}",
                adapter.get_info().name,
                adapter.get_info().backend,
                caps.alpha_modes,
                config.alpha_mode,
            );
        }

        let shape_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("suzaku-panel-shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let text_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("suzaku-panel-text-shader"),
            source: wgpu::ShaderSource::Wgsl(TEXT_SHADER.into()),
        });

        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("suzaku-panel-layout"),
            bind_group_layouts: &[],
            push_constant_ranges: &[],
        });

        let shape_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("suzaku-panel-pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shape_shader,
                entry_point: Some("vs_main"),
                buffers: &[PanelVertex::desc()],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shape_shader,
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
        });

        let text_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("suzaku-font-atlas-bind-group-layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            multisampled: false,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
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
        let voice: VoiceInputController = VoiceInputController::new();
        let mut chrome = initial_chrome.unwrap_or(PanelChromeState {
            quick_start: None,
            registration_needed: false,
            seed_text: String::new(),
            compact_mode: false,
            input_modes_expanded: true,
            active_input_mode: InputMode::VirtualKeyboard,
            translation: Default::default(),
            input_focused: is_focused,
            caret_index: 0,
            keyboard_shifted: false,
            keyboard_numeric: false,
            settings_open: false,
            settings_category: Default::default(),
            text_scale: DisplayTextScale::Medium,
            candidate_density: CandidateDensity::Cozy,
            preview_style: PreviewStyle::Compact,
            font_face: FontFaceChoice::Auto,
            text_spacing: TextSpacing::Normal,
            text_smoothing: TextSmoothing::Smooth,
            theme_preset: suzaku_map::ime::gpu::ThemePreset::Suzaku,
            hide_system_titlebar: false,
            panel_layout_mode: Default::default(),
            detected_panel_layout: suzaku_map::ime::gpu::PanelLayoutMode::FollowCaret,
            ui_language: Default::default(),
            voice_state: VoiceCaptureState::Idle,
            voice_permission: VoicePermissionState::Unknown,
            voice_backend_label: "Unknown Voice Host".to_string(),
            voice_supports_live_capture: false,
            hovered_interaction: None,
            pressed_interaction: None,
            voice_transcript: String::new(),
            voice_visual_phase: 0,
            voice_auto_insert: true,
            llm_enabled: false,
            llm_model: LlmModelPreset::Configured,
            llm_temperature: LlmTemperaturePreset::Balanced,
            prediction_notice: None,
            prediction_edit_generation: [0; 2],
            completion_mode: Default::default(),
            completion_edit_generation: 0,
            completion_pending: false,
            shortcut_profile: Default::default(),
            shortcut_bindings: Default::default(),
            native_shortcuts: Default::default(),
            shortcut_edit_generation: 0,
            shortcut_recording: None,
            shortcut_recording_error: String::new(),
            settings_save_failed: false,
            pointer_tap_slop_tenths: 100,
            pointer_tap_max_ms: 420,
            pointer_target_slop_tenths: 50,
            window_scale: 1.0,
            composed_tokens: Vec::new(),
            next_token_candidates: Vec::new(),
            sentence_candidates: Vec::new(),
            sentence_candidate_source_indices: Vec::new(),
            native_candidate_page: None,
            handwriting_strokes: Vec::new(),
            handwriting_candidates: Vec::new(),
            handwriting_hint: "Draw a seed word with mouse or touch.".to_string(),
            settings_scroll_offset: 0.0,
            settings_search_query: String::new(),
            settings_search_focused: false,
            settings_keyboard_focus: None,
            settings_collapsed_sections: Vec::new(),
        });
        if let Some(saved) = persisted_settings.as_ref() {
            apply_display_settings(&mut chrome, saved);
        }
        chrome.prediction_notice = None;
        if kind == PanelWindowKind::Main {
            // Probe once during startup, never from rendering or input events.
            // A settings window inherits this cached result from its main panel.
            let detected = suzaku_map::platform::panel_layout::detect();
            chrome.detected_panel_layout = detected.mode;
            eprintln!(
                "Suzaku panel layout: preference={} detected={} effective={} reason={}",
                chrome.panel_layout_mode.id(),
                detected.mode.id(),
                chrome.effective_panel_layout().id(),
                detected.reason,
            );
        }
        let ime_settings = if kind == PanelWindowKind::Main {
            suzaku_map::ime::settings::ImeSettings::load().ok()
        } else {
            None
        };
        if kind == PanelWindowKind::Main {
            // The display cache is not authority to enable a model at startup.
            // Invalid settings leave local input usable without choosing another endpoint.
            chrome.llm_enabled = ime_settings.as_ref().is_some_and(|s| s.llm_enabled);
            if let Some(settings) = &ime_settings {
                chrome.completion_mode = settings.completion_mode;
                chrome.llm_temperature =
                    LlmTemperaturePreset::from_tenths(settings.provider.temperature_tenths);
                chrome.translation.cloud =
                    settings.provider.scope == suzaku_map::model::ModelScope::Cloud;
            }
        }
        apply_pointer_stability_env_overrides(&mut chrome);

        if let Some(bridge) = voice.bridge.as_ref() {
            chrome.voice_backend_label = bridge.source_label().to_string();
            chrome.voice_supports_live_capture = bridge.supports_live_capture();
            chrome.voice_permission = bridge.permission_state();
        } else {
            chrome.voice_backend_label = "Fallback Samples".to_string();
            chrome.voice_supports_live_capture = false;
            chrome.voice_permission = VoicePermissionState::Unavailable;
        }

        let font_atlas = create_font_atlas(
            &device,
            &queue,
            &text_bind_group_layout,
            chrome.font_face,
            chrome.text_smoothing,
        );
        let text_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("suzaku-panel-text-layout"),
            bind_group_layouts: &[&text_bind_group_layout],
            push_constant_ranges: &[],
        });
        let text_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("suzaku-panel-text-pipeline"),
            layout: Some(&text_layout),
            vertex: wgpu::VertexState {
                module: &text_shader,
                entry_point: Some("vs_main"),
                buffers: &[TextVertex::desc()],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &text_shader,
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
        });

        let mut engine = XRTabletImeEngine::new(EngineConfig::default());
        if let Some(settings) = &ime_settings {
            engine.set_language(settings.language.id());
        }
        engine.set_source(InputSource::GazeDwell);
        engine.update_signal(SignalState {
            pointer_precision: 0.42,
            gaze_stability: 0.50,
            host_intent_weight: 0.80,
            source_confidence: 0.70,
        });
        engine.seed(&chrome.seed_text);

        let shape_vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("suzaku-panel-shape-vertices"),
            size: MIN_STREAMING_VERTEX_BUFFER_CAPACITY as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let text_vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("suzaku-panel-text-vertices"),
            size: MIN_STREAMING_VERTEX_BUFFER_CAPACITY as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut state = Self {
            kind,
            window,
            surface,
            device,
            queue,
            config: config.clone(),
            shape_pipeline,
            text_pipeline,
            shape_vertex_buffer,
            shape_vertex_capacity: MIN_STREAMING_VERTEX_BUFFER_CAPACITY,
            text_vertex_buffer,
            text_vertex_capacity: MIN_STREAMING_VERTEX_BUFFER_CAPACITY,
            font_atlas,
            size,
            renderer: WgpuCandidateRenderer::new(config.width as f32, config.height as f32),
            engine,
            confirmed_completion_mode: ime_settings
                .as_ref()
                .map(|settings| settings.completion_mode)
                .unwrap_or_default(),
            confirmed_model_config: ime_settings.map(|settings| settings.provider),
            chrome,
            voice,
            translation: Default::default(),
            cursor_position: None,
            modifiers: ModifiersState::default(),
            interaction: PanelInteractionState {
                scale_drag_start_scale: initial_window_scale,
                ..PanelInteractionState::default()
            },
            voice_progress: Default::default(),
            handwriting_generation: 0,
            last_handwriting_summary: None,
            last_commit_feedback: None,
            settings_save_requested: false,
            settings_window_request: None,
            intro: Default::default(),
            report_view: None,
            report_return_to_settings: false,
            report_close_key: None,
            assistant_control: Default::default(),
            assistant_view: None,
            assistant_request: None,
            assistant_escape_action: None,
            assistant_pointer_capture: None,
            commit_feedback_ticks: 0,
            completion_history: Default::default(),
            next_token_completions: Vec::new(),
            local_sentence_frame: None,
            expanded_window_size: None,
            expanded_window_base_size: initial_base_size,
            expanded_window_pos: None,
            applied_window_decorations: None,
            window_scale: initial_window_scale,
            window_resize_state: Default::default(),
            compact_dock_edge: None,
            last_compact_toggle: None,
            is_focused,
            runs_without_window_focus,
            text_focus: Default::default(),
            text_input: Default::default(),
            native: Default::default(),
            native_position: Default::default(),
            bottom_layout: Default::default(),
            input_dispatch_guard: false,
            last_commit_attempt: None,
            last_interaction_action: None,
            last_scene: None,
            presented_pointer_scene: None,
            last_window_title: String::new(),
            last_frame_diagnostic: None,
            close_requested: false,
            quit_requested: false,
        };
        if kind == PanelWindowKind::Main {
            if (initial_window_scale - 1.0).abs() > f32::EPSILON {
                state.set_window_scale(initial_window_scale);
            } else {
                state.window_scale = 1.0;
            }
            state.reconfigure_model_provider();
        }

        state.apply_window_decorations();
        state.apply_panel_layout_change(suzaku_map::ime::gpu::PanelLayoutMode::FollowCaret);
        state.sync_text_input_state();
        Ok(state)
    }
}

/// Recording belongs to the focused settings window, not the mirrored main panel.
fn mirror_settings_chrome(settings: &mut PanelChromeState, main: &PanelChromeState) -> bool {
    let mut next = main.clone();
    next.shortcut_recording = settings.shortcut_recording;
    next.shortcut_recording_error = settings.shortcut_recording_error.clone();
    if *settings == next {
        return false;
    }
    *settings = next;
    true
}

fn apply_pointer_stability_env_overrides(chrome: &mut PanelChromeState) {
    if let Ok(raw_tap_slop_px) = std::env::var("SUZAKU_POINTER_TAP_SLOP_PX")
        && let Ok(px) = raw_tap_slop_px.parse::<f32>()
    {
        let clamped = (px * 10.0).round().clamp(20.0, 120.0) as u16;
        chrome.pointer_tap_slop_tenths = clamped;
    }
    if let Ok(raw_tap_max_ms) = std::env::var("SUZAKU_POINTER_TAP_MAX_MS")
        && let Ok(ms) = raw_tap_max_ms.parse::<u16>()
    {
        chrome.pointer_tap_max_ms = ms;
    }
    if let Ok(raw_target_slop_px) = std::env::var("SUZAKU_POINTER_TARGET_SLOP_PX")
        && let Ok(px) = raw_target_slop_px.parse::<f32>()
    {
        let clamped = (px * 10.0).round().clamp(10.0, 120.0) as u16;
        chrome.pointer_target_slop_tenths = clamped;
    }

    normalize_pointer_stability_settings(chrome);
}
