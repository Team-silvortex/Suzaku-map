//! Render-only notices. The independent engine and native host never supply
//! status for one another's drafts.
use super::{PanelState, PanelWindowKind};
use suzaku_map::{
    ime::{
        XRTabletImeEngine,
        candidate_mix::{CandidateKind, CandidateSource},
        companion::NativePrediction,
        gpu::{InputMode, NativeCandidatePage, PanelChromeState},
    },
    prediction::{PredictionError, PredictionOutput},
    ui::PredictionNotice,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Update {
    pub candidates_changed: bool,
    pub state_changed: bool,
}

impl Update {
    pub fn changed(self) -> bool {
        self.candidates_changed || self.state_changed
    }
}

pub(super) fn poll(engine: &mut XRTabletImeEngine) -> Update {
    let before = (
        engine.prediction_status(),
        engine.prediction_error().cloned(),
    );
    let candidates_changed = engine.poll_prediction();
    Update {
        candidates_changed,
        state_changed: before
            != (
                engine.prediction_status(),
                engine.prediction_error().cloned(),
            ),
    }
}

pub(super) fn notice(
    kind: PanelWindowKind,
    native_context: bool,
    report: bool,
    compact: bool,
    engine: &XRTabletImeEngine,
) -> Option<PredictionNotice> {
    if kind != PanelWindowKind::Main || native_context || report || compact {
        return None;
    }
    if engine.prediction_pending()
        && engine.prediction_output() == Some(PredictionOutput::SentenceContinuation)
    {
        return Some(PredictionNotice::DeepWaiting);
    }
    PredictionNotice::from_state(engine.prediction_status(), engine.prediction_error())
}

fn native_notice(status: NativePrediction) -> PredictionNotice {
    match status {
        NativePrediction::Pending => PredictionNotice::Waiting,
        NativePrediction::DeepPending => PredictionNotice::DeepWaiting,
        NativePrediction::Received => PredictionNotice::Received,
        NativePrediction::NoCandidates => PredictionNotice::Error(PredictionError::NoCandidates),
        NativePrediction::Timeout => PredictionNotice::Error(PredictionError::Timeout),
        NativePrediction::Unavailable => PredictionNotice::Unavailable,
    }
}

impl PanelState {
    pub(super) fn prediction_notice_for_frame(
        &self,
        chrome: &PanelChromeState,
    ) -> Option<PredictionNotice> {
        let state = if self.native.showing {
            native_notice(self.native_prediction()?)
        } else {
            notice(
                self.kind,
                self.native
                    .frame
                    .as_ref()
                    .is_some_and(|frame| frame.focused),
                self.report_view.is_some(),
                chrome.compact_mode,
                &self.engine,
            )?
        };
        if state != PredictionNotice::Received {
            return Some(state);
        }
        self.suggestion_for_frame(chrome).or(Some(state))
    }

    fn suggestion_for_frame(&self, chrome: &PanelChromeState) -> Option<PredictionNotice> {
        if chrome.compact_mode
            // The flowing list has no numbered cards. A slot from the
            // underlying keyboard page can even be outside the viewport.
            || chrome.native_candidate_list.is_some()
            || chrome.seed_text != self.chrome.seed_text
            || self.text_input.composing()
            || (chrome.input_modes_expanded && chrome.active_input_mode == InputMode::Translation)
        {
            return None;
        }
        let numbered = !chrome.input_focused && !chrome.input_modes_expanded;
        if self.native.showing {
            let frame = self.native.frame.as_ref()?;
            let page = chrome.native_candidate_page?;
            if page != NativeCandidatePage::new(frame.selected, frame.candidates.len(), false)
                || !page.matches_rows(
                    &chrome.sentence_candidate_source_indices,
                    chrome.sentence_candidates.len(),
                )
            {
                return None;
            }
            return suggestion(
                page.indices().map(|index| {
                    let row = &frame.candidates[index];
                    (row.source, row.kind)
                }),
                numbered,
            );
        }
        let rows = self.engine.candidates();
        // Plain HTTP replies are strings. The standalone editor preserves
        // their unspecified kind, whereas native ranking classifies them.
        let deep = self.engine.prediction_output() == Some(PredictionOutput::SentenceContinuation);
        suggestion(
            self.current_sentence_sources()?.iter().map(|&index| {
                let row = &rows[index];
                let kind = if deep && row.kind == CandidateKind::Unspecified {
                    CandidateKind::Sentence
                } else {
                    row.kind
                };
                (row.source, kind)
            }),
            numbered,
        )
    }
}

// A model may confirm a local word without adding a row. Prefer a full
// continuation over its derived first word, without changing either rank.
fn suggestion(
    rows: impl Iterator<Item = (CandidateSource, CandidateKind)>,
    numbered: bool,
) -> Option<PredictionNotice> {
    let mut fallback = None;
    for (slot, (source, kind)) in rows.enumerate() {
        if source != CandidateSource::Model || kind == CandidateKind::Literal {
            continue;
        }
        let sentence = kind == CandidateKind::Sentence;
        let hint = PredictionNotice::Suggestion {
            number: numbered.then_some(slot + 1),
            sentence,
        };
        if sentence {
            return Some(hint);
        }
        fallback.get_or_insert(hint);
    }
    fallback
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::{Arc, Mutex, mpsc},
        time::{Duration, Instant},
    };
    use suzaku_map::{
        ime::{EngineConfig, PredictionStatus},
        prediction::{
            PredictionCancellation, PredictionError, PredictionProvider, PredictionRequest,
            PredictionResponse,
        },
    };

    struct Controlled {
        entered: mpsc::Sender<()>,
        reply: Mutex<mpsc::Receiver<PredictionError>>,
    }

    impl PredictionProvider for Controlled {
        fn predict(
            &self,
            _: &PredictionRequest,
            _: &PredictionCancellation,
        ) -> Result<PredictionResponse, PredictionError> {
            self.entered.send(()).unwrap();
            Err(self
                .reply
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(2))
                .unwrap())
        }
    }

    #[test]
    fn suggested_number_is_a_visible_slot_and_requires_a_model_row() {
        use CandidateKind::*;
        use CandidateSource::*;
        let local = (Local, Sentence);
        let word = (Model, Word);
        let sentence = (Model, Sentence);
        assert_eq!(suggestion([local, local].into_iter(), true), None);
        assert_eq!(suggestion([(Model, Literal)].into_iter(), true), None);
        for numbered in [false, true] {
            for (rows, number, full) in [
                (vec![word, word, sentence, sentence], 3, true),
                (vec![local, word, word], 2, false),
                (vec![local, (Model, Unspecified)], 2, false),
                (vec![local, local, local, local, local, sentence], 6, true),
            ] {
                assert_eq!(
                    suggestion(rows.into_iter(), numbered),
                    Some(PredictionNotice::Suggestion {
                        number: numbered.then_some(number),
                        sentence: full,
                    })
                );
            }
        }
    }

    #[test]
    fn render_local_notices_do_not_persist_or_create_settings_mirror_churn() {
        use suzaku_map::ime::gpu::PanelChromeState;
        let main = PanelChromeState::default();
        let mut settings = main.clone();
        let persisted = super::super::app_state::PersistedDisplaySettings::from(&main);
        for notice in [
            PredictionNotice::Waiting,
            PredictionNotice::Received,
            PredictionNotice::Suggestion {
                number: Some(4),
                sentence: true,
            },
            PredictionNotice::Error(PredictionError::Timeout),
        ] {
            let mut render_chrome = main.clone();
            render_chrome.prediction_notice = Some(notice);
            assert_eq!(
                super::super::app_state::PersistedDisplaySettings::from(&render_chrome),
                persisted
            );
            assert!(main.prediction_notice.is_none());
            assert!(!super::super::mirror_settings_chrome(&mut settings, &main));
            assert!(!super::super::mirror_settings_chrome(&mut settings, &main));
            assert!(settings.prediction_notice.is_none());
        }
    }

    #[test]
    fn deep_wait_keeps_choices_editable_and_retires_a_late_timeout() {
        let (entered, entered_rx) = mpsc::channel();
        let (reply, reply_rx) = mpsc::channel();
        let mut engine = XRTabletImeEngine::new(EngineConfig::default());
        engine.set_preferences_enabled(false);
        engine.configure_prediction_provider_with_output(
            Some(Arc::new(Controlled {
                entered,
                reply: Mutex::new(reply_rx),
            })),
            PredictionOutput::SentenceContinuation,
        );
        let title =
            |engine: &XRTabletImeEngine| notice(PanelWindowKind::Main, false, false, false, engine);
        engine.seed("hel");
        entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(title(&engine), Some(PredictionNotice::DeepWaiting));
        let index = engine
            .candidates()
            .iter()
            .position(|c| c.text == "hello")
            .unwrap();
        engine.select_candidate(index);
        assert_eq!(title(&engine), None);
        assert_eq!(engine.selected_completion_text(true), Some("hello"));
        engine.seed("hello ");
        let updated = engine.snapshot();
        // The previous provider still physically owns its worker. Its return
        // cannot finish the second request or erase the new local candidates.
        reply.send(PredictionError::Timeout).unwrap();
        entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(!poll(&mut engine).changed());
        assert_eq!(title(&engine), Some(PredictionNotice::DeepWaiting));
        assert_eq!(engine.snapshot(), updated);
        engine.cancel_prediction();
        reply.send(PredictionError::Timeout).unwrap();
        assert_eq!(title(&engine), None);
    }

    #[test]
    fn a_failed_current_request_changes_feedback_without_changing_candidates_once() {
        for error in [
            PredictionError::Timeout,
            PredictionError::MissingCredentials,
            PredictionError::CloudConsentRequired,
            PredictionError::HttpStatus(404),
            PredictionError::HttpStatus(429),
            PredictionError::NoCandidates,
        ] {
            let (entered, entered_rx) = mpsc::channel();
            let (reply, reply_rx) = mpsc::channel();
            let mut engine = XRTabletImeEngine::new(EngineConfig::default());
            engine.set_preferences_enabled(false);
            engine.enable_ibus_candidate_mix();
            engine.configure_prediction_provider(Some(Arc::new(Controlled {
                entered,
                reply: Mutex::new(reply_rx),
            })));
            engine.seed("hel");
            entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
            let before = engine.snapshot();
            let candidates = engine.candidates().to_vec();
            assert_eq!(
                notice(PanelWindowKind::Main, false, false, false, &engine),
                Some(PredictionNotice::Waiting)
            );
            reply.send(error.clone()).unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            let update = loop {
                let update = poll(&mut engine);
                if update.changed() {
                    break update;
                }
                assert!(
                    Instant::now() < deadline,
                    "no feedback update for {error:?}"
                );
                std::thread::sleep(Duration::from_millis(2));
            };
            assert!(!update.candidates_changed);
            assert!(update.state_changed);
            assert_eq!(engine.prediction_status(), PredictionStatus::Unavailable);
            assert_eq!(engine.prediction_error(), Some(&error));
            assert_eq!(engine.snapshot(), before);
            assert_eq!(engine.candidates(), candidates);
            assert_eq!(
                notice(PanelWindowKind::Main, false, false, false, &engine),
                Some(PredictionNotice::Error(error))
            );
            assert!(
                !poll(&mut engine).changed(),
                "the same error must not continually redraw"
            );
            for (kind, native, report, compact) in [
                (PanelWindowKind::Main, true, false, false),
                (PanelWindowKind::Settings, false, false, false),
                (PanelWindowKind::Main, false, true, false),
                (PanelWindowKind::Main, false, false, true),
            ] {
                assert_eq!(notice(kind, native, report, compact, &engine), None);
            }
            engine.cancel_prediction();
            assert_eq!(
                notice(PanelWindowKind::Main, false, false, false, &engine),
                None
            );
            assert!(engine.prediction_error().is_none());
        }
    }
}
