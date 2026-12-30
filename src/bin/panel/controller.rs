use super::{
    PanelState, PanelWindowKind, advance_commit_feedback_state, next_vertex_buffer_capacity,
};
use crate::app_state::normalize_pointer_stability_settings;
use crate::helpers::point_in_rect;
use crate::helpers::window_title;
use crate::render::build_frame_vertices;
use std::time::{Duration, Instant};
#[cfg(target_os = "linux")]
use suzaku_map::ime::companion::latency;
use suzaku_map::ime::gpu::{
    InputMode, InteractionKind, RenderScene, SettingsScrollMetadata, VirtualKeyboardKey,
    VoiceCaptureState, VoicePermissionState, WgpuCandidateRenderer,
};
use suzaku_map::ime::{CommitOptions, Snapshot, candidates::CandidateNavigation};
use suzaku_map::platform::gpu_host::is_quit_shortcut;
use suzaku_map::platform::ime_host_adapter::{ImeHostSessionBridge, shared_session_bridge};
use suzaku_map::platform::ime_host_dispatch::current_ime_host_dispatch;
use suzaku_map::platform::text_output_host::commit_text_to_active_target;
#[cfg(not(target_os = "linux"))]
use suzaku_map::platform::text_output_host::{HostTextOutputResult, HostTextOutputStatus};
use suzaku_map::platform::voice_host::open_voice_permission_settings;
use wgpu::SurfaceError;
use winit::keyboard::{KeyCode, PhysicalKey};

/// Only the lightweight hit geometry of an actually presented frame survives
/// ordinary draft-cache invalidation. Candidate identities never use this fallback.
pub(super) struct PresentedPointerScene {
    size: winit::dpi::PhysicalSize<u32>,
    scale_factor: f64,
    window_scale: f32,
    targets: Vec<suzaku_map::ime::gpu::InteractiveTarget>,
    candidate_viewport: Option<suzaku_map::ime::gpu::CandidateViewport>,
}

/// Permission for one already-acquired completion release, not a new hit target.
pub(super) struct HeldCompletion {
    edit: suzaku_map::panel_support::NextTokenCompletion,
    language: String,
    truncated: bool,
}

/// A Back press belongs to one history state, not whichever edit is newest
/// when the same button is redrawn under the pointer.
pub(super) struct HeldRewind {
    revision: u64,
    seed: String,
    language: String,
}

fn upload_vertex_data(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    buffer: &mut wgpu::Buffer,
    capacity: &mut usize,
    label: &'static str,
    bytes: &[u8],
) {
    if bytes.is_empty() {
        return;
    }
    let next_capacity = next_vertex_buffer_capacity(*capacity, bytes.len());
    if next_capacity != *capacity {
        *buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: next_capacity as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        *capacity = next_capacity;
    }
    queue.write_buffer(buffer, 0, bytes);
}

#[cfg(any(not(target_os = "linux"), test))]
fn host_commit_fallback_text(fallback_text: &str, committed: Option<String>) -> String {
    committed
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| {
            if fallback_text.trim().is_empty() {
                "Candidate commit".to_string()
            } else {
                fallback_text.to_string()
            }
        })
}

fn commit_feedback_text(candidate_text: &str, delivered: bool, message: &str) -> String {
    if delivered {
        format!("Sent to active app: {candidate_text}")
    } else {
        format!("Delivery not confirmed · draft retained; check target before retrying · {message}")
    }
}

fn commit_feedback_ticks_for_delivery(delivered: bool) -> u8 {
    if delivered { 24 } else { 40 }
}

impl PanelState {
    fn voice_frame_active(&self) -> bool {
        self.kind == PanelWindowKind::Main
            && (self.is_focused || self.runs_without_window_focus)
            && self.chrome.active_input_mode == InputMode::Dictation
            && self.chrome.voice_state == VoiceCaptureState::Listening
    }

    // Text previews have their own slower, phase-aligned wakeups.
    pub(super) fn needs_periodic_frame(&self) -> bool {
        if self.assistant_view.is_some() {
            return false;
        }
        if let Some(report) = self.report_view.as_ref() {
            return report.has_input_method_error();
        }
        self.voice_frame_active()
            || self.bottom_render_needs_retry()
            || self.chrome.voice_visual_phase != 0
            || self.commit_feedback_ticks > 0
    }

    pub(super) fn advance_periodic_frame(&mut self) {
        if self.assistant_view.is_some() {
            return;
        }
        if let Some(report) = self.report_view.as_mut() {
            report.advance_input_method_error();
            return;
        }
        if self.voice_frame_active() {
            self.poll_voice_bridge();
        }
        if self.voice_frame_active() {
            self.chrome.voice_visual_phase = self.chrome.voice_visual_phase.wrapping_add(1) % 24;
        } else {
            self.chrome.voice_visual_phase = 0;
        }

        let (next_ticks, should_clear_feedback) =
            advance_commit_feedback_state(self.commit_feedback_ticks);
        self.commit_feedback_ticks = next_ticks;
        if should_clear_feedback {
            self.last_commit_feedback = None;
        }
    }

    pub(super) fn dispatch_input<F, R>(&mut self, handler: F) -> Option<R>
    where
        F: FnOnce(&mut Self) -> R,
    {
        if self.input_dispatch_guard {
            return None;
        }
        self.input_dispatch_guard = true;
        let result = handler(self);
        self.input_dispatch_guard = false;
        Some(result)
    }

    fn is_host_marked_text_roundtrip_ready(&self) -> bool {
        current_ime_host_dispatch().marked_text_roundtrip
    }

    #[cfg(not(target_os = "linux"))]
    fn is_host_commit_roundtrip_ready(&self) -> bool {
        current_ime_host_dispatch().commit_roundtrip
    }

    #[cfg(not(target_os = "linux"))]
    fn is_host_roundtrip_ready(&self) -> bool {
        self.is_host_marked_text_roundtrip_ready() && self.is_host_commit_roundtrip_ready()
    }

    pub(super) fn move_candidate_selection(&mut self, delta: isize) {
        if self.native.showing {
            self.navigate_native_candidates(CandidateNavigation::Move(delta));
            return;
        }
        let previous = self.engine.selected_index();
        self.engine.move_selection_in_place(delta);
        if self.engine.selected_index() == previous {
            return;
        }
        self.refresh_composition_selection();
        if !self.is_host_marked_text_roundtrip_ready() {
            return;
        }
        let bridge = shared_session_bridge();
        let _ = bridge.activate_session();
        bridge.move_selection(delta);
    }

    pub(super) fn change_native_candidate_page(&mut self, forward: bool) {
        self.navigate_native_candidates(CandidateNavigation::Page(if forward { 1 } else { -1 }));
    }

    fn navigate_native_candidates(&mut self, navigation: CandidateNavigation) {
        if !self.native.showing || self.native_candidates_busy() {
            return;
        }
        let target = self
            .native
            .frame
            .as_ref()
            .filter(|frame| frame.visible())
            .and_then(|frame| navigation.selection(frame.selected, frame.candidates.len()));
        if let Some(index) = target {
            self.native_action(suzaku_map::ime::companion::NativeOperation::Select(index));
        }
    }

