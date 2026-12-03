//! Explicit Linux owner queue for Lese native operations. Dispatch and poll do
//! not perform socket I/O. One worker executes one typed edit at most once,
//! using its original deadline and the bridge's revocable execution lease.
//!
//! The caller owns the public composition subscription and must feed every
//! update or disconnect. This is not an implicit desktop attachment, script
//! runner or assistant UI. Nothing commits text to the focused application.

use super::native::{NativeOperationBridge, NativeOutcome, PreparedNativeEdit};
use crate::ime::companion::{NativeComposition, NativeOperation};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

const EDIT_TIMEOUT: Duration = Duration::from_millis(350);

pub enum NativeDispatch {
    Read(Value),
    Queued,
}

/// An accepted single-operation result, not an arbitrary subscription update.
/// Intentionally not Debug/Serialize: diagnostics must not log draft contents.
pub struct NativeEditReceipt {
    pub result: Value,
    pub frame: NativeComposition,
}

struct Job {
    ticket: u64,
    frame: NativeComposition,
    operation: NativeOperation,
    cancelled: Arc<AtomicBool>,
    until: Instant,
}

struct Completion {
    ticket: u64,
    receipt: Result<NativeComposition, ()>,
}

struct Pending {
    ticket: u64,
    prepared: PreparedNativeEdit,
    until: Instant,
}

/// One explicitly constructed session, one worker and at most one queued or
/// in-flight edit. The worker does not own grants or publish bridge success.
/// On any unconfirmed execution, the owner must resolve it and explicitly
/// rebind; cancel/revoke/timeout is not evidence that no edit happened.
pub struct NativeSession {
    bridge: NativeOperationBridge,
    sender: Option<SyncSender<Job>>,
    receiver: Receiver<Completion>,
    worker: Option<JoinHandle<()>>,
    pending: Option<Pending>,
    ticket: u64,
}

