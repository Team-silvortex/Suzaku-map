//! One worker, one replaceable pending request, and one replaceable result.
//! Editing, committing or changing language invalidates every older response.

use crate::prediction::{
    PredictionCancellation, PredictionCandidate, PredictionError, PredictionInput,
    PredictionOutput, PredictionProvider, PredictionRequest, PredictionWait,
};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PredictionStatus {
    #[default]
    Disabled,
    Idle,
    Pending,
    Ready,
    Unavailable,
}

pub(super) struct PredictionBinding {
    pub provider: Arc<dyn PredictionProvider>,
    pub output: PredictionOutput,
    pub wait: PredictionWait,
}

struct Job {
    provider: Arc<dyn PredictionProvider>,
    revision: u64,
    queued_at: Instant,
    ready_at: Instant,
    request: PredictionRequest,
}

fn typing_pause(
    output: PredictionOutput,
    wait: PredictionWait,
    edit_gap: Option<Duration>,
) -> Duration {
    match (output, wait) {
        (PredictionOutput::SentenceContinuation, _) => Duration::from_millis(400),
        (_, PredictionWait::AutoRemote) => {
            // Avoid sending each prefix while someone is still typing. Only
            // a replacement of an unsent edit has a gap. No typing history
            // survives dispatch, selection, focus changes or an empty draft.
            let Some(gap) = edit_gap else {
                return Duration::from_millis(280);
            };
            gap.saturating_add(gap / 2)
                .clamp(Duration::from_millis(200), Duration::from_millis(320))
        }
        _ => Duration::from_millis(120),
    }
}

impl Job {
    // Consume the job so the last provider reference is released outside
    // the mailbox lock and inside the worker's panic boundary.
    fn predict(
        mut self,
        cancellation: &PredictionCancellation,
    ) -> Result<PredictionBatch, PredictionError> {
        cancellation.check()?;
        self.request.validate()?;
        // Resolve only after the pause, off the input thread. The same exact
        // conversion governs the provider, response checks and final merge.
        let input = &mut self.request.input;
        if self.request.output == PredictionOutput::SentenceContinuation
            && input.language_id == "zh-Hans"
            && let Some(end) = crate::languages::chinese::sentence_conversion_len(
                &input.seed_text,
                &input.normalized_phrase,
            )
        {
            input.normalized_phrase.truncate(end);
        }
        cancellation.check()?;
        let result = self.provider.predict(&self.request, cancellation);
        cancellation.check()?;
        let mut response = result?;
        response.validate_for(&self.request)?;
        // Apply common draft semantics before either host's
        // display cap. One invalid row must not hide valid siblings.
        response.candidates.retain(|candidate| {
            crate::prediction::policy::accepts_replacement(&candidate.text, &self.request)
        });
        if response.candidates.is_empty() {
            return Err(PredictionError::NoCandidates);
        }
        Ok(PredictionBatch {
            candidates: response.candidates,
            continuation_prefix: (self.request.output == PredictionOutput::SentenceContinuation)
                .then(|| self.request.budget_prefix().to_owned()),
        })
    }
}

#[derive(Default, PartialEq)]
enum WorkerState {
    #[default]
    Dormant,
    Running,
    Retiring,
}

#[derive(Default)]
struct Mailbox {
    revision: u64,
    worker: WorkerState,
    // Only the current revision owns this deadline. An older provider can
    // still be unwinding in the single physical slot.
    deadline: Option<Instant>,
    pending: Option<Job>,
    inflight: Option<PredictionCancellation>,
    result: Option<(u64, Result<PredictionBatch, PredictionError>)>,
}

pub(super) struct PredictionBatch {
    pub candidates: Vec<PredictionCandidate>,
    /// In continuation mode the exact prefix can differ from the first local
    /// candidate. Reuse the validated anchor instead of guessing it at merge.
    pub continuation_prefix: Option<String>,
}

type SharedMailbox = Arc<(Mutex<Mailbox>, Condvar)>;

impl Mailbox {
    fn invalidate(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        if let Some(inflight) = &self.inflight {
            inflight.cancel();
        }
        self.deadline = None;
        self.pending = None;
        self.result = None;
    }