    /// Do not turn scrolling over the seed, tools or surrounding desktop into
    /// candidate navigation. The union includes gaps between the actual cards.
    pub(super) fn scroll_native_candidates(&mut self, delta: f32) -> bool {
        if !self.native.showing
            || !self.candidate_surface_active()
            || !delta.is_finite()
            || delta == 0.0
        {
            return false;
        }
        let Some((x, y)) = self.cursor_position else {
            return false;
        };
        if self.chrome.native_candidate_list.is_some() {
            return self
                .native_scroll_viewport()
                .is_some_and(|view| self.scroll_candidate_list(view, delta));
        }
        let Some(scene) = &self.last_scene else {
            return false;
        };
        let bounds = scene
            .interactive_targets
            .iter()
            .filter(|target| {
                matches!(
                    target.kind,
                    InteractionKind::Candidate(_) | InteractionKind::NativeCandidatePage(_)
                )
            })
            .fold(None::<[f32; 4]>, |bounds, target| {
                let [left, top, width, height] = target.rect;
                Some(match bounds {
                    None => [left, top, left + width, top + height],
                    Some([l, t, r, b]) => [
                        l.min(left),
                        t.min(top),
                        r.max(left + width),
                        b.max(top + height),
                    ],
                })
            });
        if bounds.is_some_and(|[left, top, right, bottom]| {
            x >= left && x <= right && y >= top && y <= bottom
        }) {
            self.change_native_candidate_page(delta < 0.0);
            true
        } else {
            false
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn host_commit_selected_candidate(
        &self,
        selected_index: usize,
        force: bool,
        fallback_text: &str,
    ) -> Option<HostTextOutputResult> {
        if !self.is_host_roundtrip_ready() {
            return None;
        }

        let bridge = shared_session_bridge();
        let _ = bridge.activate_session();
        bridge.select_candidate(selected_index);
        if !bridge.commit_selected(force) {
            return None;
        }

        let committed = bridge
            .take_last_committed_text()
            .filter(|text: &String| !text.trim().is_empty());
        let committed = host_commit_fallback_text(fallback_text, committed);

        let output = HostTextOutputResult {
            status: HostTextOutputStatus::Delivered,
            message: format!("Sent to active app via IME host: {committed}"),
        };

        Some(output)
    }

    pub(super) fn set_window_focus(&mut self, focused: bool) {
        if self.is_focused == focused {
            return;
        }
        self.is_focused = focused;
        if focused {
            let recovery = self.take_native_typing_draft();
            self.leave_native_view();
            self.restore_local_recovery(recovery);
        }
        if !focused {
            self.interaction.touch_owner = None;
            self.end_settings_scroll_drag();
            self.chrome.cancel_shortcut_recording();
            self.text_input.clear_shortcut_hold();
            self.modifiers = Default::default();
            self.text_input.clear();
            self.text_focus.forget();
            self.clear_pointer_hover();
            if self.kind == PanelWindowKind::Main {
                self.chosen_canvas_abandon_state();
            } else {
                self.clear_pressed_interaction();
            }
            if self.is_host_marked_text_roundtrip_ready() {
                let bridge = shared_session_bridge();
                let _ = bridge.activate_session();
                bridge.clear_marked_text();
            }
            self.clear_sentence_candidate_scroll();
            self.voice_progress.reset();
            self.chrome.blur_input();
            self.interaction.touch_tap_pending = false;
            self.interaction.touch_start_position = None;
            self.interaction.scale_dragging = false;
            self.interaction.scale_drag_start_cursor_x = None;
            self.interaction.panel_dragging = false;
            self.interaction.panel_drag_moved = false;
            self.interaction.compact_hovered = false;
            self.interaction.panel_drag_start_cursor = None;
            self.interaction.panel_drag_start_window_pos = None;
            self.interaction.last_input_was_touch = false;
            self.interaction.panel_drag_start_instant = None;
            if self.chrome.voice_state == VoiceCaptureState::Listening {
                self.stop_voice_capture();
            }
            self.interaction.handwriting_last_sample = None;
            self.interaction.handwriting_last_sample_position = None;
        }
    }

    fn chosen_canvas_abandon_state(&mut self) {
        // Partial ink is retained on blur. Complete its recognition before
        // dropping gesture state, just as a cancelled touch already does.
        self.finish_handwriting_stroke();
        self.clear_pressed_interaction();
        self.clear_sentence_candidate_scroll();
        self.interaction.touch_tap_pending = false;
        self.interaction.touch_start_position = None;
        self.interaction.scale_dragging = false;
        self.interaction.scale_drag_start_cursor_x = None;
        self.interaction.scale_drag_start_scale = self.window_scale;
        self.interaction.panel_dragging = false;
        self.interaction.panel_drag_moved = false;
        self.interaction.compact_hovered = false;
        self.interaction.panel_drag_start_cursor = None;
        self.interaction.panel_drag_start_window_pos = None;
        self.interaction.panel_drag_start_instant = None;
        if self.chrome.active_input_mode == InputMode::Handwriting
            && self.chrome.handwriting_strokes.is_empty()
        {
            self.chrome.handwriting_hint = "Draw a seed word with mouse or touch.".to_string();
        }
        if self.chrome.voice_state == VoiceCaptureState::Listening {
            self.stop_voice_capture();
        }
        self.chrome.blur_input();
        self.interaction.last_input_was_touch = false;
        self.interaction.handwriting_last_sample = None;
        self.interaction.handwriting_last_sample_position = None;
    }

    pub(super) fn commit_selected_candidate_to_host(&mut self, options: CommitOptions) -> bool {
        if self.native.showing {
            let selected = self.view_snapshot().selected_index;
            return self.native_action(suzaku_map::ime::companion::NativeOperation::Commit(
                selected,
            ));
        }
        if self.prevent_commit_into_panel() {
            return false;
        }
        self.commit_standalone_candidate(self.engine.selected_index(), options)
    }

    pub(super) fn commit_primary_sentence_candidate(&mut self) -> bool {
        let Some(index) = self
            .chrome
            .sentence_candidate_source_indices
            .first()
            .copied()
        else {
            return false;
        };
        self.commit_sentence_candidate(index)
    }

    pub(super) fn commit_keyboard_candidate(&mut self) {
        if self.chrome.input_focused {
            self.chrome.blur_input();
            return;
        }
        if !self.native.showing {
            let explicit = self.engine.selected_completion_text(true).is_some();
            let source = if explicit {
                Some(self.engine.selected_index())
            } else {
                self.chrome
                    .sentence_candidate_source_indices
                    .first()
                    .copied()
            };
            if !source.is_some_and(|index| self.local_keyboard_choice_presented(index)) {
                // A complete frame can still hide cards (translation or clipping).
                // Neither an explicit choice nor the original primary may fall
                // back to another payload merely because its target is absent.
                self.window.request_redraw();
                return;
            }
            // Navigation/absolute selection is an explicit user decision.
            // Never replace it with the primary card, including on send failure.
            if explicit {
                let _ = self.commit_selected_candidate_to_host(CommitOptions { force: true });
                return;
            }
        }
        // A local card rejected for a missing/stale identity is not permission
        // to send a different default choice. Native hosts retain their own
        // selected-candidate fallback and revision-bound action validation.
        if !self.commit_primary_sentence_candidate() && self.native.showing {
            let _ = self.commit_selected_candidate_to_host(CommitOptions { force: true });
        }
    }

    pub(super) fn keyboard_candidates_presented(&self) -> bool {
        self.last_scene.is_some() && self.candidate_surface_active()
    }

    fn candidate_surface_active(&self) -> bool {
        self.kind == PanelWindowKind::Main
            && self.report_view.is_none()
            && !self.chrome.settings_open
            && !self.chrome.compact_mode
            && !self.native.occluded
            && self.pointer_geometry_is_current()
    }

    /// A scroll burst can span several events between two paints. Retain
    /// only the viewport for accumulating deltas, never a clickable card.
    pub(super) fn native_scroll_viewport(&self) -> Option<suzaku_map::ime::gpu::CandidateViewport> {
        let list = self.chrome.native_candidate_list.as_ref()?;
        let view = self.presented_pointer_scene.as_ref()?.candidate_viewport?;
        Some(list.scroll_viewport(view))
    }

    pub(super) fn local_keyboard_choice_presented(&self, index: usize) -> bool {
        self.keyboard_candidates_presented()
            && self.resolve_sentence_candidate_index(index) == Some(index)
            && self.last_scene.as_ref().is_some_and(|scene| {
                scene
                    .interactive_targets
                    .iter()
                    .any(|target| target.kind == InteractionKind::Candidate(index))
            })
    }

    pub(super) fn commit_sentence_candidate(&mut self, index: usize) -> bool {
        if self.native_action(suzaku_map::ime::companion::NativeOperation::Commit(index)) {
            return true;
        }
        if self.prevent_commit_into_panel() {
            return false;
        }
        let Some(index) = self.resolve_sentence_candidate_index(index) else {
            return false;
        };
        self.commit_standalone_candidate(index, CommitOptions { force: true })
    }

    fn commit_standalone_candidate(&mut self, index: usize, options: CommitOptions) -> bool {
        let Some(candidate) = self.engine.candidates().get(index) else {
            return false;
        };

        if self.is_duplicate_commit(index, &candidate.text) {
            return false;
        }

        let text = candidate.text.clone();
        self.engine.select_candidate_in_place(index);
        if !self.engine.can_commit(&options) {
            return false;
        }
        self.chrome.blur_input();
        // The standalone Linux panel owns this candidate. Its in-process host
        // bridge is not the remote IBus engine and must not substitute or consume it.
        #[cfg(target_os = "linux")]
        let output = commit_text_to_active_target(&text);
        #[cfg(not(target_os = "linux"))]
        let output = self
            .host_commit_selected_candidate(index, options.force, &text)
            .unwrap_or_else(|| commit_text_to_active_target(&text));
        self.note_commit_attempt(index, &text);
        let delivered = output.delivered_successfully();
        self.last_commit_feedback = Some(commit_feedback_text(&text, delivered, &output.message));
        self.commit_feedback_ticks = commit_feedback_ticks_for_delivery(delivered);
        if delivered {
            // Delivery is synchronous here: no other UI event can change this
            // checked selection before its acknowledgement. Failures retain it.
            self.engine.commit_in_place(options);
            self.clear_sentence_candidate_scroll();
            self.reset_after_commit();
        }
        true
    }

    fn prevent_commit_into_panel(&mut self) -> bool {
        // The Linux IPC commits to the *currently* focused IBus context. A
        // directly edited panel/settings window must not become its own target.
        if cfg!(target_os = "linux") && (self.is_focused || self.chrome.settings_open) {
            self.finish_text_editing();
            self.last_commit_feedback =
                Some("Focus the target app, then click a candidate to send.".into());
            self.commit_feedback_ticks = 180;
            self.window.request_redraw();
            return true;
        }
        false
    }

    fn resolve_sentence_candidate_index(&self, index: usize) -> Option<usize> {
        // Cards carry engine source indices, not normalized captions or display
        // slots. Different payloads may deliberately share a caption, case or
        // punctuation. Never redirect a click to the first similar candidate.
        self.current_sentence_sources()?
            .contains(&index)
            .then_some(index)
    }

    // Retain the historical formatting regression, but never use this lossy
    // normalization as a candidate identity or a send-target fallback.
    #[cfg(test)]
    pub(super) fn normalize_candidate_text(text: &str) -> String {
        text.to_lowercase()
            .trim()
            .trim_end_matches(['.', '!', '?'])
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub(super) fn current_scene(&mut self) -> RenderScene {
        let snapshot = self.view_snapshot();
        self.current_scene_with_snapshot(&snapshot)
    }

    fn current_scene_with_snapshot(&mut self, snapshot: &Snapshot) -> RenderScene {
        self.prepare_layout(snapshot, false).0
    }

    fn prepare_layout(
        &mut self,
        snapshot: &Snapshot,
        include_overlays: bool,
    ) -> (RenderScene, Vec<crate::render::PanelOverlay>) {
        if self.report_view.is_none() && self.assistant_view.is_none() {
            self.poll_translation();
        }
        use suzaku_map::ime::gpu::with_font_metrics;
        // The scene and floating hints must use one font revision. Learning a glyph
        // from an overlay (or switching languages/evicting the atlas) can change both.
        // Bound relayout work; always upload the final frame's glyphs, even at the limit.
        for attempt in 0..=3 {
            let (scene, overlays): (_, Vec<crate::render::PanelOverlay>) =
                with_font_metrics(self.font_atlas.layout_metrics.clone(), || {
                    let scene = self.build_scene_with_snapshot(snapshot);
                    let overlays = if !include_overlays || self.assistant_view.is_some() {
                        Vec::new()
                    } else if self.report_view.is_some() {
                        self.build_report_input_method_error().into_iter().collect()
                    } else {
                        self.build_hover_tooltip(&scene)
                            .into_iter()
                            .chain(self.build_commit_feedback(&scene))
                            .collect()
                    };
                    (scene, overlays)
                });
            let before = self.font_atlas.layout_revision;
            self.font_atlas.ensure_glyphs(
                &self.gpu.queue,
                self.kind
                    .font_language(self.chrome.ui_language, &snapshot.active_language),
                scene
                    .atlas_glyphs
                    .iter()
                    .chain(overlays.iter().flat_map(|overlay| &overlay.atlas_glyphs)),
            );
            if before == self.font_atlas.layout_revision || attempt == 3 {
                return (scene, overlays);
            }
        }
        unreachable!("the bounded layout loop returns its final frame")
    }

    fn build_scene_with_snapshot(&mut self, snapshot: &Snapshot) -> RenderScene {
        if let Some(view) = self.assistant_view.as_mut() {
            return view.scene([self.size.width, self.size.height], &self.chrome);
        }
        if let Some(view) = self.report_view.as_mut() {
            return view.scene(
                &self.chrome,
                self.size.width as f32,
                self.size.height as f32,
            );
        }
        let mut scene = match self.kind {
            PanelWindowKind::Main => {
                // Candidate layout must end above the independently authorized
                // assistant strip. Reusing the full-height renderer and then
                // painting over it would leave candidate hit targets beneath
                // the strip. A tiny/clamped viewport hides the strip entirely,
                // matching assistant_strip_scene's visibility boundary.
                let strip_height = self.assistant_strip_height();
                let reduced_renderer = (strip_height > 0.0
                    && self.size.height as f32 > strip_height + 40.0)
                    .then(|| {
                        WgpuCandidateRenderer::new(
                            self.size.width as f32,
                            (self.size.height as f32 - strip_height).max(1.0),
                        )
                    });
                let renderer = reduced_renderer.as_ref().unwrap_or(&self.renderer);
                let mut chrome = self.chrome.clone();
                // Local render-only state: never mirror it into Settings or
                // mistake the independent engine for the focused IBus host.
                if self.native.showing {
                    chrome.input_focused = false;
                }
                self.project_intro(&mut chrome, &snapshot.active_language);
                self.text_input.preview(&mut chrome, false);
                chrome.prediction_notice = self.prediction_notice_for_frame(&chrome);
                chrome.settings_open = false;
                chrome.hovered_interaction = self.interaction.hovered_interaction;
                chrome.pressed_interaction = self.interaction.pressed_interaction;
                chrome.window_scale = self.window_scale;
                let sentence_candidate_scroll = self
                    .interaction
                    .sentence_candidate_scroll_index
                    .and_then(|index| {
                        self.interaction
                            .sentence_candidate_scroll_started_at
                            .as_ref()
                            .map(|started_at| (index, *started_at))
                    });
                let next_token_candidate_scroll = self
                    .interaction
                    .next_token_candidate_scroll_index
                    .and_then(|index| {
                        self.interaction
                            .next_token_candidate_scroll_started_at
                            .as_ref()
                            .map(|started_at| (index, *started_at))
                    });
                let handwriting_candidate_scroll = self
                    .interaction
                    .handwriting_candidate_scroll_index
                    .and_then(|index| {
                        self.interaction
                            .handwriting_candidate_scroll_started_at
                            .as_ref()
                            .map(|started_at| (index, *started_at))
                    });
                let settings_option_text_scroll = self
                    .interaction
                    .settings_option_text_scroll_target
                    .and_then(|kind| {
                        self.interaction
                            .settings_option_text_scroll_started_at
                            .as_ref()
                            .map(|started_at| (kind, *started_at))
                    });
                if chrome.compact_mode {
                    renderer.build_compact_scene(
                        snapshot,
                        &chrome,
                        self.interaction.compact_hovered,
                        self.interaction.panel_dragging,
                    )
                } else {
                    renderer.build_panel_scene(
                        snapshot,
                        &chrome,
                        sentence_candidate_scroll,
                        next_token_candidate_scroll,
                        handwriting_candidate_scroll,
                        settings_option_text_scroll,
                    )
                }
            }
            PanelWindowKind::Settings => {
                let mut chrome = self.chrome.clone();
                self.text_input.preview(&mut chrome, true);
                chrome.hovered_interaction = self.interaction.hovered_interaction;
                chrome.pressed_interaction = self.interaction.pressed_interaction;
                self.renderer.build_settings_scene(
                    &chrome,
                    self.interaction
                        .settings_option_text_scroll_target
                        .and_then(|kind| {
                            self.interaction
                                .settings_option_text_scroll_started_at
                                .as_ref()
                                .map(|started_at| (kind, *started_at))
                        }),
                )
            }
        };
        if self.kind == PanelWindowKind::Main {
            self.assistant_strip_scene(&mut scene);
        }
        self.sync_settings_scroll_interaction_metadata(&scene.settings_scroll_metadata);
        scene
    }

    fn sync_settings_scroll_interaction_metadata(
        &mut self,
        metadata: &Option<SettingsScrollMetadata>,
    ) {
        let Some(settings_scroll_metadata) = metadata else {
            self.interaction.settings_scroll_track_rect = None;
            self.interaction.settings_scroll_handle_rect = None;
            self.interaction.settings_scroll_max_offset = 0.0;
            self.interaction.settings_scroll_drag_range = 0.0;
            self.interaction.settings_scroll_visible_height = 0.0;
            self.interaction.settings_scroll_content_height = 0.0;
            return;
        };

        self.interaction.settings_scroll_track_rect = Some(settings_scroll_metadata.track_rect);
        self.interaction.settings_scroll_handle_rect = Some(settings_scroll_metadata.handle_rect);
        self.interaction.settings_scroll_max_offset =
            settings_scroll_metadata.max_scroll_offset.max(0.0);
        self.interaction.settings_scroll_drag_range =
            settings_scroll_metadata.handle_drag_range.max(0.0);
        self.interaction.settings_scroll_visible_height =
            settings_scroll_metadata.visible_height.max(0.0);
        self.interaction.settings_scroll_content_height =
            settings_scroll_metadata.content_height.max(0.0);
        // A composition filters a render-only clone. Its shorter results must
        // not overwrite the navigation retained for the committed query.
        if self.kind != PanelWindowKind::Settings || !self.text_input.composing() {
            self.chrome.settings_scroll_offset = self
                .chrome
                .settings_scroll_offset
                .clamp(0.0, self.interaction.settings_scroll_max_offset);
        }
    }

    pub(super) fn recover_surface(&mut self) {
        // Swapchain recovery is required even when the viewport size is unchanged.
        self.native.presented = None;
        self.invalidate_pointer_scene();
        self.surface.configure(&self.gpu.device, &self.config);
        self.window.request_redraw();
    }

    pub(super) fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            self.invalidate_pointer_scene();
            return;
        }
        if self.size.width == width && self.size.height == height {
            return;
        }
        self.invalidate_pointer_scene();
        let external_resize =
            self.is_external_window_resize(winit::dpi::PhysicalSize::new(width, height));
        if self.kind == PanelWindowKind::Main && !self.chrome.compact_mode {
            let logical_size = winit::dpi::PhysicalSize::new(width, height)
                .to_logical::<f64>(self.window.scale_factor());
            if external_resize && self.size.width != width {
                self.record_scaled_expanded_size(logical_size);
            }
            self.note_expanded_window_position();
        }
        self.size.width = width;
        self.size.height = height;
        self.config.width = width;
        self.config.height = height;
        self.renderer =
            suzaku_map::ime::gpu::WgpuCandidateRenderer::new(width as f32, height as f32);
        self.surface.configure(&self.gpu.device, &self.config);
        self.last_scene = None;
        self.constrain_expanded_window_position();
        if self.kind == PanelWindowKind::Settings
            && self.report_view.is_none()
            && self.assistant_view.is_none()
        {
            self.reveal_settings_focus();
        }
    }

    pub(super) fn current_frame_with_snapshot(
        &mut self,
        snapshot: &Snapshot,
    ) -> (RenderScene, Vec<crate::render::PanelOverlay>) {
        self.prepare_layout(snapshot, true)
    }

    pub(super) fn render(&mut self) -> Result<(), SurfaceError> {
        #[cfg(target_os = "linux")]
        let render_started = latency::now();
        self.last_scene = None;
        self.presented_pointer_scene = None;
        if let Some(view) = self.report_view.as_mut() {
            view.unpresent();
        }
        if let Some(view) = self.assistant_view.as_mut() {
            view.unpresent();
        }
        self.assistant_strip_unpresent();
        if self.defer_candidate_height_change() {
            // Nothing was submitted. Preserve only the last painted identity
            // for this field while X11 resizes, never its clickable targets.
            // presented_native_target rejects hidden, private or changed fields.
            return Ok(());
        }
        // A failed surface acquisition/presentation must relinquish the popup.
        self.native.presented = None;
        if self.defer_bottom_render() {
            // An empty keyboard can gain a full candidate page in one event.
            // Do not present zero-height choices in the old viewport while
            // waiting for its asynchronous size acknowledgement. The normal
            // frame timer retries, bounded by the existing resize deadline.
            return Ok(());
        }
        let snapshot = self.view_snapshot();
        let (scene, overlays) = self.current_frame_with_snapshot(&snapshot);
        let next_window_title = if self.assistant_view.is_some() {
            format!(
                "Suzaku · {}",
                self.chrome.ui_language.tr("Local operation assistant")
            )
        } else if let Some(report) = self.report_view.as_ref() {
            format!(
                "Suzaku · {}",
                self.chrome.ui_language.tr(report.title_key())
            )
        } else {
            match self.kind {
                PanelWindowKind::Main => {
                    window_title(self.chrome.ui_language, self.chrome.compact_mode)
                }
                PanelWindowKind::Settings => {
                    format!("Suzaku · {}", self.chrome.ui_language.tr("Panel Settings"))
                }
            }
        };
        if next_window_title != self.last_window_title {
            self.window.set_title(&next_window_title);
            self.last_window_title = next_window_title;
        }
        let vertices = build_frame_vertices(
            &scene,
            &overlays,
            self.config.width as f32,
            self.config.height as f32,
            |glyph| self.font_atlas.quad_for(glyph),
        );
        upload_vertex_data(
            &self.gpu.device,
            &self.gpu.queue,
            &mut self.shape_vertex_buffer,
            &mut self.shape_vertex_capacity,
            "suzaku-panel-shape-vertices",
            bytemuck::cast_slice(&vertices.shapes),
        );
        upload_vertex_data(
            &self.gpu.device,
            &self.gpu.queue,
            &mut self.text_vertex_buffer,
            &mut self.text_vertex_capacity,
            "suzaku-panel-text-vertices",
            bytemuck::cast_slice(&vertices.text),
        );

        let output = match self.surface.get_current_texture() {
            Ok(output) => output,
            Err(error) => {
                if let Some(view) = self.assistant_view.as_mut() {
                    view.invalidate();
                }
                self.assistant_strip_invalidate();
                return Err(error);
            }
        };
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let background = match (self.chrome.active_theme(), snapshot.degraded) {
            (
                preset @ (suzaku_map::ime::gpu::ThemePreset::Suzaku
                | suzaku_map::ime::gpu::ThemePreset::Baihu
                | suzaku_map::ime::gpu::ThemePreset::Qinglong
                | suzaku_map::ime::gpu::ThemePreset::Xuanwu),
                _,
            ) => {
                let [r, g, b, a] = preset.page_background();
                wgpu::Color {
                    r: r as f64,
                    g: g as f64,
                    b: b as f64,
                    a: a as f64,
                }
            }
            (suzaku_map::ime::gpu::ThemePreset::Daylight, true) => wgpu::Color {
                r: 0.68,
                g: 0.75,
                b: 0.85,
                a: 1.0,
            },
            (suzaku_map::ime::gpu::ThemePreset::Daylight, false) => wgpu::Color {
                r: 0.74,
                g: 0.80,
                b: 0.89,
                a: 1.0,
            },
            (suzaku_map::ime::gpu::ThemePreset::Solarized, true) => wgpu::Color {
                r: 0.80,
                g: 0.74,
                b: 0.63,
                a: 1.0,
            },
            (suzaku_map::ime::gpu::ThemePreset::Solarized, false) => wgpu::Color {
                r: 0.86,
                g: 0.80,
                b: 0.67,
                a: 1.0,
            },
            (suzaku_map::ime::gpu::ThemePreset::DeviceDark, true) => wgpu::Color {
                r: 0.12,
                g: 0.15,
                b: 0.20,
                a: 1.0,
            },
            (suzaku_map::ime::gpu::ThemePreset::DeviceDark, false) => wgpu::Color {
                r: 0.15,
                g: 0.18,
                b: 0.24,
                a: 1.0,
            },
            (suzaku_map::ime::gpu::ThemePreset::HighContrast, true) => wgpu::Color {
                r: 0.03,
                g: 0.04,
                b: 0.07,
                a: 1.0,
            },
            (suzaku_map::ime::gpu::ThemePreset::HighContrast, false) => wgpu::Color {
                r: 0.04,
                g: 0.05,
                b: 0.08,
                a: 1.0,
            },
        };

        let background = crate::render::surface_clear_color(
            self.config.alpha_mode,
            self.chrome.hide_system_titlebar
                || (self.kind == PanelWindowKind::Main && self.chrome.compact_mode),
            background,
        );

        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("suzaku-panel-encoder"),
            });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("suzaku-panel-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(background),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });

            // Paint each surface with its own text before advancing to the next overlay.
            // Painting all surfaces first lets underlying labels bleed through tooltip cards.
            for layer in &vertices.layers {
                if !layer.shapes.is_empty() {
                    pass.set_pipeline(&self.gpu.shape_pipeline);
                    pass.set_vertex_buffer(0, self.shape_vertex_buffer.slice(..));
                    pass.draw(layer.shapes.clone(), 0..1);
                }
                if !layer.text.is_empty() {
                    pass.set_pipeline(&self.gpu.text_pipeline);
                    pass.set_bind_group(0, &self.font_atlas.bind_group, &[]);
                    pass.set_vertex_buffer(0, self.text_vertex_buffer.slice(..));
                    pass.draw(layer.text.clone(), 0..1);
                }
            }
        }

