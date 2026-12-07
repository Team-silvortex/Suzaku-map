//! One bounded background worker for an assistant owner.
//!
//! Retiring a session cancels acceptance immediately. A noncooperative adapter
//! still occupies this worker until it returns; no replacement worker or extra
//! request is spawned while it is occupied.

use super::{
    AssistantCancellation, AssistantCompletion, AssistantConfig, AssistantError, AssistantMessage,
    AssistantProvider, AssistantResponse, AssistantSession, AssistantTask,
};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{
    Arc,
    mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
};
use std::thread::{self, JoinHandle};

pub type AssistantProviderFactory =
    dyn Fn(&AssistantConfig) -> Result<Box<dyn AssistantProvider>, AssistantError> + Send + Sync;

struct Job {
    config: AssistantConfig,
    task: AssistantTask,
}

/// A nonblocking controller. Only the worker invokes the injected factory or
/// provider. Completed replies enter history only through an explicit `poll`.
pub struct AssistantRuntime {
    session: AssistantSession,
    jobs: Option<SyncSender<Job>>,
    completions: Receiver<AssistantCompletion>,
    running: Option<AssistantCancellation>,
    worker: Option<JoinHandle<()>>,
}

impl AssistantRuntime {
    pub fn new(
        config: AssistantConfig,
        factory: Arc<AssistantProviderFactory>,
    ) -> Result<Self, AssistantError> {
        let session = AssistantSession::new(config)?;
        let (jobs, queued) = mpsc::sync_channel::<Job>(1);
        let (completed, completions) = mpsc::sync_channel(1);
        let worker = thread::Builder::new()
            .name("suzaku-assistant".into())
            .spawn(move || {
                while let Ok(job) = queued.recv() {
                    let cancellation = job.task.cancellation.clone();
                    // Injected code may panic. Never inspect or return its payload.
                    // The process's own panic hook remains under its owner's control.
                    let result = catch_unwind(AssertUnwindSafe(|| {
                        cancellation.check()?;
                        let provider = factory(&job.config)?;
                        cancellation.check()?;
                        job.task.run(provider.as_ref()).result
                    }))
                    .unwrap_or(Err(AssistantError::ProviderUnavailable));
                    if completed
                        .send(AssistantCompletion {
                            cancellation,
                            result,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .map_err(|_| AssistantError::ProviderUnavailable)?;
        Ok(Self {
            session,
            jobs: Some(jobs),
            completions,
            running: None,
            worker: Some(worker),
        })
    }

    pub fn config(&self) -> &AssistantConfig {
        self.session.config()
    }

    pub fn history(&self) -> &[AssistantMessage] {
        self.session.history()
    }

    /// Whether this session still accepts a result from its pending request.
    pub fn is_pending(&self) -> bool {
        self.session.is_pending()
    }

    /// Includes retired work and completed work that has not yet been polled.
    pub fn is_busy(&self) -> bool {
        self.running.is_some()
    }

    pub fn begin(&mut self, text: &str) -> Result<(), AssistantError> {
        if self.is_busy() {
            return Err(AssistantError::Busy);
        }
        let sender = self
            .jobs
            .as_ref()
            .ok_or(AssistantError::ProviderUnavailable)?;
        let task = self.session.begin(text)?;
        let cancellation = task.cancellation.clone();
        let job = Job {
            config: self.session.config().clone(),
            task,
        };
        match sender.try_send(job) {
            Ok(()) => {
                self.running = Some(cancellation);
                Ok(())
            }
            Err(error) => {
                self.session.cancel();
                Err(match error {
                    TrySendError::Full(_) => AssistantError::Busy,
                    TrySendError::Disconnected(_) => AssistantError::ProviderUnavailable,
                })
            }
        }
    }

    /// Report an expired task even if its adapter has not returned. Retiring
    /// acceptance signals cancellation, but does not free the worker slot; a
    /// later completion only drains it and cannot report a second outcome.
    pub fn poll(&mut self) -> Option<Result<AssistantResponse, AssistantError>> {
        let completion = match self.completions.try_recv() {
            Ok(completion) => completion,
            Err(TryRecvError::Empty) => {
                let pending = self.session.pending.as_ref()?;
                let error = pending.cancellation.check().err()?;
                self.session.cancel();
                return Some(Err(error));
            }
            Err(TryRecvError::Disconnected) => AssistantCompletion {
                cancellation: self.running.take()?,
                result: Err(AssistantError::ProviderUnavailable),
            },
        };
        self.running = None;
        match self.session.finish(completion) {
            Err(AssistantError::StaleResult) => None,
            result => Some(result),
        }
    }

    pub fn cancel(&mut self) {
        self.session.cancel();
    }

    pub fn clear(&mut self) {
        self.session.clear();
    }

    pub fn set_config(&mut self, config: AssistantConfig) -> Result<(), AssistantError> {
        self.session.set_config(config)
    }
}

impl Drop for AssistantRuntime {
    fn drop(&mut self) {
        self.session.cancel();
        // Disconnect idle workers and detach busy workers: a provider is never
        // joined from the UI/owner thread, even when it ignores cancellation.
        self.jobs.take();
        self.worker.take();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assistant::{AssistantRequest, PROTOCOL_VERSION};
    use crate::model::{ModelConnection, ModelProtocol, ModelProviderConfig, ModelScope};
    use std::sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc::{RecvTimeoutError, Sender},
    };
    use std::time::{Duration, Instant};

    fn config() -> AssistantConfig {
        AssistantConfig {
            enabled: true,
            connection: Some(ModelConnection::from(&ModelProviderConfig::default())),
            ..Default::default()
        }
    }

    fn cloud_config() -> AssistantConfig {
        AssistantConfig {
            enabled: true,
            cloud_consent: true,
            connection: Some(ModelConnection {
                scope: ModelScope::Cloud,
                protocol: ModelProtocol::ChatCompletions,
                endpoint: "https://assistant.example/chat/completions".into(),
                model: "synthetic-model".into(),
                api_key_env: None,
            }),
            ..Default::default()
        }
    }

    fn response(request: &AssistantRequest, message: String) -> AssistantResponse {
        AssistantResponse {
            version: PROTOCOL_VERSION,
            request_id: request.request_id,
            message,
            proposal: None,
        }
    }

    struct Started {
        thread: thread::ThreadId,
        request: AssistantRequest,
        cancellation: AssistantCancellation,
    }

    struct ControlledProvider {
        connection: ModelConnection,
        started: Sender<Started>,
        replies: Arc<Mutex<Receiver<Result<String, AssistantError>>>>,
    }

    impl AssistantProvider for ControlledProvider {
        fn connection(&self) -> &ModelConnection {
            &self.connection
        }

        fn respond(
            &self,
            request: &AssistantRequest,
            cancellation: &AssistantCancellation,
        ) -> Result<AssistantResponse, AssistantError> {
            self.started
                .send(Started {
                    thread: thread::current().id(),
                    request: request.clone(),
                    cancellation: cancellation.clone(),
                })
                .map_err(|_| AssistantError::ProviderUnavailable)?;
            let message = self
                .replies
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(3))
                .map_err(|_| AssistantError::ProviderUnavailable)??;
            Ok(response(request, message))
        }
    }

    struct Fixture {
        runtime: AssistantRuntime,
        started: Receiver<Started>,
        replies: Sender<Result<String, AssistantError>>,
        factories: Arc<Mutex<Vec<thread::ThreadId>>>,
    }

    fn controlled(config: AssistantConfig) -> Fixture {
        let (started, receive_started) = mpsc::channel();
        let (replies, receive_replies) = mpsc::channel();
        let receive_replies = Arc::new(Mutex::new(receive_replies));
        let factories = Arc::new(Mutex::new(vec![]));
        let observed = factories.clone();
        let factory = Arc::new(move |config: &AssistantConfig| {
            observed.lock().unwrap().push(thread::current().id());
            Ok(Box::new(ControlledProvider {
                connection: config.connection.as_ref().unwrap().clone(),
                started: started.clone(),
                replies: receive_replies.clone(),
            }) as Box<dyn AssistantProvider>)
        });
        Fixture {
            runtime: AssistantRuntime::new(config, factory).unwrap(),
            started: receive_started,
            replies,
            factories,
        }
    }

    fn wait_for_idle(
        runtime: &mut AssistantRuntime,
    ) -> Option<Result<AssistantResponse, AssistantError>> {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let result = runtime.poll();
            if !runtime.is_busy() {
                return result;
            }
            assert!(Instant::now() < deadline, "synthetic worker did not settle");
            thread::sleep(Duration::from_millis(1));
        }
    }

    fn started(fixture: &Fixture) -> Started {
        fixture
            .started
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
    }

    fn reply(fixture: &Fixture, value: Result<&str, AssistantError>) {
        assert!(fixture.replies.send(value.map(str::to_owned)).is_ok());
    }

    fn finish(fixture: &mut Fixture, user: &str, message: &str) -> AssistantResponse {
        fixture.runtime.begin(user).unwrap();
        started(fixture);
        reply(fixture, Ok(message));
        wait_for_idle(&mut fixture.runtime).unwrap().unwrap()
    }

    #[test]
    fn factory_and_provider_run_only_on_one_reused_background_thread() {
        let owner = thread::current().id();
        let mut fixture = controlled(config());
        assert!(fixture.factories.lock().unwrap().is_empty());
        fixture.runtime.begin("first explicit question").unwrap();
        let first = started(&fixture);
        assert_ne!(first.thread, owner);
        assert_eq!(first.request.messages.len(), 1);
        assert_eq!(first.request.messages[0].text, "first explicit question");
        assert!(fixture.runtime.history().is_empty());
        assert!(fixture.runtime.is_pending());
        assert!(fixture.runtime.is_busy());
        assert!(fixture.runtime.poll().is_none());
        reply(&fixture, Ok("first answer"));
        assert_eq!(
            wait_for_idle(&mut fixture.runtime)
                .unwrap()
                .unwrap()
                .message,
            "first answer"
        );
        fixture.runtime.begin("follow up").unwrap();
        let second = started(&fixture);
        assert_eq!(first.thread, second.thread);
        assert_eq!(second.request.messages.len(), 3);
        assert_eq!(second.request.messages[1].text, "first answer");
        reply(&fixture, Ok("second answer"));
        wait_for_idle(&mut fixture.runtime).unwrap().unwrap();
        assert_eq!(fixture.runtime.history().len(), 4);
        let factories = fixture.factories.lock().unwrap();
        assert_eq!(factories.len(), 2);
        assert!(factories.iter().all(|id| *id == first.thread));
    }

    #[test]
    fn cancel_retires_acceptance_but_does_not_queue_or_spawn_replacement_work() {
        let mut fixture = controlled(config());
        fixture.runtime.begin("old task").unwrap();
        let old = started(&fixture);
        assert!(matches!(
            fixture.runtime.begin("second"),
            Err(AssistantError::Busy)
        ));
        fixture.runtime.cancel();
        assert!(!fixture.runtime.is_pending());
        assert!(fixture.runtime.is_busy());
        assert!(matches!(
            old.cancellation.check(),
            Err(AssistantError::Cancelled)
        ));
        for _ in 0..20 {
            assert!(matches!(
                fixture.runtime.begin("replacement"),
                Err(AssistantError::Busy)
            ));
        }
        assert_eq!(fixture.factories.lock().unwrap().len(), 1);
        assert!(matches!(
            fixture.started.try_recv(),
            Err(mpsc::TryRecvError::Empty)
        ));
        reply(&fixture, Ok("late answer"));
        assert!(wait_for_idle(&mut fixture.runtime).is_none());
        assert!(fixture.runtime.history().is_empty());
        fixture.runtime.begin("replacement").unwrap();
        let replacement = started(&fixture);
        assert_eq!(old.thread, replacement.thread);
        assert_eq!(replacement.request.messages.len(), 1);
        reply(&fixture, Ok("accepted answer"));
        wait_for_idle(&mut fixture.runtime).unwrap().unwrap();
        assert_eq!(fixture.runtime.history()[0].text, "replacement");
    }

    #[test]
    fn clear_ignores_late_success_and_failure_and_keeps_new_history_clean() {
        for failure in [false, true] {
            let mut fixture = controlled(config());
            finish(&mut fixture, "accepted", "answer");
            fixture.runtime.begin("old pending").unwrap();
            started(&fixture);
            fixture.runtime.clear();
            assert!(fixture.runtime.history().is_empty());
            assert!(fixture.runtime.is_busy());
            reply(
                &fixture,
                if failure {
                    Err(AssistantError::ProviderUnavailable)
                } else {
                    Ok("late answer")
                },
            );
            assert!(wait_for_idle(&mut fixture.runtime).is_none());
            assert!(fixture.runtime.history().is_empty());
            finish(&mut fixture, "new question", "new answer");
            assert_eq!(fixture.runtime.history().len(), 2);
            assert_eq!(fixture.runtime.history()[0].text, "new question");
        }
    }

    #[test]
    fn configuration_changes_immediately_retire_old_results_without_extra_work() {
        for change in ["enabled", "consent", "connection", "policy"] {
            for failure in [false, true] {
                let mut fixture = controlled(cloud_config());
                finish(&mut fixture, "accepted", "answer");
                fixture.runtime.begin("old pending").unwrap();
                let old = started(&fixture);
                let mut replacement = fixture.runtime.config().clone();
                match change {
                    "enabled" => replacement.enabled = false,
                    "consent" => replacement.cloud_consent = false,
                    "connection" => {
                        replacement.connection.as_mut().unwrap().model = "another-model".into()
                    }
                    "policy" => replacement.policy.max_tokens += 1,
                    _ => unreachable!(),
                }
                fixture.runtime.set_config(replacement).unwrap();
                assert!(fixture.runtime.history().is_empty());
                assert!(!fixture.runtime.is_pending());
                assert!(fixture.runtime.is_busy());
                assert!(matches!(
                    old.cancellation.check(),
                    Err(AssistantError::Cancelled)
                ));
                assert!(matches!(
                    fixture.runtime.begin("not queued"),
                    Err(AssistantError::Busy)
                ));
                reply(
                    &fixture,
                    if failure {
                        Err(AssistantError::ProviderUnavailable)
                    } else {
                        Ok("late")
                    },
                );
                assert!(wait_for_idle(&mut fixture.runtime).is_none());
                if change == "connection" {
                    assert!(!fixture.runtime.config().cloud_consent);
                    assert!(matches!(
                        fixture.runtime.begin("needs consent"),
                        Err(AssistantError::CloudConsentRequired)
                    ));
                }
                let mut replacement = fixture.runtime.config().clone();
                replacement.enabled = true;
                replacement.cloud_consent = true;
                fixture.runtime.set_config(replacement).unwrap();
                finish(&mut fixture, "new question", "new answer");
                assert_eq!(fixture.runtime.history().len(), 2);
                assert_eq!(fixture.factories.lock().unwrap().len(), 3);
            }
        }
    }

    #[test]
    fn unchanged_and_invalid_configuration_leave_active_work_intact() {
        let mut fixture = controlled(config());
        fixture.runtime.begin("pending").unwrap();
        let active = started(&fixture);
        let original = fixture.runtime.config().clone();
        fixture.runtime.set_config(original.clone()).unwrap();
        let mut invalid = original.clone();
        invalid.policy.timeout_ms = 0;
        assert!(matches!(
            fixture.runtime.set_config(invalid),
            Err(AssistantError::InvalidConfiguration)
        ));
        assert!(fixture.runtime.config() == &original);
        assert!(fixture.runtime.is_pending());
        assert!(active.cancellation.check().is_ok());
        reply(&fixture, Ok("accepted"));
        wait_for_idle(&mut fixture.runtime).unwrap().unwrap();
        assert_eq!(fixture.runtime.history()[0].text, "pending");
    }

    struct ImmediateProvider {
        connection: ModelConnection,
        calls: Arc<AtomicUsize>,
        panic: bool,
    }

    impl AssistantProvider for ImmediateProvider {
        fn connection(&self) -> &ModelConnection {
            &self.connection
        }
        fn respond(
            &self,
            request: &AssistantRequest,
            _: &AssistantCancellation,
        ) -> Result<AssistantResponse, AssistantError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            assert!(!self.panic, "synthetic provider panic");
            Ok(response(request, "synthetic answer".into()))
        }
    }

    #[test]
    fn cancellation_while_factory_is_blocked_never_calls_the_constructed_provider() {
        let (entered, receive_entered) = mpsc::channel();
        let (release, receive_release) = mpsc::channel();
        let receive_release = Mutex::new(receive_release);
        let calls = Arc::new(AtomicUsize::new(0));
        let observed = calls.clone();
        let factory = Arc::new(move |config: &AssistantConfig| {
            assert!(entered.send(()).is_ok());
            receive_release
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(3))
                .unwrap();
            Ok(Box::new(ImmediateProvider {
                connection: config.connection.as_ref().unwrap().clone(),
                calls: observed.clone(),
                panic: false,
            }) as Box<dyn AssistantProvider>)
        });
        let mut runtime = AssistantRuntime::new(config(), factory).unwrap();
        runtime.begin("cancel construction").unwrap();
        receive_entered
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        runtime.cancel();
        assert!(runtime.is_busy());
        assert!(release.send(()).is_ok());
        assert!(wait_for_idle(&mut runtime).is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(runtime.history().is_empty());
    }

    #[test]
    fn factory_errors_release_the_slot_and_a_later_request_can_succeed() {
        let factories = Arc::new(AtomicUsize::new(0));
        let observed = factories.clone();
        let calls = Arc::new(AtomicUsize::new(0));
        let observed_calls = calls.clone();
        let factory = Arc::new(move |config: &AssistantConfig| {
            if observed.fetch_add(1, Ordering::SeqCst) == 0 {
                return Err(AssistantError::ProviderUnavailable);
            }
            Ok(Box::new(ImmediateProvider {
                connection: config.connection.as_ref().unwrap().clone(),
                calls: observed_calls.clone(),
                panic: false,
            }) as Box<dyn AssistantProvider>)
        });
        let mut runtime = AssistantRuntime::new(config(), factory).unwrap();
        runtime.begin("first request").unwrap();
        assert!(matches!(
            wait_for_idle(&mut runtime),
            Some(Err(AssistantError::ProviderUnavailable))
        ));
        assert!(!runtime.is_pending());
        assert!(runtime.history().is_empty());
        runtime.begin("second request").unwrap();
        assert_eq!(
            wait_for_idle(&mut runtime).unwrap().unwrap().message,
            "synthetic answer"
        );
        assert_eq!(factories.load(Ordering::SeqCst), 2);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(runtime.history()[0].text, "second request");
    }

    #[test]
    fn factory_and_provider_panics_return_a_fixed_error_and_the_worker_recovers() {
        for panic_in_factory in [false, true] {
            let factories = Arc::new(AtomicUsize::new(0));
            let observed = factories.clone();
            let calls = Arc::new(AtomicUsize::new(0));
            let factory = Arc::new(move |config: &AssistantConfig| {
                let first = observed.fetch_add(1, Ordering::SeqCst) == 0;
                assert!(!(first && panic_in_factory), "synthetic factory panic");
                Ok(Box::new(ImmediateProvider {
                    connection: config.connection.as_ref().unwrap().clone(),
                    calls: calls.clone(),
                    panic: first && !panic_in_factory,
                }) as Box<dyn AssistantProvider>)
            });
            let mut runtime = AssistantRuntime::new(config(), factory).unwrap();
            runtime.begin("synthetic first question").unwrap();
            let result = wait_for_idle(&mut runtime).unwrap();
            assert!(matches!(result, Err(AssistantError::ProviderUnavailable)));
            assert!(!runtime.is_pending());
            assert!(runtime.history().is_empty());
            runtime.begin("synthetic second question").unwrap();
            wait_for_idle(&mut runtime).unwrap().unwrap();
            assert_eq!(runtime.history()[0].text, "synthetic second question");
            assert_eq!(factories.load(Ordering::SeqCst), 2);
        }
    }

    #[test]
    fn deadline_reports_once_before_a_blocked_provider_drains() {
        for late_reply in [Ok("late answer"), Err(AssistantError::ProviderUnavailable)] {
            let mut config = config();
            config.policy.timeout_ms = 100;
            let mut fixture = controlled(config);
            finish(&mut fixture, "accepted question", "accepted answer");
            fixture.runtime.begin("expiring question").unwrap();
            let active = started(&fixture);
            let deadline = active.cancellation.0.deadline;
            thread::sleep(
                deadline.saturating_duration_since(Instant::now()) + Duration::from_millis(1),
            );

            // The channel gate still holds the adapter. Timeout must be owned
            // by the caller, not deferred until a noncooperative adapter exits.
            let result = fixture.runtime.poll();
            let pending = fixture.runtime.is_pending();
            let busy = fixture.runtime.is_busy();
            let signalled = active.cancellation.check();
            let repeated = fixture.runtime.poll();
            let replacement = fixture.runtime.begin("must not queue");
            // Release before asserting so a failed regression never strands
            // the synthetic adapter or relies on its three-second safety bound.
            reply(&fixture, late_reply);
            assert!(matches!(result, Some(Err(AssistantError::Timeout))));
            assert!(!pending);
            assert!(busy);
            assert_eq!(signalled, Err(AssistantError::Cancelled));
            assert!(repeated.is_none());
            assert_eq!(replacement, Err(AssistantError::Busy));
            assert_eq!(fixture.factories.lock().unwrap().len(), 2);
            assert!(wait_for_idle(&mut fixture.runtime).is_none());
            assert_eq!(fixture.runtime.history().len(), 2);
            assert_eq!(fixture.runtime.history()[0].text, "accepted question");
            assert_eq!(fixture.runtime.history()[1].text, "accepted answer");
            finish(&mut fixture, "fresh question", "fresh answer");
            assert_eq!(fixture.runtime.history().len(), 4);
            assert_eq!(fixture.runtime.history()[2].text, "fresh question");
        }
    }

    #[test]
    fn retired_sessions_do_not_report_timeout_while_the_worker_drains() {
        for retire in ["cancel", "clear", "connection"] {
            let mut config = config();
            config.policy.timeout_ms = 100;
            let mut fixture = controlled(config);
            fixture.runtime.begin("retired question").unwrap();
            let active = started(&fixture);
            match retire {
                "cancel" => fixture.runtime.cancel(),
                "clear" => fixture.runtime.clear(),
                _ => {
                    let mut replacement = fixture.runtime.config().clone();
                    replacement.connection.as_mut().unwrap().model = "replacement".into();
                    fixture.runtime.set_config(replacement).unwrap();
                }
            }
            thread::sleep(
                active
                    .cancellation
                    .0
                    .deadline
                    .saturating_duration_since(Instant::now())
                    + Duration::from_millis(1),
            );
            let result = fixture.runtime.poll();
            let busy = fixture.runtime.is_busy();
            reply(&fixture, Ok("retired answer"));
            assert!(result.is_none());
            assert!(busy);
            assert!(!fixture.runtime.is_pending());
            assert!(wait_for_idle(&mut fixture.runtime).is_none());
            assert!(fixture.runtime.history().is_empty());
        }
    }

    #[test]
    fn factory_wait_counts_against_deadline_and_expired_work_never_calls_provider() {
        let (entered, receive_entered) = mpsc::channel();
        let (release, receive_release) = mpsc::channel();
        let receive_release = Mutex::new(receive_release);
        let calls = Arc::new(AtomicUsize::new(0));
        let observed = calls.clone();
        let factory = Arc::new(move |config: &AssistantConfig| {
            assert!(entered.send(()).is_ok());
            receive_release
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(3))
                .unwrap();
            Ok(Box::new(ImmediateProvider {
                connection: config.connection.as_ref().unwrap().clone(),
                calls: observed.clone(),
                panic: false,
            }) as Box<dyn AssistantProvider>)
        });
        let mut config = config();
        config.policy.timeout_ms = 100;
        let mut runtime = AssistantRuntime::new(config, factory).unwrap();
        runtime.begin("expire during construction").unwrap();
        receive_entered
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        let deadline = runtime.running.as_ref().unwrap().0.deadline;
        thread::sleep(
            deadline.saturating_duration_since(Instant::now()) + Duration::from_millis(1),
        );
        let result = runtime.poll();
        let pending = runtime.is_pending();
        let busy = runtime.is_busy();
        assert!(release.send(()).is_ok());
        assert!(matches!(result, Some(Err(AssistantError::Timeout))));
        assert!(!pending);
        assert!(busy);
        assert!(wait_for_idle(&mut runtime).is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(!runtime.is_pending());
        assert!(runtime.history().is_empty());
    }

    #[test]
    fn drop_cancels_without_waiting_for_a_noncooperative_provider() {
        let mut fixture = controlled(config());
        fixture.runtime.begin("noncooperative task").unwrap();
        let active = started(&fixture);
        let (dropped, receive_dropped) = mpsc::channel();
        let replies = fixture.replies.clone();
        let owner = thread::spawn(move || {
            drop(fixture.runtime);
            assert!(dropped.send(()).is_ok());
        });
        let result = receive_dropped.recv_timeout(Duration::from_secs(1));
        // Always release the synthetic provider, including on a failed assertion.
        assert!(replies.send(Ok("late synthetic answer".into())).is_ok());
        owner.join().unwrap();
        assert!(!matches!(result, Err(RecvTimeoutError::Timeout)));
        assert!(result.is_ok());
        assert!(matches!(
            active.cancellation.check(),
            Err(AssistantError::Cancelled)
        ));
    }

    #[test]
    fn idle_worker_terminates_when_owner_is_dropped() {
        let mut fixture = controlled(config());
        let worker = fixture.runtime.worker.take().unwrap();
        drop(fixture.runtime);
        let deadline = Instant::now() + Duration::from_secs(1);
        while !worker.is_finished() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(1));
        }
        assert!(worker.is_finished());
        worker.join().unwrap();
        assert!(fixture.factories.lock().unwrap().is_empty());
    }

    #[test]
    fn invalid_requests_never_schedule_factory_work() {
        let mut fixture = controlled(config());
        assert!(matches!(
            fixture.runtime.begin(""),
            Err(AssistantError::InvalidRequest)
        ));
        assert!(!fixture.runtime.is_busy());
        assert!(!fixture.runtime.is_pending());
        let mut disabled = fixture.runtime.config().clone();
        disabled.enabled = false;
        fixture.runtime.set_config(disabled).unwrap();
        assert!(matches!(
            fixture.runtime.begin("question"),
            Err(AssistantError::Disabled)
        ));
        assert!(fixture.factories.lock().unwrap().is_empty());
    }
}
