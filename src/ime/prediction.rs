//! One worker, one replaceable pending request, and one replaceable result.
//! Editing, committing or changing language invalidates every older response.

use crate::prediction::{
    PredictionCancellation, PredictionCandidate, PredictionError, PredictionInput,
    PredictionOutput, PredictionProvider, PredictionRequest,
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

struct Job {
    revision: u64,
    ready_at: Instant,
    request: PredictionRequest,
}

#[derive(Default)]
struct Mailbox {
    revision: u64,
    stopped: bool,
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

pub(crate) struct PredictionWorker {
    mailbox: Arc<(Mutex<Mailbox>, Condvar)>,
    // Captured by value in each request. Only the owning engine changes this.
    pub(super) output: PredictionOutput,
}

impl PredictionWorker {
    pub fn new(provider: Arc<dyn PredictionProvider>, output: PredictionOutput) -> Self {
        let mailbox = Arc::new((Mutex::new(Mailbox::default()), Condvar::new()));
        let worker_mailbox = mailbox.clone();
        let spawned = thread::Builder::new()
            .name("suzaku-prediction".into())
            .spawn(move || {
                let (lock, wake) = &*worker_mailbox;
                loop {
                    let (job, cancellation) = {
                        let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
                        loop {
                            if state.stopped {
                                return;
                            }
                            if let Some(job) = state.pending.as_ref() {
                                let delay = job.ready_at.saturating_duration_since(Instant::now());
                                if delay.is_zero() {
                                    let cancellation = PredictionCancellation::default();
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
                    let completions =
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            cancellation.check()?;
                            job.request.validate()?;
                            let result = provider.predict(&job.request, &cancellation);
                            cancellation.check()?;
                            let mut response = result?;
                            response.validate_for(&job.request)?;
                            // Apply common draft semantics before either host's
                            // display cap. One invalid row must not hide valid siblings.
                            response.candidates.retain(|candidate| {
                                crate::prediction::policy::accepts_replacement(
                                    &candidate.text,
                                    &job.request,
                                )
                            });
                            if response.candidates.is_empty() {
                                return Err(PredictionError::NoCandidates);
                            }
                            Ok(PredictionBatch {
                                candidates: response.candidates,
                                continuation_prefix: (job.request.output
                                    == PredictionOutput::SentenceContinuation)
                                    .then(|| job.request.budget_prefix().to_owned()),
                            })
                        }))
                        .unwrap_or(Err(PredictionError::Unavailable));
                    let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
                    state.inflight = None;
                    if !state.stopped && state.revision == job.revision {
                        state.result = Some((job.revision, completions));
                    }
                }
            });
        if spawned.is_err() {
            mailbox.0.lock().unwrap().stopped = true;
        }
        Self { mailbox, output }
    }

    pub fn request(&self, input: PredictionInput) -> bool {
        let (lock, wake) = &*self.mailbox;
        let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
        if state.stopped {
            return false;
        }
        state.revision = state.revision.wrapping_add(1);
        if let Some(inflight) = &state.inflight {
            inflight.cancel();
        }
        state.result = None;
        // Keep one replaceable job. Wait for a longer pause before asking
        // for a whole sentence, without spending the adapter's I/O budget.
        let debounce = match self.output {
            PredictionOutput::CompleteDraftReplacement => Duration::from_millis(120),
            PredictionOutput::SentenceContinuation => Duration::from_millis(400),
        };
        let mut request = PredictionRequest::new(state.revision, input);
        request.output = self.output;
        state.pending = Some(Job {
            revision: state.revision,
            ready_at: Instant::now() + debounce,
            request,
        });
        wake.notify_one();
        true
    }

    pub fn cancel(&self) {
        let (lock, wake) = &*self.mailbox;
        let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
        state.revision = state.revision.wrapping_add(1);
        if let Some(inflight) = &state.inflight {
            inflight.cancel();
        }
        state.pending = None;
        state.result = None;
        wake.notify_one();
    }

    pub(super) fn take_result(&self) -> Option<Result<PredictionBatch, PredictionError>> {
        let mut state = self
            .mailbox
            .0
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        state
            .result
            .take()
            .filter(|(revision, _)| *revision == state.revision)
            .map(|(_, result)| result)
    }
}

impl Drop for PredictionWorker {
    fn drop(&mut self) {
        let (lock, wake) = &*self.mailbox;
        let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
        state.stopped = true;
        if let Some(inflight) = &state.inflight {
            inflight.cancel();
        }
        state.pending = None;
        state.result = None;
        wake.notify_one();
        // Do not join a bounded in-flight network call on the UI/IBus thread.
    }
}
