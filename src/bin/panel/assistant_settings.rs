//! Single-flight settings I/O, independent of both the UI and model workers.
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::time::Duration;
use suzaku_map::assistant::{AssistantConfig, AssistantConfigStore, AssistantStorageError};

pub(super) enum Operation {
    Load,
    Save(AssistantConfig),
    Clear,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Load,
    Save,
    Clear,
}

pub(super) struct Completion {
    pub kind: Kind,
    pub result: Result<Option<AssistantConfig>, AssistantStorageError>,
}

pub(super) struct AssistantSettings {
    jobs: SyncSender<Operation>,
    results: Receiver<Completion>,
    pending: Option<Kind>,
    status: &'static str,
}

impl AssistantSettings {
    pub fn start() -> Result<Self, AssistantStorageError> {
        Self::with_store(AssistantConfigStore::current)
    }

    fn with_store(
        mut factory: impl FnMut() -> Result<AssistantConfigStore, AssistantStorageError>
        + Send
        + 'static,
    ) -> Result<Self, AssistantStorageError> {
        let (jobs, requests) = mpsc::sync_channel::<Operation>(1);
        let (sender, results) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("suzaku-assistant-settings".into())
            .spawn(move || {
                let mut store = Err(AssistantStorageError::Unavailable);
                while let Ok(operation) = requests.recv() {
                    let kind = operation.kind();
                    // Only Load may retry unresolved storage. Save/Clear must
                    // never implicitly observe a file and acquire write authority.
                    // Once resolved, retain the path and byte-conflict baseline
                    // even when loading or writing that store fails.
                    if kind == Kind::Load && store.is_err() {
                        store = factory();
                    }
                    let result = match &store {
                        Ok(store) => match operation {
                            Operation::Load => store.load(),
                            Operation::Save(config) => store.save(&config).map(|()| None),
                            Operation::Clear => store.clear().map(|()| None),
                        },
                        Err(error) => Err(*error),
                    };
                    if sender.send(Completion { kind, result }).is_err() {
                        break;
                    }
                }
            })
            .map_err(|_| AssistantStorageError::Unavailable)?;
        let mut worker = Self {
            jobs,
            results,
            pending: None,
            status: "Assistant settings not loaded",
        };
        worker.submit(Operation::Load)?;
        Ok(worker)
    }

    pub fn is_busy(&self) -> bool {
        self.pending.is_some()
    }

    pub fn status(&self) -> &'static str {
        self.status
    }

    pub fn submit(&mut self, operation: Operation) -> Result<(), AssistantStorageError> {
        if self.is_busy() {
            return Err(AssistantStorageError::Busy);
        }
        let kind = operation.kind();
        self.jobs.try_send(operation).map_err(|_| {
            self.status = error_status(AssistantStorageError::Unavailable);
            AssistantStorageError::Unavailable
        })?;
        self.pending = Some(kind);
        self.status = match kind {
            Kind::Load => "Loading assistant settings",
            Kind::Save => "Saving assistant settings",
            Kind::Clear => "Clearing assistant settings",
        };
        Ok(())
    }

    pub fn poll(&mut self) -> Option<Completion> {
        self.pending?;
        match self.results.try_recv() {
            Ok(completion) => Some(self.accept(completion)),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(self.disconnected()),
        }
    }

    /// Only called after the event loop exits: normal quit gives an outstanding
    /// bounded file operation a chance to finish, without hanging shutdown.
    /// Forced process termination still cannot promise a durable new value.
    pub fn finish(&mut self, timeout: Duration) -> bool {
        if !self.is_busy() {
            return true;
        }
        match self.results.recv_timeout(timeout) {
            Ok(completion) => self.accept(completion).result.is_ok(),
            Err(mpsc::RecvTimeoutError::Timeout) => false,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                self.disconnected();
                false
            }
        }
    }

    fn disconnected(&mut self) -> Completion {
        self.accept(Completion {
            kind: self.pending.unwrap(),
            result: Err(AssistantStorageError::Unavailable),
        })
    }

    fn accept(&mut self, completion: Completion) -> Completion {
        self.pending = None;
        self.status = match &completion.result {
            Ok(config) => match completion.kind {
                Kind::Load if config.is_none() => "No saved assistant settings",
                Kind::Load => "Assistant settings loaded",
                Kind::Save => "Assistant settings saved",
                Kind::Clear => "Assistant settings cleared",
            },
            Err(AssistantStorageError::Io | AssistantStorageError::Unavailable)
                if completion.kind == Kind::Clear =>
            {
                "Assistant settings clear unconfirmed; check before restarting"
            }
            Err(error) => error_status(*error),
        };
        completion
    }
}