        self.gpu.queue.submit([encoder.finish()]);
        output.present();
        #[cfg(target_os = "linux")]
        let presented = latency::now();
        self.interaction.presented_numbered_slots =
            if self.chrome.input_modes_expanded || scene.candidate_viewport.is_some() {
                0
            } else {
                scene.hit_targets.len()
            };
        self.retain_presented_previews(&scene);
        if let Some(view) = self.report_view.as_mut() {
            view.presented();
        }
        if let Some(view) = self.assistant_view.as_mut() {
            view.presented();
            self.sync_text_input_permission();
        }
        self.assistant_strip_presented();
        self.note_native_frame_presented(&scene);
        // Read-only QA observation belongs in explicitly enabled private fixture logs,
        // never in public window-manager metadata. Ordinary surface diagnostics omit text.
        let synthetic_qa = std::env::var("SUZAKU_APP_QA").as_deref() == Ok("1")
            && std::env::var("SUZAKU_PANEL_TEST_FRAME_LOG").as_deref() == Ok("1");
        if synthetic_qa || std::env::var_os("SUZAKU_PANEL_SURFACE_DIAGNOSTICS").is_some() {
            let mut frame = serde_json::json!({
                "window": format!("{:?}", self.kind),
                "runtime_font": self.font_atlas.uses_runtime_font,
                "font": self.font_atlas.status_label(),
            });
            if synthetic_qa {
                frame["draft"] = scene.draft_text.clone().into();
                frame["seed"] = self.chrome.seed_text.clone().into();
                // Four local cards can be visible before the model replies.
                frame["panel_prediction"] = format!("{:?}", self.engine.prediction_status()).into();
                frame["editor_focused"] = (self.is_focused && self.chrome.input_focused).into();
                // Static UI status only. Never log assistant text, arguments or results.
                if self.assistant_control.enabled {
                    frame["assistant_status"] = self.assistant_control.status.into();
                }
                if self.assistant_view.is_some() {
                    frame["assistant_editor"] =
                        (self.is_focused && self.assistant_editor_focused()).into();
                }
                frame["layout_mode"] = self.chrome.effective_panel_layout().id().into();
                frame["layout_preference"] = self.chrome.panel_layout_mode.id().into();
                frame["detected_layout_mode"] = self.chrome.detected_panel_layout.id().into();
                frame["input_expanded"] = self.chrome.input_modes_expanded.into();
                frame["controls"] =
                    serde_json::json!(scene.interactive_targets.iter().map(|target| {
                    serde_json::json!({"kind": format!("{:?}", target.kind), "rect": target.rect})
                }).collect::<Vec<_>>());
                frame["position"] =
                    serde_json::json!(self.window.outer_position().ok().map(|p| [p.x, p.y]));
                let size = self.window.inner_size();
                frame["size"] = serde_json::json!([size.width, size.height]);
                // Private no-WM fixtures must not click a transitional frame
                // whose follow-caret fit will resize it in about_to_wait.
                // This is QA readiness, not a production compositor policy.
                let fitted = if self.kind == PanelWindowKind::Settings {
                    scene
                        .settings_scroll_metadata
                        .is_some_and(|metadata| self.size == self.fitted_settings_size(metadata))
                } else {
                    self.chrome.compact_mode
                        || self.bottom_layout_enabled()
                        || self.size == self.fitted_size_for_width(self.size.width)
                };
                frame["viewport_settled"] = (fitted
                    && self.pointer_geometry_is_current()
                    && !self.window_resize_state.awaiting_size(size, Instant::now()))
                .into();
                frame["native_revision"] =
                    serde_json::json!(self.native.frame.as_ref().map(|f| f.revision));
                frame["native_context"] =
                    serde_json::json!(self.native.frame.as_ref().map(|f| f.context));
                frame["native_cursor"] =
                    serde_json::json!(self.native.frame.as_ref().and_then(|f| f.cursor).map(
                        |cursor| {
                            serde_json::json!({"x": cursor.x, "y": cursor.y,
                            "width": cursor.width, "height": cursor.height})
                        }
                    ));
                frame["native_page"] = serde_json::Value::Null;
                if self.native.showing
                    && let (Some(page), Some(native)) =
                        (self.chrome.native_candidate_page, &self.native.frame)
                {
                    let rect_for = |kind| {
                        scene
                            .interactive_targets
                            .iter()
                            .find(|target| target.kind == kind)
                            .map(|target| target.rect)
                    };
                    let candidates: Vec<_> = scene
                        .interactive_targets
                        .iter()
                        .filter_map(|target| {
                            let InteractionKind::Candidate(index) = target.kind else {
                                return None;
                            };
                            native.candidates.get(index).map(|candidate| serde_json::json!({
                            "index": index,
                            "number": scene.candidate_viewport.is_none().then_some(
                                index % suzaku_map::ime::gpu::NativeCandidatePage::SIZE + 1),
                            "text": candidate.text,
                            "rect": target.rect,
                        }))
                        })
                        .collect();
                    frame["native_page"] = serde_json::json!({
                        "start": page.start, "total": page.total, "selected": native.selected,
                        "busy": page.busy, "candidates": candidates,
                        "expand": rect_for(InteractionKind::ToggleNativeCandidateList),
                        "viewport": scene.candidate_viewport.map(|view| serde_json::json!({
                            "rect": view.rect, "offset": view.offset_rows, "max": view.max_rows,
                        })),
                        "previous": rect_for(InteractionKind::NativeCandidatePage(false)),
                        "next": rect_for(InteractionKind::NativeCandidatePage(true)),
                    });
                }
            }
            let frame = frame.to_string();
            if self.last_frame_diagnostic.as_ref() != Some(&frame) {
                // Emit times only for the same distinct frames as the fixture.
                // A changing timestamp in the JSON would defeat deduplication.
                #[cfg(target_os = "linux")]
                if synthetic_qa
                    && self.native.showing
                    && self.chrome.native_candidate_page.is_some()
                    && let Some(native) = self.native.frame.as_ref()
                {
                    latency::frame("render", render_started, native);
                    latency::frame("present", presented, native);
                }
                eprintln!("Suzaku frame: {frame}");
                self.last_frame_diagnostic = Some(frame);
            }
        }
        self.presented_pointer_scene = Some(PresentedPointerScene {
            size: self.size,
            scale_factor: self.window.scale_factor(),
            window_scale: self.window_scale,
            targets: scene.interactive_targets.clone(),
            candidate_viewport: scene.candidate_viewport,
        });
        self.last_scene = Some(scene);
        Ok(())
    }

    /// A second tap confirms only a currently scrolling item. A resize can
    /// reveal its whole text or clip away its hit area without changing any
    /// candidates. Only a presented frame can retire the previous preview.
    fn retain_presented_previews(&mut self, scene: &RenderScene) {
        fn retain<T: Copy + PartialEq>(
            slot: &mut Option<T>,
            started: &mut Option<Instant>,
            truncated: &[T],
            visible: impl FnOnce(T) -> bool,
        ) {
            if slot.is_some_and(|key| !truncated.contains(&key) || !visible(key)) {
                *slot = None;
                *started = None;
            }
        }
        let visible = |kind| {
            scene
                .interactive_targets
                .iter()
                .any(|target| target.kind == kind)
        };
        let gesture = &mut self.interaction;
        retain(
            &mut gesture.sentence_candidate_scroll_index,
            &mut gesture.sentence_candidate_scroll_started_at,
            &scene.sentence_candidate_truncated,
            |i| visible(InteractionKind::Candidate(i)),
        );
        retain(
            &mut gesture.next_token_candidate_scroll_index,
            &mut gesture.next_token_candidate_scroll_started_at,
            &scene.next_token_candidate_truncated,
            |i| visible(InteractionKind::SelectNextToken(i)),
        );
        retain(
            &mut gesture.handwriting_candidate_scroll_index,
            &mut gesture.handwriting_candidate_scroll_started_at,
            &scene.handwriting_candidate_truncated,
            |i| visible(InteractionKind::UseHandwritingCandidate(i)),
        );
        retain(
            &mut gesture.settings_option_text_scroll_target,
            &mut gesture.settings_option_text_scroll_started_at,
            &scene.settings_option_truncated,
            visible,
        );
    }

    /// Queue occupancy changes candidate eligibility, not window geometry.
    /// Retire old candidate grants without ending an unrelated ink stroke or
    /// drag, clearing scroll state, or invoking handwriting recognition.
    pub(super) fn invalidate_native_candidate_interactivity(&mut self) {
        self.last_scene = None;
        self.presented_pointer_scene = None;
        self.assistant_strip_invalidate();
        if matches!(
            self.interaction.pressed_interaction,
            Some(
                InteractionKind::Candidate(_)
                    | InteractionKind::NativeCandidatePage(_)
                    | InteractionKind::ToggleNativeCandidateList
                    | InteractionKind::NativeCandidateSurface
            )
        ) {
            self.clear_pressed_interaction();
            self.interaction.touch_tap_pending = false;
            self.interaction.touch_start_position = None;
        }
    }

    pub(super) fn invalidate_pointer_scene(&mut self) {
        self.last_scene = None;
        self.presented_pointer_scene = None;
        if let Some(view) = self.report_view.as_mut() {
            view.invalidate();
        }
        if let Some(view) = self.assistant_view.as_mut() {
            view.invalidate();
        }
        self.assistant_strip_invalidate();
        // A geometry acknowledgement must not terminate a drag that owns it.
        // Ordinary clicks, including touches, cannot survive a changed viewport.
        if !self.interaction.panel_dragging
            && !self.interaction.scale_dragging
            && !self.interaction.settings_scroll_dragging
        {
            self.finish_handwriting_stroke();
            self.clear_pressed_interaction();
            self.interaction.touch_tap_pending = false;
            self.interaction.touch_start_position = None;
        }
    }

    fn pointer_geometry_is_current(&self) -> bool {
        self.size.width > 0
            && self.size.height > 0
            && self.config.width == self.size.width
            && self.config.height == self.size.height
            && self.window.inner_size() == self.size
    }

    fn stable_presented_keyboard_target(
        &mut self,
        x: f32,
        y: f32,
    ) -> Option<suzaku_map::ime::gpu::InteractiveTarget> {
        let presented = self.presented_pointer_scene.as_ref()?;
        if presented.size != self.size
            || presented.scale_factor != self.window.scale_factor()
            || presented.window_scale != self.window_scale
        {
            return None;
        }
        let target = presented
            .targets
            .iter()
            .rev()
            .find(|target| point_in_rect(x, y, target.rect))
            .copied()?;
        if !matches!(target.kind, InteractionKind::VirtualKeyboardKey(_)) {
            return None;
        }
        // A draft update can dirty the scene between rapid taps. Keep a key
        // usable only if its already-visible meaning and rectangle are unchanged;
        // never turn a measurement of a new layout into a new clickable target.
        (self.current_scene().hit_interactive_target(x, y) == Some(target)).then_some(target)
    }

    fn interaction_target_at(
        &mut self,
        x: f32,
        y: f32,
    ) -> (Option<InteractionKind>, Option<[f32; 4]>) {
        if !self.pointer_geometry_is_current() {
            return (None, None);
        }
        let read_target = |scene: &RenderScene| {
            let target = scene.hit_interactive_target(x, y);
            (
                target.map(|target| target.kind),
                target.map(|target| target.rect),
            )
        };
        if let Some(scene) = self.last_scene.as_ref() {
            read_target(scene)
        } else {
            let target = self.stable_presented_keyboard_target(x, y);
            (
                target.map(|target| target.kind),
                target.map(|target| target.rect),
            )
        }
    }

    pub(super) fn hit_interaction_at(&mut self, x: f32, y: f32) -> Option<InteractionKind> {
        self.interaction_target_at(x, y).0
    }

    fn selectable_interaction_at(&mut self, x: f32, y: f32) -> Option<(InteractionKind, bool)> {
        if !self.pointer_geometry_is_current() {
            return None;
        }
        let read_interaction = |scene: &RenderScene| {
            let kind = scene.hit_interaction(x, y)?;
            let is_truncated = match kind {
                InteractionKind::SelectNextToken(index) => {
                    scene.next_token_candidate_truncated.contains(&index)
                }
                InteractionKind::UseHandwritingCandidate(index) => {
                    scene.handwriting_candidate_truncated.contains(&index)
                }
                InteractionKind::Candidate(index) => {
                    scene.sentence_candidate_truncated.contains(&index)
                }
                _ => scene.settings_option_truncated.contains(&kind),
            };
            Some((kind, is_truncated))
        };
        if let Some(scene) = self.last_scene.as_ref() {
            read_interaction(scene)
        } else {
            self.stable_presented_keyboard_target(x, y)
                .map(|target| (target.kind, false))
        }
    }

    pub(super) fn interaction_rect(&mut self, kind: InteractionKind) -> Option<[f32; 4]> {
        if let Some(scene) = self.last_scene.as_ref() {
            return scene
                .interactive_targets
                .iter()
                .find(|target| target.kind == kind)
                .map(|target| target.rect);
        }
        self.current_scene()
            .interactive_targets
            .iter()
            .find(|target| target.kind == kind)
            .map(|target| target.rect)
    }

    pub(super) fn select_at_cursor(&mut self) {
        let Some((x, y)) = self.cursor_position else {
            return;
        };

        if let Some((kind, interaction_is_truncated)) = self
            .selectable_interaction_at(x, y)
            .or_else(|| self.stable_held_completion_at(x, y))
        {
            self.chrome.settings_keyboard_focus = None;
            if !matches!(
                kind,
                InteractionKind::SettingsSearchInput
                    | InteractionKind::SettingsSearchClear
                    | InteractionKind::SettingsScrollTrack
                    | InteractionKind::SettingsScrollHandle
            ) {
                self.chrome.settings_search_focused = false;
            }
            self.activate_interaction(kind, interaction_is_truncated);
        }
    }

    /// Shared by pointer and keyboard activation, including persistence/host acknowledgements.
    pub(super) fn activate_interaction(
        &mut self,
        kind: InteractionKind,
        interaction_is_truncated: bool,
    ) {
        // Leaving the recording control must not leave an invisible key capture active.
        if !matches!(
            kind,
            InteractionKind::RecordShortcut(_)
                | InteractionKind::ClearShortcutBinding(_)
                | InteractionKind::ResetCustomShortcuts
                | InteractionKind::SetShortcutProfile(_)
                | InteractionKind::SettingsScrollTrack
                | InteractionKind::SettingsScrollHandle
                | InteractionKind::DragWindow
        ) {
            self.chrome.cancel_shortcut_recording();
        }
        match kind {
            InteractionKind::ToggleNativeCandidateList => self.toggle_native_candidate_list(),
            InteractionKind::NativeCandidatePage(forward) => {
                self.change_native_candidate_page(forward)
            }
            InteractionKind::SeedInput => {
                self.begin_text_editing();
            }
            InteractionKind::DragWindow | InteractionKind::NativeCandidateSurface => {}
            InteractionKind::ClosePanel => {
                self.text_input.clear_shortcut_hold();
                self.finish_text_editing();
                self.cancel_primary_interaction();
                self.close_requested = true;
                self.window.set_visible(false);
            }
            InteractionKind::ToggleCompactMode => {
                self.apply_compact_mode(!self.chrome.compact_mode);
            }
            // The scene and setters use the live scale. Appearance chrome may lag
            // a mouse/wheel/keyboard zoom; do not gate clicks on that stale value.
            InteractionKind::DecreaseWindowScale => self.adjust_window_scale(-1),
            InteractionKind::DragWindowScale => {}
            InteractionKind::IncreaseWindowScale => self.adjust_window_scale(1),
            InteractionKind::ResetWindowScale => self.reset_window_scale(),
            InteractionKind::InputModesToggle => {
                self.last_scene = None;
                if self.chrome.input_modes_expanded {
                    self.chrome.input_modes_expanded = false;
                    // Folding must not reclaim digits after Esc or Down put
                    // the user in candidate view. Preserve an active editor.
                    if self.chrome.active_input_mode == InputMode::VirtualKeyboard
                        && (self.chrome.seed_text.is_empty() || self.native.showing)
                    {
                        self.chrome.focus_input();
                    }
                } else {
                    self.chrome.blur_input();
                    self.chrome.input_modes_expanded = true;
                }
            }
            InteractionKind::InputModeButton(mode) => {
                self.last_scene = None;
                self.stop_voice_capture_if_leaving(mode);
                if mode != InputMode::Translation {
                    self.cancel_translation();
                }
                if self.chrome.input_modes_expanded && self.chrome.active_input_mode == mode {
                    if mode == InputMode::Dictation
                        && self.chrome.voice_state == VoiceCaptureState::Listening
                    {
                        self.stop_voice_capture();
                    }
                    self.chrome.input_modes_expanded = false;
                    self.chrome.focus_input();
                } else if mode == InputMode::Dictation {
                    self.chrome.input_modes_expanded = true;
                    self.enter_voice_mode();
                } else if mode == InputMode::VirtualKeyboard || mode == InputMode::Translation {
                    self.chrome.active_input_mode = mode;
                    self.chrome.input_modes_expanded = true;
                    self.chrome.focus_input();
                } else {
                    self.chrome.blur_input();
                    self.chrome.active_input_mode = mode;
                    self.chrome.input_modes_expanded = true;
                }
            }
            InteractionKind::SetTranslationSource(source) => {
                if self.chrome.translation.source != source {
                    self.cancel_translation();
                    self.chrome.translation.source = source;
                }
            }
            InteractionKind::SetTranslationTarget(target) => {
                if self.chrome.translation.target != target {
                    self.cancel_translation();
                    self.chrome.translation.target = target;
                }
            }
            InteractionKind::TranslateText => self.start_translation(),
            InteractionKind::CancelTranslation => self.cancel_translation(),
            InteractionKind::ApplyTranslation => self.apply_translation(),
            InteractionKind::TranslationPage(page) => self.chrome.translation.page = page.min(2000),
            InteractionKind::RetrySaveSettings => {
                if self.kind == PanelWindowKind::Settings {
                    self.settings_save_requested = true;
                } else {
                    self.persist_display_settings();
                }
            }
            InteractionKind::OpenAssistant => {
                self.assistant_control.open_requested = self.kind == PanelWindowKind::Main;
            }
            InteractionKind::OpenQuickStart => {
                self.intro.requested = self.show_quick_start();
            }
            InteractionKind::SettingsToggle => {
                self.chrome.settings_open = !self.chrome.settings_open;
                if self.kind == PanelWindowKind::Main {
                    self.settings_window_request = Some(self.chrome.settings_open);
                }
                if !self.chrome.settings_open {
                    self.text_input.clear_shortcut_hold();
                }
                if self.chrome.settings_open {
                    self.chrome.settings_scroll_offset = 0.0;
                }
            }
            InteractionKind::SetSettingsCategory(category) => {
                self.chrome.settings_category = category;
                self.clear_settings_search_text();
                self.chrome.settings_search_focused = false;
                self.chrome.settings_scroll_offset = 0.0;
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
            }
            InteractionKind::SettingsSearchInput => {
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.chrome.settings_search_focused = true;
            }
            InteractionKind::SettingsSearchClear => {
                self.clear_settings_search_text();
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.chrome.settings_search_focused = true;
                self.chrome.settings_scroll_offset = 0.0;
            }
            InteractionKind::ToggleSettingsSection(index) => {
                if index >= self.chrome.settings_collapsed_sections.len() {
                    self.chrome
                        .settings_collapsed_sections
                        .resize(index + 1, false);
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.chrome.settings_collapsed_sections[index] =
                    !self.chrome.settings_collapsed_sections[index];
            }
            InteractionKind::SettingsScrollTrack => {
                let Some((_, cursor_y)) = self.cursor_position else {
                    return;
                };
                let Some(track_rect) = self.interaction.settings_scroll_track_rect else {
                    return;
                };
                let Some(handle_rect) = self.interaction.settings_scroll_handle_rect else {
                    return;
                };
                if self.interaction.settings_scroll_drag_range <= 0.0
                    || self.interaction.settings_scroll_max_offset <= 0.0
                {
                    let step = (self.interaction.settings_scroll_visible_height * 0.88).max(20.0);
                    if cursor_y < handle_rect[1] {
                        self.adjust_settings_scroll(-step);
                    } else if cursor_y > handle_rect[1] + handle_rect[3] {
                        self.adjust_settings_scroll(step);
                    }
                    return;
                }

                let click_ratio = ((cursor_y - track_rect[1] - handle_rect[3] * 0.5)
                    / self.interaction.settings_scroll_drag_range)
                    .clamp(0.0, 1.0);
                let target = click_ratio * self.interaction.settings_scroll_max_offset;
                self.set_settings_scroll_offset(target);
            }
            InteractionKind::SettingsScrollHandle => {
                // Handle dragging is processed while the pointer is held.
            }
            InteractionKind::SetTextScale(scale) => {
                let action = InteractionKind::SetTextScale(scale);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.text_scale = scale;
                self.persist_display_settings();
            }
            InteractionKind::SetCandidateDensity(density) => {
                let action = InteractionKind::SetCandidateDensity(density);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.candidate_density = density;
                self.persist_display_settings();
            }
            InteractionKind::SetUiLanguage(language) => {
                self.chrome.ui_language = language;
                self.chrome.settings_search_query.clear();
                self.chrome.settings_scroll_offset = 0.0;
                self.interaction.tooltip.clear();
                self.persist_display_settings();
            }
            InteractionKind::SetHideSystemTitlebar(hide) => {
                let action = InteractionKind::SetHideSystemTitlebar(hide);
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.chrome.hide_system_titlebar = hide;
                self.apply_window_decorations();
                self.persist_display_settings();
            }
            InteractionKind::SetPanelLayoutMode(mode) => {
                let action = InteractionKind::SetPanelLayoutMode(mode);
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                let previous = self.chrome.effective_panel_layout();
                self.chrome.panel_layout_mode = mode;
                self.apply_panel_layout_change(previous);
                self.persist_display_settings();
            }
            InteractionKind::SetPreviewStyle(style) => {
                let action = InteractionKind::SetPreviewStyle(style);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.preview_style = style;
                self.persist_display_settings();
            }
            InteractionKind::SetFontFace(font_face) => {
                let action = InteractionKind::SetFontFace(font_face);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.font_face = font_face;
                self.rebuild_font_atlas();
                self.persist_display_settings();
            }
            InteractionKind::SetTextSpacing(spacing) => {
                let action = InteractionKind::SetTextSpacing(spacing);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.text_spacing = spacing;
                self.persist_display_settings();
            }
            InteractionKind::SetTextSmoothing(smoothing) => {
                let action = InteractionKind::SetTextSmoothing(smoothing);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.text_smoothing = smoothing;
                self.rebuild_font_atlas();
                self.persist_display_settings();
            }
            action @ (InteractionKind::SetThemePreset(_)
            | InteractionKind::SetLightTheme(_)
            | InteractionKind::SetDarkTheme(_)
            | InteractionKind::FollowSystemTheme(_)) => {
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                match action {
                    InteractionKind::FollowSystemTheme(enabled) => {
                        self.chrome.system_themes.follow = enabled
                    }
                    InteractionKind::SetLightTheme(theme) if self.chrome.system_themes.follow => {
                        self.chrome.system_themes.light = theme
                    }
                    InteractionKind::SetDarkTheme(theme) if self.chrome.system_themes.follow => {
                        self.chrome.system_themes.dark = theme
                    }
                    InteractionKind::SetThemePreset(theme) if !self.chrome.system_themes.follow => {
                        self.chrome.theme_preset = theme
                    }
                    // A queued click from a picker closed by the mode change.
                    _ => return,
                }
                if !self.chrome.system_themes.follow
                    && self.chrome.theme_preset == suzaku_map::ime::gpu::ThemePreset::HighContrast
                    && self.chrome.text_smoothing != suzaku_map::ime::gpu::TextSmoothing::Sharp
                {
                    self.chrome.text_smoothing = suzaku_map::ime::gpu::TextSmoothing::Sharp;
                    self.rebuild_font_atlas();
                }
                self.persist_display_settings();
            }
            InteractionKind::ShortcutReference(_) => {}
            InteractionKind::SetShortcutProfile(profile) => {
                self.chrome.change_shortcut_profile(profile);
                // Saved through the acknowledged native patch, not appearance preferences.
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
            }
            InteractionKind::RecordShortcut(action) => {
                if self.kind == PanelWindowKind::Settings && self.is_focused {
                    if self.text_input.composing() {
                        self.chrome.cancel_shortcut_recording();
                        self.chrome.shortcut_recording_error =
                            "Finish composing text before recording a shortcut.".into();
                    } else {
                        self.chrome.toggle_shortcut_recording(action);
                        self.last_scene = None;
                        self.reveal_settings_focus();
                        self.sync_text_input_state();
                    }
                }
            }
            InteractionKind::ClearShortcutBinding(action) => {
                self.chrome.clear_shortcut_binding(action);
            }
            InteractionKind::ResetCustomShortcuts => self.chrome.reset_custom_shortcuts(),
            InteractionKind::SetLlmEnabled(enabled) => {
                let action = InteractionKind::SetLlmEnabled(enabled);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.llm_enabled = enabled;
                self.chrome.prediction_edit_generation[0] =
                    self.chrome.prediction_edit_generation[0].wrapping_add(1);
                self.reconfigure_model_provider();
                self.persist_display_settings();
            }
            InteractionKind::SetPointerTapSlopTenths(value) => {
                let action = InteractionKind::SetPointerTapSlopTenths(value);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.pointer_tap_slop_tenths = value;
                normalize_pointer_stability_settings(&mut self.chrome);
                self.persist_display_settings();
            }
            InteractionKind::SetPointerTapMaxMs(value) => {
                let action = InteractionKind::SetPointerTapMaxMs(value);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.pointer_tap_max_ms = value;
                normalize_pointer_stability_settings(&mut self.chrome);
                self.persist_display_settings();
            }
            InteractionKind::SetPointerTargetSlopTenths(value) => {
                let action = InteractionKind::SetPointerTargetSlopTenths(value);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.pointer_target_slop_tenths = value;
                normalize_pointer_stability_settings(&mut self.chrome);
                self.persist_display_settings();
            }
            InteractionKind::SetVoiceAutoInsert(enabled) => {
                let action = InteractionKind::SetVoiceAutoInsert(enabled);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.voice_auto_insert = enabled;
                self.persist_display_settings();
            }
            InteractionKind::OpenModelSetup => {
                if self.kind == PanelWindowKind::Settings {
                    self.begin_report_details(
                        crate::report_view::ReportSnapshot::ModelSetup(
                            suzaku_map::ui::model_setup::ModelSetupGuide::current(),
                        ),
                        true,
                    );
                }
            }
            InteractionKind::SetLlmModel(model) => {
                let action = InteractionKind::SetLlmModel(model);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.llm_model = model;
                self.reconfigure_model_provider();
                self.persist_display_settings();
            }
            InteractionKind::SetCompletionMode(mode) => {
                if self.is_repeating_interaction(kind) {
                    return;
                }
                self.note_interaction_action(kind);
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.chrome.request_completion_mode(mode);
                self.last_scene = None;
                self.window.request_redraw();
            }
            InteractionKind::SetLlmTemperature(temp) => {
                let action = InteractionKind::SetLlmTemperature(temp);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.settings_option_text_scroll_target
                    == Some(action)
                    && self
                        .interaction
                        .settings_option_text_scroll_started_at
                        .is_some();
                if is_truncated && !is_scrolling {
                    self.interaction.settings_option_text_scroll_target = Some(action);
                    self.interaction.settings_option_text_scroll_started_at = Some(Instant::now());
                    return;
                }
                self.interaction.settings_option_text_scroll_target = None;
                self.interaction.settings_option_text_scroll_started_at = None;
                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.chrome.llm_temperature = temp;
                self.chrome.prediction_edit_generation[1] =
                    self.chrome.prediction_edit_generation[1].wrapping_add(1);
                self.reconfigure_model_provider();
                self.persist_display_settings();
            }
            InteractionKind::SelectNextToken(index) => {
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.next_token_candidate_scroll_index
                    == Some(index)
                    && self
                        .interaction
                        .next_token_candidate_scroll_started_at
                        .is_some();

                if is_truncated && !is_scrolling {
                    self.interaction.next_token_candidate_scroll_index = Some(index);
                    self.interaction.next_token_candidate_scroll_started_at = Some(Instant::now());
                    return;
                }

                self.clear_sentence_candidate_scroll();
                // The release handler consumes this gesture once. Do not
                // debounce by slot: its next word can change after this edit.
                self.select_next_token(index);
            }
            InteractionKind::RewindNextToken => {
                self.rewind_next_token();
            }
            InteractionKind::ToggleVoiceCapture => {
                if matches!(
                    self.chrome.voice_permission,
                    VoicePermissionState::Denied | VoicePermissionState::Error
                ) {
                    return;
                }
                if self.chrome.voice_state == VoiceCaptureState::Listening {
                    self.stop_voice_capture();
                } else {
                    self.start_voice_capture();
                }
            }
            InteractionKind::OpenVoiceSettings => {
                let _ = open_voice_permission_settings();
            }
            InteractionKind::RefreshVoicePermissions => {
                self.refresh_voice_permission_state();
            }
            InteractionKind::CycleVoiceSample => self.advance_voice_sample(),
            InteractionKind::InsertVoiceTranscript => {
                if !self.chrome.voice_transcript.is_empty()
                    && self.chrome.voice_state != VoiceCaptureState::Listening
                {
                    self.insert_voice_transcript();
                }
            }
            InteractionKind::ClearVoiceTranscript => {
                if self.chrome.voice_transcript.is_empty() {
                    return;
                }
                self.stop_voice_capture();
                self.clear_voice_transcript();
            }
            InteractionKind::HandwritingCanvas => {}
            InteractionKind::UndoHandwritingStroke => {
                if !self.chrome.handwriting_strokes.is_empty() {
                    self.undo_handwriting_stroke();
                }
            }
            InteractionKind::ClearHandwriting => self.clear_handwriting(),
            InteractionKind::UseHandwritingCandidate(index) => {
                let action = InteractionKind::UseHandwritingCandidate(index);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.handwriting_candidate_scroll_index
                    == Some(index)
                    && self
                        .interaction
                        .handwriting_candidate_scroll_started_at
                        .is_some();

                if is_truncated && !is_scrolling {
                    self.interaction.handwriting_candidate_scroll_index = Some(index);
                    self.interaction.handwriting_candidate_scroll_started_at = Some(Instant::now());
                    return;
                }

                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                self.insert_handwriting_candidate(index);
            }
            InteractionKind::VirtualKeyboardKey(key) => {
                self.chrome.active_input_mode = InputMode::VirtualKeyboard;
                self.chrome.focus_input();
                // A layer switch changes the keys without editing the draft.
                // Reuse only keys whose meaning and bounds still match the
                // presented keyboard until the new layer has been painted.
                let layer = (self.chrome.keyboard_numeric, self.chrome.keyboard_shifted);
                match key {
                    VirtualKeyboardKey::Character(ch) => {
                        let mut text = String::new();
                        text.push(ch);
                        self.handle_text_input(&text);
                        if self.chrome.keyboard_shifted && ch.is_ascii_alphabetic() {
                            self.chrome.keyboard_shifted = false;
                        }
                    }
                    VirtualKeyboardKey::Text(text) => self.handle_text_input(text),
                    VirtualKeyboardKey::Space => self.handle_text_input(" "),
                    VirtualKeyboardKey::Backspace => self.backspace_seed(),
                    VirtualKeyboardKey::Shift => self.chrome.toggle_shift(),
                    VirtualKeyboardKey::ToggleNumeric => self.chrome.use_numeric_keyboard(),
                    VirtualKeyboardKey::ToggleAlphabetic => self.chrome.use_alpha_keyboard(),
                }
                if layer != (self.chrome.keyboard_numeric, self.chrome.keyboard_shifted) {
                    self.last_scene = None;
                }
            }
            InteractionKind::Candidate(index) => {
                let action = InteractionKind::Candidate(index);
                let is_truncated = interaction_is_truncated;
                let is_scrolling = self.interaction.sentence_candidate_scroll_index == Some(index)
                    && self
                        .interaction
                        .sentence_candidate_scroll_started_at
                        .is_some();

                // Numbered native cards are explicit host commits, even when
                // their full payload needs an ellipsis. Only the independent
                // editor uses a first click to start the scrolling preview.
                if !self.native.showing && is_truncated && !is_scrolling {
                    self.interaction.sentence_candidate_scroll_index = Some(index);
                    self.interaction.sentence_candidate_scroll_started_at = Some(Instant::now());
                    return;
                }

                self.clear_sentence_candidate_scroll();
                if self.is_repeating_interaction(action) {
                    return;
                }
                self.note_interaction_action(action);
                let _ = self.commit_sentence_candidate(index);
            }
        }
    }

    pub(super) fn update_hovered_interaction(&mut self) -> bool {
        let previous = self.interaction.hovered_interaction;
        let Some((x, y)) = self.cursor_position else {
            return self.clear_pointer_hover();
        };
        let (kind, rect) = self.interaction_target_at(x, y);
        self.interaction.hovered_interaction = kind;
        let tooltip_changed = if self.tooltip_can_arm() {
            let target = kind
                .zip(rect)
                .filter(|(kind, _)| self.interaction_hint(*kind).is_some())
                .map(|(kind, rect)| suzaku_map::ime::gpu::InteractiveTarget { kind, rect });
            self.interaction.tooltip.track(target, Instant::now())
        } else {
            self.interaction.tooltip.dismiss()
        };
        self.interaction.hovered_interaction != previous || tooltip_changed
    }

    pub(super) fn update_pressed_interaction(&mut self) {
        self.interaction.held_completion = None;
        self.interaction.held_rewind = None;
        let Some((x, y)) = self.cursor_position else {
            self.interaction.pressed_interaction = None;
            self.interaction.press_target_rect = None;
            self.interaction.press_start_cursor = None;
            self.interaction.press_start_instant = None;
            return;
        };
        let (pressed_interaction, press_target_rect) = self.interaction_target_at(x, y);
        self.interaction.pressed_interaction = pressed_interaction;
        self.interaction.press_target_rect = press_target_rect;
        self.interaction.press_start_cursor = Some((x, y));
        self.interaction.press_start_instant = Some(Instant::now());
        if pressed_interaction == Some(InteractionKind::RewindNextToken) {
            self.interaction.held_rewind = Some(HeldRewind {
                revision: self.completion_history.revision(),
                seed: self.chrome.seed_text.clone(),
                language: self.engine.active_language().to_owned(),
            });
        }
        self.interaction.held_completion = match pressed_interaction {
            Some(InteractionKind::SelectNextToken(index)) => self
                .last_scene
                .as_ref()
                .zip(self.next_token_completions.get(index))
                .map(|(scene, edit)| HeldCompletion {
                    edit: edit.clone(),
                    language: self.engine.active_language().to_owned(),
                    truncated: scene.next_token_candidate_truncated.contains(&index),
                }),
            _ => None,
        };
    }

    pub(super) fn begin_primary_press(&mut self, is_touch: bool) {
        // Some native window managers consume the release after a system drag.
        // A fresh press always starts a new gesture, never a stale drag.
        if self.interaction.panel_dragging {
            self.end_panel_drag();
        }
        self.update_pressed_interaction();
        self.begin_candidate_drag();
        if !matches!(
            self.interaction.pressed_interaction,
            Some(
                InteractionKind::Candidate(_)
                    | InteractionKind::SelectNextToken(_)
                    | InteractionKind::UseHandwritingCandidate(_)
            )
        ) {
            self.clear_sentence_candidate_scroll();
        }

        if self.interaction.pressed_interaction == Some(InteractionKind::SettingsScrollHandle) {
            self.interaction.touch_tap_pending = false;
            self.begin_settings_scroll_drag();
            return;
        }

        if self.kind == PanelWindowKind::Main
            && self.chrome.compact_mode
            && self.interaction.pressed_interaction == Some(InteractionKind::ToggleCompactMode)
        {
            self.interaction.touch_tap_pending = false;
            self.begin_panel_drag();
            return;
        }

        if self.interaction.pressed_interaction == Some(InteractionKind::DragWindow) {
            self.interaction.touch_tap_pending = false;
            self.begin_panel_drag();
            return;
        }

        if self.interaction.pressed_interaction == Some(InteractionKind::DragWindowScale) {
            self.interaction.touch_tap_pending = false;
            self.begin_window_scale_drag();
            return;
        }

        if is_touch {
            self.interaction.touch_start_position = self.cursor_position;
            self.interaction.touch_tap_pending =
                self.kind != PanelWindowKind::Main || !self.try_begin_handwriting_stroke();
            return;
        }

        if self.kind == PanelWindowKind::Main {
            let _ = self.try_begin_handwriting_stroke();
        }
    }

    pub(super) fn update_touch_move_stability(&mut self) {
        if self.track_candidate_drag(false) {
            self.interaction.touch_tap_pending = false;
            return;
        }
        if self.interaction.handwriting_dragging {
            self.extend_handwriting_stroke();
            return;
        }
        if self.interaction.settings_scroll_dragging {
            if let Some((_, y)) = self.cursor_position {
                self.update_settings_scroll_drag(y);
            }
            return;
        }
        if self.interaction.panel_dragging {
            if let Some((x, y)) = self.cursor_position {
                self.update_panel_drag_motion(x, y);
            }
            return;
        }
        if self.interaction.scale_dragging {
            if let Some((x, _)) = self.cursor_position {
                self.update_window_scale_drag(x);
            }
            return;
        }

        if let (Some((start_x, start_y)), Some((x, y))) =
            (self.interaction.touch_start_position, self.cursor_position)
        {
            let tap_slop = self.effective_tap_slop_tenths() / 10.0;
            if (x - start_x).abs() > tap_slop || (y - start_y).abs() > tap_slop {
                self.interaction.touch_tap_pending = false;
            }
        }
    }

    pub(super) fn complete_primary_release(&mut self, is_touch: bool) {
        let pressed_interaction = self.interaction.pressed_interaction;
        let selected_from_pressed = !self.track_candidate_drag(true)
            && self
                .interaction
                .pressed_interaction
                .is_some_and(|target| self.press_target_is_stable(target));

        if self.interaction.panel_dragging
            && pressed_interaction != Some(InteractionKind::ToggleCompactMode)
        {
            self.end_panel_drag();
        } else if self.kind == PanelWindowKind::Main && self.chrome.compact_mode {
            if self.interaction.pressed_interaction == Some(InteractionKind::ToggleCompactMode) {
                if !self.end_panel_drag() && selected_from_pressed {
                    self.select_at_cursor();
                }
            } else if selected_from_pressed {
                self.select_at_cursor();
            }
        } else if self.interaction.panel_dragging {
            self.end_panel_drag();
        } else if self.interaction.settings_scroll_dragging {
            self.end_settings_scroll_drag();
        } else if self.interaction.scale_dragging {
            self.end_window_scale_drag();
        } else if is_touch {
            if self.interaction.handwriting_dragging {
                self.finish_handwriting_stroke();
            } else if self.interaction.touch_tap_pending && selected_from_pressed {
                self.select_at_cursor();
            }
        } else if selected_from_pressed
            && (self.kind != PanelWindowKind::Main || !self.interaction.handwriting_dragging)
        {
            self.select_at_cursor();
            self.finish_handwriting_stroke();
        } else {
            self.finish_handwriting_stroke();
        }

        if is_touch {
            self.interaction.touch_tap_pending = false;
            self.interaction.touch_start_position = None;
        }
        if !matches!(
            pressed_interaction,
            Some(
                InteractionKind::Candidate(_)
                    | InteractionKind::SelectNextToken(_)
                    | InteractionKind::UseHandwritingCandidate(_)
            )
        ) || !selected_from_pressed
        {
            self.clear_sentence_candidate_scroll();
        }
        self.clear_pressed_interaction();
    }

    pub(super) fn cancel_primary_interaction(&mut self) {
        self.interaction.touch_owner = None;
        self.finish_handwriting_stroke();
        if self.interaction.settings_scroll_dragging {
            self.end_settings_scroll_drag();
        }
        if self.interaction.panel_dragging {
            self.interaction.panel_dragging = false;
            self.interaction.panel_drag_moved = false;
            self.interaction.panel_drag_start_cursor = None;
            self.interaction.panel_drag_start_window_pos = None;
            self.interaction.panel_drag_start_instant = None;
            self.update_compact_hover();
        }
        if self.interaction.scale_dragging {
            self.end_window_scale_drag();
        }
        self.clear_sentence_candidate_scroll();
        self.clear_pressed_interaction();
        self.interaction.touch_tap_pending = false;
        self.interaction.touch_start_position = None;
    }

    pub(super) fn press_target_is_stable(&mut self, expected: InteractionKind) -> bool {
        if self.interaction.pressed_interaction != Some(expected) {
            return false;
        }
        // Validate even after a repaint: identical Back geometry is not
        // permission to undo a different edit or an undo/reapply roundtrip.
        if expected == InteractionKind::RewindNextToken
            && (self.native.showing
                || self.interaction.held_rewind.as_ref().is_none_or(|held| {
                    held.revision != self.completion_history.revision()
                        || held.seed != self.chrome.seed_text
                        || held.language != self.engine.active_language()
                }))
        {
            return false;
        }
        let Some((start_x, start_y)) = self.interaction.press_start_cursor else {
            return false;
        };
        let Some(started_at) = self.interaction.press_start_instant else {
            return false;
        };
        let tap_max_ms = Duration::from_millis(self.effective_tap_max_ms());
        if started_at.elapsed() > tap_max_ms {
            return false;
        }
        let Some((x, y)) = self.cursor_position else {
            return false;
        };
        let delta_x = (x - start_x).abs();
        let delta_y = (y - start_y).abs();
        let tap_slop = self.effective_tap_slop_tenths() / 10.0;
        if delta_x > tap_slop || delta_y > tap_slop {
            return false;
        }

        if let Some(rect) = self.interaction.press_target_rect {
            let target_slop = self.effective_target_slop_tenths() / 10.0;
            let expanded_rect = [
                rect[0] - target_slop,
                rect[1] - target_slop,
                rect[2] + target_slop * 2.0,
                rect[3] + target_slop * 2.0,
            ];
            if !point_in_rect(x, y, expanded_rect) {
                return false;
            }
        }
        self.hit_interaction_at(x, y) == Some(expected)
            || self
                .stable_held_completion_at(x, y)
                .is_some_and(|(kind, _)| kind == expected)
    }

    fn stable_held_completion_at(&mut self, x: f32, y: f32) -> Option<(InteractionKind, bool)> {
        // An identical async refresh dirties the scene without replacing the
        // acquired completion. Only its release may use this permission: press
        // and hover still cannot acquire an unpresented candidate.
        if self.last_scene.is_some() || !self.pointer_geometry_is_current() {
            return None;
        }
        let kind @ InteractionKind::SelectNextToken(index) = self.interaction.pressed_interaction?
        else {
            return None;
        };
        let held = self.interaction.held_completion.as_ref()?;
        if self.next_token_completions.get(index) != Some(&held.edit)
            || self.chrome.seed_text != held.edit.seed_before
            || self.engine.active_language() != held.language
        {
            return None;
        }
        let truncated = held.truncated;
        let presented = self.presented_pointer_scene.as_ref()?;
        if presented.size != self.size
            || presented.scale_factor != self.window.scale_factor()
            || presented.window_scale != self.window_scale
        {
            return None;
        }
        let target = presented
            .targets
            .iter()
            .rev()
            .find(|target| point_in_rect(x, y, target.rect))
            .copied()?;
        if target.kind != kind || Some(target.rect) != self.interaction.press_target_rect {
            return None;
        }
        let measured = self.current_scene();
        (measured.hit_interactive_target(x, y) == Some(target)
            && measured.next_token_candidate_truncated.contains(&index) == truncated)
            .then_some((kind, truncated))
    }

    pub(super) fn effective_tap_slop_tenths(&self) -> f32 {
        if self.interaction.last_input_was_touch {
            (self.chrome.pointer_tap_slop_tenths as f32 * 1.45).min(120.0)
        } else {
            self.chrome.pointer_tap_slop_tenths as f32
        }
    }

    fn effective_target_slop_tenths(&self) -> f32 {
        if self.interaction.last_input_was_touch {
            (self.chrome.pointer_target_slop_tenths as f32 * 1.6).min(120.0)
        } else {
            self.chrome.pointer_target_slop_tenths as f32
        }
    }

    fn effective_tap_max_ms(&self) -> u64 {
        if self.interaction.last_input_was_touch {
            let boosted = (self.chrome.pointer_tap_max_ms as f32 * 1.4).round();
            boosted.min(1200.0) as u64
        } else {
            self.chrome.pointer_tap_max_ms as u64
        }
    }

    pub(super) fn clear_pressed_interaction(&mut self) {
        self.interaction.candidate_drag = None;
        self.interaction.held_completion = None;
        self.interaction.held_rewind = None;
        self.interaction.pressed_interaction = None;
        self.interaction.press_target_rect = None;
        self.interaction.press_start_cursor = None;
        self.interaction.press_start_instant = None;
        if !self.interaction.handwriting_dragging {
            self.interaction.handwriting_last_sample_position = None;
            self.interaction.handwriting_last_sample = None;
        }
    }

    pub(super) fn clear_sentence_candidate_scroll(&mut self) {
        self.interaction.sentence_candidate_scroll_index = None;
        self.interaction.sentence_candidate_scroll_started_at = None;
        self.interaction.next_token_candidate_scroll_index = None;
        self.interaction.next_token_candidate_scroll_started_at = None;
        self.interaction.handwriting_candidate_scroll_index = None;
        self.interaction.handwriting_candidate_scroll_started_at = None;
        self.interaction.settings_option_text_scroll_target = None;
        self.interaction.settings_option_text_scroll_started_at = None;
    }

    pub(super) fn is_quit_shortcut(&self, key: &PhysicalKey) -> bool {
        matches!(key, PhysicalKey::Code(KeyCode::KeyQ)) && is_quit_shortcut(self.modifiers)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        commit_feedback_text, commit_feedback_ticks_for_delivery, host_commit_fallback_text,
    };

    #[test]
    fn host_commit_fallback_prefers_non_empty_committed_text() {
        let committed = host_commit_fallback_text("fallback", Some("from_host".to_string()));

        assert_eq!(committed, "from_host");
    }

    #[test]
    fn host_commit_fallback_falls_back_to_candidate_text_when_committed_empty() {
        let committed = host_commit_fallback_text("Candidate  ", Some("   ".to_string()));

        assert_eq!(committed, "Candidate  ");
    }

    #[test]
    fn host_commit_fallback_uses_default_when_candidate_empty() {
        let committed = host_commit_fallback_text("", None);

        assert_eq!(committed, "Candidate commit");
    }

    #[test]
    fn host_commit_fallback_trims_fallback_text_before_defaulting() {
        let committed = host_commit_fallback_text("   ", None);

        assert_eq!(committed, "Candidate commit");
    }

    #[test]
    fn host_commit_fallback_defaults_when_committed_empty_and_candidate_empty() {
        let committed = host_commit_fallback_text("", Some("\n  \t".to_string()));

        assert_eq!(committed, "Candidate commit");
    }

    #[test]
    fn host_commit_fallback_keeps_non_empty_fallback_with_spaces() {
        let committed = host_commit_fallback_text("  hello  ", Some(" ".to_string()));

        assert_eq!(committed, "  hello  ");
    }

    #[test]
    fn host_commit_fallback_keeps_candidate_with_unicode_and_emojis() {
        let committed = host_commit_fallback_text("😀 hello", Some("\n".to_string()));

        assert_eq!(committed, "😀 hello");
    }

    #[test]
    fn host_commit_fallback_defaults_when_candidate_empty_and_committed_blank() {
        let committed = host_commit_fallback_text("", Some("\n\t \r".to_string()));

        assert_eq!(committed, "Candidate commit");
    }

    #[test]
    fn host_commit_fallback_prefers_emoji_candidate_when_host_text_blank() {
        let committed = host_commit_fallback_text(" 😀", Some("\n".to_string()));

        assert_eq!(committed, " 😀");
    }

    #[test]
    fn host_commit_fallback_keeps_emoji_from_host_when_present() {
        let committed = host_commit_fallback_text("fallback", Some("👍🏽 hello".to_string()));

        assert_eq!(committed, "👍🏽 hello");
    }

    #[test]
    fn commit_feedback_text_marks_success_path_with_candidate() {
        let feedback = commit_feedback_text("hello", true, "ignored message");

        assert_eq!(feedback, "Sent to active app: hello");
    }

    #[test]
    fn commit_feedback_text_marks_unconfirmed_delivery_with_message() {
        let feedback = commit_feedback_text("hello", false, "Candidate commit");

        assert_eq!(
            feedback,
            "Delivery not confirmed · draft retained; check target before retrying · Candidate commit"
        );
    }

    #[test]
    fn commit_feedback_text_keeps_emoji_message_for_local_path() {
        let feedback = commit_feedback_text("ignored", false, "fallback: ✅ done");

        assert_eq!(
            feedback,
            "Delivery not confirmed · draft retained; check target before retrying · fallback: ✅ done"
        );
    }

    #[test]
    fn commit_feedback_ticks_for_delivery_matches_success_and_failure_paths() {
        assert_eq!(commit_feedback_ticks_for_delivery(true), 24);
        assert_eq!(commit_feedback_ticks_for_delivery(false), 40);
    }

    #[test]
    fn commit_feedback_text_honors_candidate_on_success_even_with_empty_candidate_text() {
        let feedback = commit_feedback_text("", true, "ignored message");

        assert_eq!(feedback, "Sent to active app: ");
    }

    #[test]
    fn commit_feedback_text_local_with_empty_message_keeps_separator() {
        let feedback = commit_feedback_text("hello", false, "");

        assert_eq!(
            feedback,
            "Delivery not confirmed · draft retained; check target before retrying · "
        );
    }

    #[test]
    fn commit_feedback_text_uses_candidate_for_success_path() {
        let feedback = commit_feedback_text("sentinel ✨", true, "host said something odd");

        assert_eq!(feedback, "Sent to active app: sentinel ✨");
    }
}