    fn expire(&mut self, now: Instant) {
        if self.deadline.is_some_and(|deadline| now >= deadline) {
            // Revoke delivery once, even when no worker message arrives.
            // Only the running worker may release the physical slot.
            self.invalidate();
            self.result = Some((self.revision, Err(PredictionError::Timeout)));
        }
    }

    fn complete(
        &mut self,
        revision: u64,
        result: Result<PredictionBatch, PredictionError>,
        now: Instant,
    ) {
        self.expire(now);
        if self.revision == revision {
            // A timely result may be collected on a later UI frame.
            self.deadline = None;
            self.result = Some((revision, result));
        }
    }

    fn start(&mut self, mailbox: &SharedMailbox) -> bool {
        debug_assert!(self.worker == WorkerState::Dormant);
        let mailbox = Arc::clone(mailbox);
        if thread::Builder::new()
            .name("suzaku-prediction".into())
            .spawn(move || PredictionWorker::run(&mailbox))
            .is_err()
        {
            return false;
        }
        self.worker = WorkerState::Running;
        true
    }
}

/// The engine owns the sequence and the execution slot across provider changes.
/// Allocate neither a mailbox nor a thread until the first eligible draft.
#[derive(Default)]
pub(super) struct PredictionWorker {
    mailbox: Option<SharedMailbox>,
}

impl PredictionWorker {
    fn run(mailbox: &SharedMailbox) {
        let (lock, wake) = &**mailbox;
        loop {
            let (job, cancellation) = {
                let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
                loop {
                    let now = Instant::now();
                    state.expire(now);
                    if state.worker == WorkerState::Retiring {
                        // A provider may ignore cancellation. Only its own thread
                        // can acknowledge the call has ended and hand off the slot.
                        state.worker = WorkerState::Dormant;
                        if state.pending.is_some() && !state.start(mailbox) {
                            state.pending = None;
                            state.deadline = None;
                            state.result =
                                Some((state.revision, Err(PredictionError::Unavailable)));
                        }
                        return;
                    }
                    if let Some(job) = state.pending.as_ref() {
                        let delay = job.ready_at.saturating_duration_since(now);
                        if delay.is_zero() {
                            let cancellation = PredictionCancellation::until(
                                state.deadline.expect("pending prediction has a deadline"),
                            );
                            state.inflight = Some(cancellation.clone());
                            break (state.pending.take().unwrap(), cancellation);
                        }
                        state = wake
                            .wait_timeout(state, delay)
                            .unwrap_or_else(|error| error.into_inner())
                            .0;
                    } else {
                        state = wake.wait(state).unwrap_or_else(|error| error.into_inner());
                    }
                }
            };
            // No engine/session lock is held while a model is running.
            let revision = job.revision;
            let completions = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                job.predict(&cancellation)
            }))
            .unwrap_or(Err(PredictionError::Unavailable));
            let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
            state.inflight = None;
            state.complete(revision, completions, Instant::now());
        }
    }

    pub fn request(
        &mut self,
        binding: &PredictionBinding,
        input: PredictionInput,
        edit_gap: Option<Duration>,
    ) -> bool {
        let mailbox = self.mailbox.get_or_insert_with(Default::default);
        let (lock, wake) = &**mailbox;
        let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
        state.invalidate();
        if state.worker == WorkerState::Dormant && !state.start(mailbox) {
            return false;
        }
        let mut request = PredictionRequest::new(state.revision, input);
        request.output = binding.output;
        let queued_at = Instant::now();
        let ready_at = queued_at + typing_pause(binding.output, binding.wait, edit_gap);
        state.deadline =
            Some(ready_at + Duration::from_millis(binding.wait.timeout_ms(binding.output)));
        state.pending = Some(Job {
            provider: Arc::clone(&binding.provider),
            revision: state.revision,
            queued_at,
            ready_at,
            request,
        });
        wake.notify_one();
        true
    }

    pub fn cancel(&self) -> Option<Duration> {
        self.invalidate(false)
    }

    pub fn retire(&self) {
        self.invalidate(true);
    }

    fn invalidate(&self, retire: bool) -> Option<Duration> {
        let (lock, wake) = self.mailbox.as_deref()?;
        let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
        let gap = state.pending.as_ref().map(|job| job.queued_at.elapsed());
        state.invalidate();
        if retire && state.worker == WorkerState::Running {
            // Release the old provider's thread-local resources even when
            // another provider is configured before this thread wakes.
            state.worker = WorkerState::Retiring;
        }
        wake.notify_one();
        gap
    }

    pub(super) fn take_result(&self) -> Option<Result<PredictionBatch, PredictionError>> {
        let mut state = self
            .mailbox
            .as_ref()?
            .0
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        state.expire(Instant::now());
        state
            .result
            .take()
            .filter(|(revision, _)| *revision == state.revision)
            .map(|(_, result)| result)
    }
}