impl Operation {
    fn kind(&self) -> Kind {
        match self {
            Self::Load => Kind::Load,
            Self::Save(_) => Kind::Save,
            Self::Clear => Kind::Clear,
        }
    }
}

fn error_status(error: AssistantStorageError) -> &'static str {
    match error {
        AssistantStorageError::Conflict => "Assistant settings changed elsewhere; reload first",
        AssistantStorageError::Invalid => {
            "Invalid saved assistant settings; clear or repair the file"
        }
        AssistantStorageError::Io => "Assistant settings I/O failed; saved state is unconfirmed",
        _ => "Assistant settings unavailable; changes are not saved",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct Fixture(std::path::PathBuf);
    impl Fixture {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "suzaku-assistant-settings-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let mut directory = std::fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                directory.mode(0o700);
            }
            directory.create(&path).unwrap();
            Self(path)
        }
        fn worker(&self) -> AssistantSettings {
            let path = self.0.join("assistant.json");
            AssistantSettings::with_store(move || AssistantConfigStore::new(path.clone())).unwrap()
        }
        fn write(&self, bytes: &[u8]) {
            use std::io::Write;
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create(true).truncate(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            options
                .open(self.0.join("assistant.json"))
                .unwrap()
                .write_all(bytes)
                .unwrap();
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn wait(worker: &mut AssistantSettings) -> Completion {
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        loop {
            if let Some(completion) = worker.poll() {
                return completion;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn save_restart_reload_clear_are_single_flight_and_acknowledged() {
        let fixture = Fixture::new();
        let mut first = fixture.worker();
        assert!(first.is_busy());
        assert!(matches!(
            first.submit(Operation::Clear),
            Err(AssistantStorageError::Busy)
        ));
        assert!(wait(&mut first).result.unwrap().is_none());
        assert_eq!(first.status(), "No saved assistant settings");
        let config = AssistantConfig::default();
        first.submit(Operation::Save(config.clone())).unwrap();
        assert_eq!(first.status(), "Saving assistant settings");
        wait(&mut first).result.unwrap();
        assert_eq!(first.status(), "Assistant settings saved");
        let mut second = fixture.worker();
        assert!(wait(&mut second).result.unwrap().unwrap() == config);
        assert_eq!(second.status(), "Assistant settings loaded");
        first.submit(Operation::Clear).unwrap();
        assert!(wait(&mut first).result.is_ok());
        assert_eq!(first.status(), "Assistant settings cleared");
        second.submit(Operation::Save(config)).unwrap();
        assert!(matches!(
            wait(&mut second).result,
            Err(AssistantStorageError::Conflict)
        ));
        assert_eq!(
            second.status(),
            "Assistant settings changed elsewhere; reload first"
        );
        second.submit(Operation::Load).unwrap();
        assert!(wait(&mut second).result.unwrap().is_none());
        assert_eq!(second.status(), "No saved assistant settings");
        assert!(!fixture.0.join("assistant.json").exists());
    }

    #[test]
    fn shutdown_waits_for_the_last_save_without_polling_the_ui() {
        let fixture = Fixture::new();
        let mut worker = fixture.worker();
        wait(&mut worker);
        worker
            .submit(Operation::Save(AssistantConfig::default()))
            .unwrap();
        assert!(worker.finish(Duration::from_secs(3)));
        assert!(!worker.is_busy());
        let store = AssistantConfigStore::new(fixture.0.join("assistant.json")).unwrap();
        assert!(store.load().unwrap().is_some());
    }

    #[test]
    fn path_failure_is_redacted_and_never_reported_saved() {
        let mut worker =
            AssistantSettings::with_store(|| Err(AssistantStorageError::Unavailable)).unwrap();
        assert!(matches!(
            wait(&mut worker).result,
            Err(AssistantStorageError::Unavailable)
        ));
        worker
            .submit(Operation::Save(AssistantConfig::default()))
            .unwrap();
        assert!(!worker.finish(Duration::from_secs(3)));
        assert_eq!(
            worker.status(),
            "Assistant settings unavailable; changes are not saved"
        );
    }

    #[test]
    fn initial_path_failure_recovers_only_after_explicit_reload() {
        let fixture = Fixture::new();
        let path = fixture.0.join("assistant.json");
        let calls = Arc::new(AtomicU64::new(0));
        let attempted = calls.clone();
        let target = path.clone();
        let mut worker = AssistantSettings::with_store(move || {
            if attempted.fetch_add(1, Ordering::SeqCst) == 0 {
                Err(AssistantStorageError::Unavailable)
            } else {
                AssistantConfigStore::new(target.clone())
            }
        })
        .unwrap();
        assert!(matches!(
            wait(&mut worker).result,
            Err(AssistantStorageError::Unavailable)
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        for operation in [
            Operation::Save(AssistantConfig::default()),
            Operation::Clear,
        ] {
            worker.submit(operation).unwrap();
            assert!(matches!(
                wait(&mut worker).result,
                Err(AssistantStorageError::Unavailable)
            ));
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            assert!(!path.exists());
        }
        worker.submit(Operation::Load).unwrap();
        assert!(wait(&mut worker).result.unwrap().is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(worker.status(), "No saved assistant settings");
        let config = AssistantConfig::default();
        worker.submit(Operation::Save(config.clone())).unwrap();
        assert!(wait(&mut worker).result.is_ok());
        assert_eq!(worker.status(), "Assistant settings saved");
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        let mut restarted = fixture.worker();
        assert!(wait(&mut restarted).result.unwrap().unwrap() == config);
    }

    #[test]
    fn persistent_path_failure_attempts_once_per_load_without_idle_retries() {
        let calls = Arc::new(AtomicU64::new(0));
        let attempted = calls.clone();
        let mut worker = AssistantSettings::with_store(move || {
            attempted.fetch_add(1, Ordering::SeqCst);
            Err(AssistantStorageError::Unavailable)
        })
        .unwrap();
        for expected in 1..=3 {
            if expected > 1 {
                worker.submit(Operation::Load).unwrap();
            }
            assert!(matches!(
                wait(&mut worker).result,
                Err(AssistantStorageError::Unavailable)
            ));
            assert_eq!(calls.load(Ordering::SeqCst), expected);
            assert!(!worker.is_busy());
            std::thread::sleep(Duration::from_millis(20));
            assert!(worker.poll().is_none());
            assert_eq!(calls.load(Ordering::SeqCst), expected);
        }
    }

    #[test]
    fn resolver_retry_stays_on_the_worker_and_keeps_the_single_flight_barrier() {
        let fixture = Fixture::new();
        let path = fixture.0.join("assistant.json");
        let (started, starts) = mpsc::sync_channel(1);
        let (release, released) = mpsc::sync_channel(1);
        let mut first = true;
        let mut worker = AssistantSettings::with_store(move || {
            if first {
                first = false;
                return Err(AssistantStorageError::Unavailable);
            }
            started.send(()).unwrap();
            released.recv_timeout(Duration::from_secs(3)).unwrap();
            AssistantConfigStore::new(path.clone())
        })
        .unwrap();
        assert!(matches!(
            wait(&mut worker).result,
            Err(AssistantStorageError::Unavailable)
        ));
        worker.submit(Operation::Load).unwrap();
        starts.recv_timeout(Duration::from_secs(3)).unwrap();
        assert!(worker.is_busy());
        assert_eq!(worker.status(), "Loading assistant settings");
        assert!(worker.poll().is_none());
        for operation in [
            Operation::Load,
            Operation::Save(AssistantConfig::default()),
            Operation::Clear,
        ] {
            assert!(matches!(
                worker.submit(operation),
                Err(AssistantStorageError::Busy)
            ));
        }
        release.send(()).unwrap();
        assert!(wait(&mut worker).result.unwrap().is_none());
        assert!(!worker.is_busy());
        assert!(worker.poll().is_none());
        assert!(starts.try_recv().is_err());
    }

    #[test]
    fn recovered_store_stays_pinned_and_preserves_external_change_conflicts() {
        let fixture = Fixture::new();
        let path = fixture.0.join("assistant.json");
        let alternate = fixture.0.join("unexpected-assistant.json");
        let calls = Arc::new(AtomicU64::new(0));
        let attempted = calls.clone();
        let target = path.clone();
        let alternate_target = alternate.clone();
        let mut worker =
            AssistantSettings::with_store(move || match attempted.fetch_add(1, Ordering::SeqCst) {
                0 => Err(AssistantStorageError::Unavailable),
                1 => AssistantConfigStore::new(target.clone()),
                _ => AssistantConfigStore::new(alternate_target.clone()),
            })
            .unwrap();
        assert!(matches!(
            wait(&mut worker).result,
            Err(AssistantStorageError::Unavailable)
        ));
        worker.submit(Operation::Load).unwrap();
        assert!(wait(&mut worker).result.unwrap().is_none());
        worker
            .submit(Operation::Save(AssistantConfig::default()))
            .unwrap();
        assert!(wait(&mut worker).result.is_ok());

        let external = AssistantConfigStore::new(path.clone()).unwrap();
        let mut updated = external.load().unwrap().unwrap();
        updated.policy.max_tokens = 2048;
        external.save(&updated).unwrap();
        let replacement = std::fs::read(&path).unwrap();
        for operation in [
            Operation::Save(AssistantConfig::default()),
            Operation::Clear,
        ] {
            worker.submit(operation).unwrap();
            assert!(matches!(
                wait(&mut worker).result,
                Err(AssistantStorageError::Conflict)
            ));
            assert_eq!(calls.load(Ordering::SeqCst), 2);
            assert_eq!(std::fs::read(&path).unwrap(), replacement);
            assert!(!alternate.exists());
        }
        worker.submit(Operation::Load).unwrap();
        assert!(wait(&mut worker).result.unwrap().unwrap() == updated);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        worker.submit(Operation::Clear).unwrap();
        assert!(wait(&mut worker).result.is_ok());
        assert!(!path.exists());
        assert!(!alternate.exists());
    }

    #[test]
    fn invalid_loaded_bytes_keep_exact_clear_authority_without_recreating_store() {
        let fixture = Fixture::new();
        fixture.write(b"synthetic invalid settings A");
        let path = fixture.0.join("assistant.json");
        let calls = Arc::new(AtomicU64::new(0));
        let attempted = calls.clone();
        let target = path.clone();
        let mut worker = AssistantSettings::with_store(move || {
            attempted.fetch_add(1, Ordering::SeqCst);
            AssistantConfigStore::new(target.clone())
        })
        .unwrap();
        assert!(matches!(
            wait(&mut worker).result,
            Err(AssistantStorageError::Invalid)
        ));
        worker.submit(Operation::Clear).unwrap();
        assert!(wait(&mut worker).result.is_ok());
        assert!(!path.exists());

        fixture.write(b"synthetic invalid settings B");
        worker.submit(Operation::Load).unwrap();
        assert!(matches!(
            wait(&mut worker).result,
            Err(AssistantStorageError::Invalid)
        ));
        fixture.write(b"synthetic invalid settings C");
        worker.submit(Operation::Clear).unwrap();
        assert!(matches!(
            wait(&mut worker).result,
            Err(AssistantStorageError::Conflict)
        ));
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"synthetic invalid settings C"
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        worker.submit(Operation::Load).unwrap();
        assert!(matches!(
            wait(&mut worker).result,
            Err(AssistantStorageError::Invalid)
        ));
        worker.submit(Operation::Clear).unwrap();
        assert!(wait(&mut worker).result.is_ok());
        assert!(!path.exists());
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}
