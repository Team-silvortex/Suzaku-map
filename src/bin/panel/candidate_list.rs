//! Local browsing of one published native composition. Only an ordinary,
//! stable click can reach the revision-bound candidate commit path.
use super::{PanelState, helpers::point_in_rect};
use suzaku_map::ime::{
    gpu::{CandidateViewport, InteractionKind, NativeCandidateList},
    presentation::native_display_label_for_seed,
};

#[derive(Clone, Copy, PartialEq)]
enum Motion {
    // A single page has no drawer gesture, but can still lose a click.
    TapOnly,
    Pending,
    Vertical,
    Cancelled,
}

#[derive(Clone, Copy)]
pub(super) struct CandidateDrag {
    origin: (f32, f32),
    start: Option<CandidateViewport>,
    motion: Motion,
}

impl CandidateDrag {
    fn track(&mut self, (x, y): (f32, f32), slop: f32) -> f32 {
        let dx = (x - self.origin.0).abs();
        let dy = y - self.origin.1;
        if dx.max(dy.abs()) > slop {
            self.motion = match self.motion {
                Motion::Pending if dy.abs() >= 2.0 * dx && (self.start.is_some() || dy > 0.0) => {
                    Motion::Vertical
                }
                Motion::TapOnly | Motion::Pending => Motion::Cancelled,
                motion => motion,
            };
        }
        dy
    }
}

impl PanelState {
    pub(super) fn toggle_native_candidate_list(&mut self) {
        if !self.keyboard_candidates_presented()
            || !self.native.showing
            || self.native_candidates_busy()
            || !self.last_scene.as_ref().is_some_and(|scene| {
                scene
                    .interactive_targets
                    .iter()
                    .any(|t| t.kind == InteractionKind::ToggleNativeCandidateList)
            })
        {
            return;
        }
        if self.chrome.native_candidate_list.is_none() {
            let Some(frame) = self.native.frame.as_ref().filter(|f| f.visible()) else {
                return;
            };
            let labels = frame
                .candidates
                .iter()
                .map(|c| {
                    native_display_label_for_seed(&frame.language, &frame.seed, &c.text, &c.label)
                })
                .collect();
            self.chrome.native_candidate_list = Some(NativeCandidateList::new(labels));
        } else {
            self.chrome.native_candidate_list = None;
        }
        self.clear_sentence_candidate_scroll();
        self.invalidate_native_candidate_interactivity();
        self.window.request_redraw();
    }

    pub(super) fn begin_candidate_drag(&mut self) {
        self.interaction.candidate_drag = None;
        if !matches!(
            self.interaction.pressed_interaction,
            Some(
                InteractionKind::Candidate(_)
                    | InteractionKind::ToggleNativeCandidateList
                    | InteractionKind::NativeCandidateSurface
            )
        ) || !self.native.showing
            || !self.keyboard_candidates_presented()
        {
            return;
        }
        let Some(scene) = self.last_scene.as_ref() else {
            return;
        };
        let motion = if scene
            .interactive_targets
            .iter()
            .any(|t| t.kind == InteractionKind::ToggleNativeCandidateList)
        {
            Motion::Pending
        } else {
            Motion::TapOnly
        };
        self.interaction.candidate_drag =
            self.interaction
                .press_start_cursor
                .map(|origin| CandidateDrag {
                    origin,
                    start: scene.candidate_viewport,
                    motion,
                });
    }

    /// Once a drag has consumed the press, reversing direction cannot turn
    /// the release back into a click, even at the exact starting point.
    pub(super) fn track_candidate_drag(&mut self, release: bool) -> bool {
        let (Some(mut drag), Some(cursor)) =
            (self.interaction.candidate_drag, self.cursor_position)
        else {
            return false;
        };
        let scale = self.window.scale_factor() as f32;
        // A release can carry rebased coordinates after a window move.
        // It can cancel a tap, but cannot start a drag on its own.
        let moved = drag.motion == Motion::Vertical;
        let slop = if drag.motion == Motion::TapOnly {
            self.effective_tap_slop_tenths() / 10.0
        } else {
            6.0 * scale
        };
        let dy = drag.track(cursor, slop);
        self.interaction.candidate_drag = Some(drag);
        if drag.motion == Motion::Vertical && (!release || moved) {
            if let Some(view) = drag.start {
                let offset = view.offset_rows - dy / view.row_step;
                self.set_candidate_offset(view, if release { offset.round() } else { offset });
            } else if release && dy >= 26.0 * scale && dy >= (cursor.0 - drag.origin.0).abs() * 2.0
            {
                self.toggle_native_candidate_list();
            }
        }
        matches!(drag.motion, Motion::Vertical | Motion::Cancelled)
    }

    pub(super) fn scroll_candidate_list(&mut self, view: CandidateViewport, delta: f32) -> bool {
        if !self
            .cursor_position
            .is_some_and(|(x, y)| point_in_rect(x, y, view.rect))
        {
            return false;
        }
        if self.interaction.candidate_drag.is_some() {
            self.clear_pressed_interaction();
        }
        self.set_candidate_offset(view, view.offset_rows - delta);
        true
    }

    fn set_candidate_offset(&mut self, view: CandidateViewport, offset: f32) {
        let Some(list) = self.chrome.native_candidate_list.as_mut() else {
            return;
        };
        if list.scroll_to(view, offset) {
            self.clear_sentence_candidate_scroll();
            // A new click must wait for the newly positioned targets to be
            // presented. The original drag retains only its starting geometry.
            self.last_scene = None;
            self.window.request_redraw();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CandidateDrag, Motion};

    #[test]
    fn one_page_respects_the_tap_margin_and_latches_an_excursion_in_either_axis() {
        let origin = (50.0, 50.0);
        let tap = CandidateDrag {
            origin,
            start: None,
            motion: Motion::TapOnly,
        };
        for delta in [(11.0, 0.0), (0.0, -11.0), (-11.0, 0.0), (0.0, 40.0)] {
            let mut press = tap;
            press.track((60.0, 40.0), 10.0);
            assert!(press.motion == Motion::TapOnly);
            press.track((origin.0 + delta.0, origin.1 + delta.1), 10.0);
            press.track(origin, 10.0);
            assert!(press.motion == Motion::Cancelled);
        }
    }

    #[test]
    fn a_paged_press_can_still_open_the_drawer_after_crossing_its_smaller_margin() {
        let mut press = CandidateDrag {
            origin: (40.0, 30.0),
            start: None,
            motion: Motion::Pending,
        };
        press.track((40.0, 37.0), 6.0);
        assert!(press.motion == Motion::Vertical);
        press.track((40.0, 30.0), 6.0);
        assert!(press.motion == Motion::Vertical);
    }
}