impl Drop for PredictionWorker {
    fn drop(&mut self) {
        // Do not join an in-flight call on the UI/IBus thread.
        self.retire();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_automatic_remote_words_adapt_to_the_last_unsent_edit() {
        use PredictionOutput::{
            CompleteDraftReplacement as Standard, SentenceContinuation as Deep,
        };
        use PredictionWait::{AutoLocal, AutoRemote, Fixed};
        let ms = Duration::from_millis;
        for (gap, expected) in [
            (None, 280),
            (Some(ms(5)), 200),
            (Some(ms(160)), 240),
            (Some(ms(200)), 300),
            (Some(ms(250)), 320),
            (Some(Duration::MAX), 320),
        ] {
            assert_eq!(typing_pause(Standard, AutoRemote, gap), ms(expected));
            for policy in [AutoLocal, Fixed(20), Fixed(5000)] {
                assert_eq!(typing_pause(Standard, policy, gap), ms(120));
                assert_eq!(typing_pause(Deep, policy, gap), ms(400));
            }
            assert_eq!(typing_pause(Deep, AutoRemote, gap), ms(400));
        }
    }

    #[test]
    fn arrival_time_decides_the_deadline_even_without_an_owner_poll() {
        let end = Instant::now();
        let tick = Duration::from_nanos(1);
        for arrival in [end - tick, end, end + tick] {
            let mut mailbox = Mailbox {
                deadline: Some(end),
                ..Default::default()
            };
            let revision = mailbox.revision;
            mailbox.complete(revision, Err(PredictionError::NoCandidates), arrival);
            // Simulate a delayed render loop. A completed result must not be
            // reclassified, and a timeout is delivered only once.
            mailbox.expire(end + Duration::from_secs(1));
            let (delivered, Err(error)) = mailbox.result.take().unwrap() else {
                panic!("expected error");
            };
            assert_eq!(delivered, mailbox.revision);
            if arrival < end {
                assert_eq!(error, PredictionError::NoCandidates);
            } else {
                assert_eq!(error, PredictionError::Timeout);
            }
            mailbox.expire(end + Duration::from_secs(2));
            assert!(mailbox.result.is_none());
        }
    }

    #[test]
    fn a_retired_deadline_cannot_end_the_next_wait_or_resurrect_an_error() {
        let old = Instant::now();
        let token = PredictionCancellation::until(old);
        let mut mailbox = Mailbox {
            deadline: Some(old),
            inflight: Some(token.clone()),
            ..Default::default()
        };
        let obsolete = mailbox.revision;
        mailbox.invalidate();
        mailbox.expire(old);
        assert!(mailbox.result.is_none());
        assert!(token.is_cancelled());
        let next = old + Duration::from_secs(1);
        mailbox.deadline = Some(next);
        mailbox.complete(obsolete, Err(PredictionError::Unavailable), old);
        assert_eq!(mailbox.deadline, Some(next));
        assert!(mailbox.result.is_none());
        mailbox.expire(next);
        assert!(matches!(
            mailbox.result,
            Some((_, Err(PredictionError::Timeout)))
        ));
        mailbox.invalidate();
        mailbox.expire(next);
        assert!(mailbox.result.is_none());
    }
}
