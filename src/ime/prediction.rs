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

pub(super) struct PredictionBinding {
    pub provider: Arc<dyn PredictionProvider>,
    pub output: PredictionOutput,
}

struct Job {
    provider: Arc<dyn PredictionProvider>,
    revision: u64,
    ready_at: Instant,
    request: PredictionRequest,
}

impl Job {
    // Consume the job so the last provider reference is released outside
    // the mailbox lock and inside the worker's panic boundary.
    fn predict(
        self,
        cancellation: &PredictionCancellation,
    ) -> Result<PredictionBatch, PredictionError> {
        cancellation.check()?;
        self.request.validate()?;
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
        self.pending = None;
        self.result = None;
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
                    if state.worker == WorkerState::Retiring {
                        // A provider may ignore cancellation. Only its own thread
                        // can acknowledge the call has ended and hand off the slot.
                        state.worker = WorkerState::Dormant;
                        if state.pending.is_some() && !state.start(mailbox) {
                            state.pending = None;
                            state.result =
                                Some((state.revision, Err(PredictionError::Unavailable)));
                        }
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
            let revision = job.revision;
            let completions = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                job.predict(&cancellation)
            }))
            .unwrap_or(Err(PredictionError::Unavailable));
            let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
            state.inflight = None;
            if state.revision == revision {
                state.result = Some((revision, completions));
            }
        }
    }

    pub fn request(&mut self, binding: &PredictionBinding, input: PredictionInput) -> bool {
        let mailbox = self.mailbox.get_or_insert_with(Default::default);
        let (lock, wake) = &**mailbox;
        let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
        state.invalidate();
        if state.worker == WorkerState::Dormant && !state.start(mailbox) {
            return false;
        }
        // Keep one replaceable job. Wait for a longer pause before asking
        // for a whole sentence, without spending the adapter's I/O budget.
        let debounce = match binding.output {
            PredictionOutput::CompleteDraftReplacement => Duration::from_millis(120),
            PredictionOutput::SentenceContinuation => Duration::from_millis(400),
        };
        let mut request = PredictionRequest::new(state.revision, input);
        request.output = binding.output;
        state.pending = Some(Job {
            provider: Arc::clone(&binding.provider),
            revision: state.revision,
            ready_at: Instant::now() + debounce,
            request,
        });
        wake.notify_one();
        true
    }

    pub fn cancel(&self) {
        self.invalidate(false);
    }

    pub fn retire(&self) {
        self.invalidate(true);
    }

    fn invalidate(&self, retire: bool) {
        let Some((lock, wake)) = self.mailbox.as_deref() else {
            return;
        };
        let mut state = lock.lock().unwrap_or_else(|error| error.into_inner());
        state.invalidate();
        if retire && state.worker == WorkerState::Running {
            // Release the old provider's thread-local resources even when
            // another provider is configured before this thread wakes.
            state.worker = WorkerState::Retiring;
        }
        wake.notify_one();
    }

    pub(super) fn take_result(&self) -> Option<Result<PredictionBatch, PredictionError>> {
        let mut state = self
            .mailbox
            .as_ref()?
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
        // Do not join an in-flight call on the UI/IBus thread.
        self.retire();
    }
}