impl NativeSession {
    /// Spawns an idle worker but connects only for an explicitly dispatched
    /// edit. Never reads ambient socket paths, personal settings or credentials.
    pub fn new_at(
        path: &Path,
        frame: &NativeComposition,
        grants: &[String],
    ) -> Result<Self, &'static str> {
        Self::with_executor(
            path,
            frame,
            grants,
            crate::platform::linux_ime_sync::send_native_edit_before,
        )
    }

    fn with_executor(
        path: &Path,
        frame: &NativeComposition,
        grants: &[String],
        mut execute: impl FnMut(
            &Path,
            &NativeComposition,
            &NativeOperation,
            &AtomicBool,
            Instant,
        ) -> Result<NativeComposition, String>
        + Send
        + 'static,
    ) -> Result<Self, &'static str> {
        if !path.is_absolute() {
            return Err("native_socket_path_not_absolute");
        }
        let bridge = NativeOperationBridge::new(frame, grants)?;
        let path = PathBuf::from(path);
        let (sender, requests) = mpsc::sync_channel::<Job>(1);
        let (results, receiver) = mpsc::sync_channel(1);
        let worker = std::thread::Builder::new()
            .name("suzaku-lese-edits".into())
            .spawn(move || {
                while let Ok(job) = requests.recv() {
                    let receipt =
                        if job.cancelled.load(Ordering::Acquire) || Instant::now() >= job.until {
                            Err(())
                        } else {
                            execute(&path, &job.frame, &job.operation, &job.cancelled, job.until)
                                // Raw transport errors are not diagnostics: retain no
                                // endpoint, body or draft text from their contents.
                                .map_err(|_| ())
                        };
                    if results
                        .try_send(Completion {
                            ticket: job.ticket,
                            receipt,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .map_err(|_| "native_worker_unavailable")?;
        Ok(Self {
            bridge,
            sender: Some(sender),
            receiver,
            worker: Some(worker),
            pending: None,
            ticket: 0,
        })
    }

    /// Called by the owner for every authoritative subscription/focus/privacy
    /// update. A state update can cancel a lease, never confirm an edit.
    pub fn observe_frame(&mut self, frame: &NativeComposition) -> Result<(), &'static str> {
        self.bridge.observe_frame(frame)
    }

    pub fn set_grants(&mut self, grants: &[String]) -> Result<(), &'static str> {
        self.bridge.set_grants(grants)
    }

    /// For disconnect, explicit cancellation or loss of trusted owner state.
    /// The worker checks this same lease before connecting/writing/waiting.
    pub fn cancel(&mut self) {
        self.bridge.mark_uncertain();
    }

    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    pub fn is_uncertain(&self) -> bool {
        self.bridge.is_uncertain()
    }

    /// Recovery cannot overlap an old worker, even if its authority has already
    /// been revoked. Poll/drain the completion, account for the effect, rebind.
    pub fn rebind(&mut self, frame: &NativeComposition) -> Result<(), &'static str> {
        if self.pending.is_some() {
            return Err("native_operation_pending");
        }
        self.bridge.rebind(frame)
    }

    pub fn dispatch(
        &mut self,
        name: &str,
        arguments: &Value,
        frame: &NativeComposition,
    ) -> Result<NativeDispatch, &'static str> {
        self.dispatch_before(name, arguments, frame, Instant::now() + EDIT_TIMEOUT)
    }

    fn dispatch_before(
        &mut self,
        name: &str,
        arguments: &Value,
        frame: &NativeComposition,
        until: Instant,
    ) -> Result<NativeDispatch, &'static str> {
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| Instant::now() >= pending.until)
        {
            self.cancel();
        }
        // Observe even while single-flight rejects further work; otherwise a
        // focus/privacy update could be hidden behind the busy state.
        self.bridge.observe_frame(frame)?;
        if self.pending.is_some() {
            return Err("native_operation_pending");
        }
        match self.bridge.dispatch(name, arguments, frame)? {
            NativeOutcome::Read(value) => Ok(NativeDispatch::Read(value)),
            NativeOutcome::Edit(prepared) => {
                let Some(ticket) = self.ticket.checked_add(1) else {
                    self.cancel();
                    return Err("native_ticket_exhausted");
                };
                if Instant::now() >= until {
                    self.cancel();
                    return Err("native_edit_unconfirmed");
                }
                let job = Job {
                    ticket,
                    frame: frame.clone(),
                    operation: prepared.operation().clone(),
                    cancelled: prepared.cancellation(),
                    until,
                };
                if self
                    .sender
                    .as_ref()
                    .ok_or("native_worker_unavailable")?
                    .try_send(job)
                    .is_err()
                {
                    self.cancel();
                    return Err("native_worker_unavailable");
                }
                self.ticket = ticket;
                self.pending = Some(Pending {
                    ticket,
                    prepared,
                    until,
                });
                Ok(NativeDispatch::Queued)
            }
        }
    }

    /// Nonblocking owner-side completion. The original deadline includes queue
    /// and owner acceptance time. Even a positive reply is discarded after
    /// revoke/cancel/focus change/timeout; none of these imply no side effect.
    pub fn poll(&mut self) -> Result<Option<NativeEditReceipt>, &'static str> {
        let completion = match self.receiver.try_recv() {
            Ok(completion) => completion,
            Err(TryRecvError::Empty) => {
                if self
                    .pending
                    .as_ref()
                    .is_some_and(|pending| Instant::now() >= pending.until)
                {
                    self.cancel();
                    return Err("native_edit_unconfirmed");
                }
                return Ok(None);
            }
            Err(TryRecvError::Disconnected) => {
                self.cancel();
                self.pending = None;
                return Err("native_worker_unavailable");
            }
        };
        if self.pending.as_ref().map(|pending| pending.ticket) != Some(completion.ticket) {
            self.cancel();
            return Err("native_completion_mismatch");
        }
        let pending = self.pending.take().unwrap();
        if pending.prepared.cancellation().load(Ordering::Acquire)
            || Instant::now() >= pending.until
        {
            self.cancel();
            return Err("native_edit_unconfirmed");
        }
        let frame = match completion.receipt {
            Ok(frame) => frame,
            Err(()) => {
                self.cancel();
                return Err("native_edit_unconfirmed");
            }
        };
        let result = self.bridge.accept(&pending.prepared, &frame)?;
        Ok(Some(NativeEditReceipt { result, frame }))
    }
}

impl Drop for NativeSession {
    fn drop(&mut self) {
        self.cancel();
        // Close recv as well as cancelling the lease. Idle workers wake on
        // sender closure; active transport has bounded cancellable polling.
        self.sender.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
#[path = "native_session_tests.rs"]
mod tests;
