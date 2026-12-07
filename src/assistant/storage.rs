//! Private assistant settings, separate from IME settings and conversation data.
//! All operations are blocking and belong on the assistant's storage worker.
//! The byte comparison serializes cooperating writers; it is not a filesystem
//! transaction against malicious concurrent changes by the same user.

use super::AssistantConfig;
use crate::data::files::{StagedFile, private_directory};
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, TryLockError as MutexLockError},
};

const FILE_NAME: &str = "assistant.json";
const LOCK_NAME: &str = ".suzaku-assistant-write.lock";
const MAX_CONFIG_BYTES: usize = 16 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssistantStorageError {
    Unavailable,
    Invalid,
    Conflict,
    Busy,
    Io,
}

impl std::fmt::Display for AssistantStorageError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Unavailable => "Assistant configuration storage is unavailable",
            Self::Invalid => "Invalid assistant configuration; clear or repair the saved file",
            Self::Conflict => "Assistant configuration changed elsewhere; reload before saving",
            Self::Busy => "Assistant configuration storage is busy",
            Self::Io => {
                "Assistant configuration file operation failed; publication may be unconfirmed"
            }
        })
    }
}

impl std::error::Error for AssistantStorageError {}

impl From<io::Error> for AssistantStorageError {
    fn from(_: io::Error) -> Self {
        Self::Io
    }
}

enum Observation {
    Unknown,
    Loaded { bytes: Option<Vec<u8>>, valid: bool },
}

/// Only configuration is persisted. No conversation, prompt or credential value
/// is accepted by this API. There is intentionally no sensitive `Debug` output.
pub struct AssistantConfigStore {
    path: PathBuf,
    observed: Mutex<Observation>,
}

impl AssistantConfigStore {
    /// Fix relative paths to the current directory once, without touching files.
    pub fn new(path: PathBuf) -> Result<Self, AssistantStorageError> {
        if path.file_name().is_none_or(|name| name == LOCK_NAME) {
            return Err(AssistantStorageError::Unavailable);
        }
        let path = if path.is_absolute() {
            path
        } else {
            std::env::current_dir()
                .map_err(|_| AssistantStorageError::Unavailable)?
                .join(path)
        };
        Ok(Self {
            path,
            observed: Mutex::new(Observation::Unknown),
        })
    }

    pub fn current() -> Result<Self, AssistantStorageError> {
        let settings =
            crate::ime::settings::settings_path().ok_or(AssistantStorageError::Unavailable)?;
        Self::for_settings(&settings)
    }

    // Conservative alias rule: IME final-component symlinks are unsupported,
    // even when currently dangling, so assistant writes cannot alter their target.
    fn for_settings(settings: &Path) -> Result<Self, AssistantStorageError> {
        let name = settings
            .file_name()
            .ok_or(AssistantStorageError::Unavailable)?;
        let collides = name
            .to_string_lossy()
            .trim_end_matches([' ', '.'])
            .eq_ignore_ascii_case(FILE_NAME);
        if collides {
            return Err(AssistantStorageError::Unavailable);
        }
        match fs::symlink_metadata(settings) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(AssistantStorageError::Unavailable);
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return Err(AssistantStorageError::Unavailable),
        }
        let parent = settings
            .parent()
            .ok_or(AssistantStorageError::Unavailable)?;
        Self::new(parent.join(FILE_NAME))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn observation(&self) -> Result<MutexGuard<'_, Observation>, AssistantStorageError> {
        self.observed.try_lock().map_err(|error| match error {
            MutexLockError::WouldBlock => AssistantStorageError::Busy,
            MutexLockError::Poisoned(_) => AssistantStorageError::Unavailable,
        })
    }

    /// Remember exact bounded bytes, including malformed JSON. An unsafe,
    /// unreadable or oversized file does not establish permission to clear it.
    pub fn load(&self) -> Result<Option<AssistantConfig>, AssistantStorageError> {
        let mut observed = self.observation()?;
        *observed = Observation::Unknown;
        let bytes = read(&self.path)?;
        let Some(raw) = bytes.as_deref() else {
            *observed = Observation::Loaded {
                bytes: None,
                valid: true,
            };
            return Ok(None);
        };
        let parsed = std::str::from_utf8(raw)
            .ok()
            .and_then(|raw| AssistantConfig::from_json(raw).ok());
        let valid = parsed.is_some();
        *observed = Observation::Loaded { bytes, valid };
        parsed.map(Some).ok_or(AssistantStorageError::Invalid)
    }

    pub fn save(&self, config: &AssistantConfig) -> Result<(), AssistantStorageError> {
        let mut observed = self.observation()?;
        let Observation::Loaded {
            bytes: baseline,
            valid: true,
        } = &*observed
        else {
            return Err(match &*observed {
                Observation::Loaded { valid: false, .. } => AssistantStorageError::Invalid,
                _ => AssistantStorageError::Unavailable,
            });
        };
        config
            .validate()
            .map_err(|_| AssistantStorageError::Invalid)?;
        let bytes =
            serde_json::to_vec(&config.to_json()).map_err(|_| AssistantStorageError::Invalid)?;
        if bytes.len() > MAX_CONFIG_BYTES
            || AssistantConfig::from_json(
                std::str::from_utf8(&bytes).map_err(|_| AssistantStorageError::Invalid)?,
            )
            .is_err()
        {
            return Err(AssistantStorageError::Invalid);
        }
        let _lease = Lease::acquire(&self.path)?;
        check(&self.path, baseline)?;
        let staged = StagedFile::new(&self.path, &bytes)?;
        // Durable staging can take time; detect an editor's intervening change.
        check(&self.path, baseline)?;
        let published = if baseline.is_some() {
            staged.replace()
        } else {
            staged.create()
        };
        if let Err(error) = published {
            *observed = Observation::Unknown;
            return Err(if error.kind() == io::ErrorKind::AlreadyExists {
                AssistantStorageError::Conflict
            } else {
                AssistantStorageError::Io
            });
        }
        *observed = Observation::Unknown;
        sync_parent(&self.path)?;
        *observed = Observation::Loaded {
            bytes: Some(bytes),
            valid: true,
        };
        Ok(())
    }

    /// Explicitly remove only the exact file previously observed, even when its
    /// bounded JSON is corrupt. A concurrent change is never silently cleared.
    pub fn clear(&self) -> Result<(), AssistantStorageError> {
        let mut observed = self.observation()?;
        let Observation::Loaded {
            bytes: baseline, ..
        } = &*observed
        else {
            return Err(AssistantStorageError::Unavailable);
        };
        let _lease = Lease::acquire(&self.path)?;
        check(&self.path, baseline)?;
        if baseline.is_some() {
            fs::remove_file(&self.path).map_err(|error| {
                if error.kind() == io::ErrorKind::NotFound {
                    AssistantStorageError::Conflict
                } else {
                    AssistantStorageError::Io
                }
            })?;
            *observed = Observation::Unknown;
            sync_parent(&self.path)?;
        }
        *observed = Observation::Loaded {
            bytes: None,
            valid: true,
        };
        Ok(())
    }
}

fn check(path: &Path, expected: &Option<Vec<u8>>) -> Result<(), AssistantStorageError> {
    if &read(path)? != expected {
        return Err(AssistantStorageError::Conflict);
    }
    Ok(())
}

#[cfg(unix)]
fn effective_uid() -> u32 {
    unsafe extern "C" {
        fn geteuid() -> u32;
    }
    unsafe { geteuid() }
}

fn private_file(metadata: &fs::Metadata) -> Result<(), AssistantStorageError> {
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(AssistantStorageError::Unavailable);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.uid() != effective_uid()
            || metadata.nlink() != 1
            || metadata.mode() & 0o7177 != 0
        {
            return Err(AssistantStorageError::Unavailable);
        }
    }
    Ok(())
}

fn same_file(first: &fs::Metadata, second: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        first.dev() == second.dev() && first.ino() == second.ino()
    }
    #[cfg(not(unix))]
    {
        first.len() == second.len() && first.modified().ok() == second.modified().ok()
    }
}

fn no_follow(options: &mut OpenOptions) {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Darwin O_NOFOLLOW and O_NONBLOCK; libc is a Linux-only crate dependency.
        options.custom_flags(0x0100 | 0x0004);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let _ = options;
}

fn read(path: &Path) -> Result<Option<Vec<u8>>, AssistantStorageError> {
    let named = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(AssistantStorageError::Io),
    };
    private_file(&named)?;
    let mut options = OpenOptions::new();
    options.read(true);
    no_follow(&mut options);
    let file = options.open(path)?;
    let opened = file.metadata()?;
    private_file(&opened)?;
    if !same_file(&named, &opened) {
        return Err(AssistantStorageError::Conflict);
    }
    if opened.len() > MAX_CONFIG_BYTES as u64 {
        return Err(AssistantStorageError::Invalid);
    }
    let mut bytes = Vec::new();
    file.take(MAX_CONFIG_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_CONFIG_BYTES {
        return Err(AssistantStorageError::Invalid);
    }
    let after = fs::symlink_metadata(path)?;
    private_file(&after)?;
    if !same_file(&opened, &after) {
        return Err(AssistantStorageError::Conflict);
    }
    Ok(Some(bytes))
}

struct Lease(File);

impl Lease {
    fn acquire(path: &Path) -> Result<Self, AssistantStorageError> {
        let parent = path.parent().ok_or(AssistantStorageError::Unavailable)?;
        private_directory(parent)?;
        let metadata = fs::metadata(parent)?;
        if !metadata.is_dir() {
            return Err(AssistantStorageError::Unavailable);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if metadata.uid() != effective_uid() || metadata.mode() & 0o022 != 0 {
                return Err(AssistantStorageError::Unavailable);
            }
        }
        let lock = parent.join(LOCK_NAME);
        if let Ok(metadata) = fs::symlink_metadata(&lock) {
            private_file(&metadata)?;
        }
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        no_follow(&mut options);
        let file = options.open(&lock)?;
        private_file(&file.metadata()?)?;
        file.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => AssistantStorageError::Busy,
            TryLockError::Error(_) => AssistantStorageError::Io,
        })?;
        Ok(Self(file))
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

fn sync_parent(path: &Path) -> Result<(), AssistantStorageError> {
    #[cfg(unix)]
    File::open(path.parent().ok_or(AssistantStorageError::Unavailable)?)?.sync_all()?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ModelConnection, ModelProtocol, ModelScope};
    use std::{
        io::Write,
        sync::atomic::{AtomicU64, Ordering},
        time::{SystemTime, UNIX_EPOCH},
    };

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let root = std::env::temp_dir().join(format!(
                "suzaku-assistant-store-{}-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            private_directory(&root).unwrap();
            Self(root)
        }
        fn path(&self) -> PathBuf {
            self.0.join(FILE_NAME)
        }
        fn store(&self) -> AssistantConfigStore {
            AssistantConfigStore::new(self.path()).unwrap()
        }
        fn write(&self, path: &Path, bytes: &[u8]) {
            let mut options = OpenOptions::new();
            options.write(true).create(true).truncate(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(path).unwrap();
            file.write_all(bytes).unwrap();
        }
        fn leftovers(&self) -> usize {
            fs::read_dir(&self.0)
                .unwrap()
                .filter(|entry| {
                    entry
                        .as_ref()
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .ends_with(".tmp")
                })
                .count()
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn cloud() -> AssistantConfig {
        AssistantConfig {
            enabled: true,
            connection: Some(ModelConnection {
                scope: ModelScope::Cloud,
                protocol: ModelProtocol::ChatCompletions,
                endpoint: "https://assistant.example/chat/completions".into(),
                model: "synthetic-model".into(),
                api_key_env: Some("SUZAKU_SYNTHETIC_KEY".into()),
            }),
            cloud_consent: true,
            ..Default::default()
        }
    }

    #[test]
    fn load_missing_save_new_store_reload_and_clear_round_trip() {
        let fixture = Fixture::new();
        let store = fixture.store();
        assert!(store.load().unwrap().is_none());
        store.save(&cloud()).unwrap();
        assert!(store.load().unwrap().unwrap() == cloud());
        let reopened = fixture.store();
        assert!(reopened.load().unwrap().unwrap() == cloud());
        reopened.clear().unwrap();
        assert!(!fixture.path().exists());
        assert!(reopened.load().unwrap().is_none());
        reopened.clear().unwrap();
        assert_eq!(fixture.leftovers(), 0);
    }

    #[test]
    fn save_and_clear_require_a_previous_safe_observation() {
        let fixture = Fixture::new();
        let store = fixture.store();
        assert_eq!(
            store.save(&cloud()),
            Err(AssistantStorageError::Unavailable)
        );
        assert_eq!(store.clear(), Err(AssistantStorageError::Unavailable));
        assert!(!fixture.path().exists());
        assert!(!fixture.0.join(LOCK_NAME).exists());
    }

    #[test]
    fn path_derivation_is_independent_and_rejects_an_ime_name_collision() {
        let fixture = Fixture::new();
        let ime = fixture.0.join("ime.json");
        let store = AssistantConfigStore::for_settings(&ime).unwrap();
        assert_eq!(store.path(), fixture.path());
        assert!(matches!(
            AssistantConfigStore::for_settings(&fixture.path()),
            Err(AssistantStorageError::Unavailable)
        ));
        for filename in ["Assistant.JSON", "ASSISTANT.JSON", "assistant.json."] {
            assert!(matches!(
                AssistantConfigStore::for_settings(&fixture.0.join(filename)),
                Err(AssistantStorageError::Unavailable)
            ));
        }
        let relative =
            AssistantConfigStore::new(PathBuf::from("assistant-relative-synthetic.json")).unwrap();
        assert_eq!(
            relative.path(),
            std::env::current_dir()
                .unwrap()
                .join("assistant-relative-synthetic.json")
        );
        assert!(matches!(
            AssistantConfigStore::new(PathBuf::from("/")),
            Err(AssistantStorageError::Unavailable)
        ));
    }

    #[test]
    fn save_and_clear_preserve_ime_settings_and_unrelated_files_exactly() {
        let fixture = Fixture::new();
        let ime = fixture.0.join("settings.json");
        let other = fixture.0.join("unrelated.json");
        fixture.write(&ime, b"synthetic IME settings must remain exact");
        fixture.write(&other, b"unrelated synthetic data");
        let store = AssistantConfigStore::for_settings(&ime).unwrap();
        store.load().unwrap();
        store.save(&cloud()).unwrap();
        let value: serde_json::Value =
            serde_json::from_slice(&fs::read(store.path()).unwrap()).unwrap();
        assert_eq!(value.as_object().unwrap().len(), 5);
        for forbidden in [
            "messages",
            "history",
            "prompt",
            "system_prompt",
            "api_key",
            "text",
            "body",
        ] {
            assert!(value.get(forbidden).is_none());
            assert!(value["connection"].get(forbidden).is_none());
        }
        assert_eq!(value["connection"]["api_key_env"], "SUZAKU_SYNTHETIC_KEY");
        store.clear().unwrap();
        assert_eq!(
            fs::read(&ime).unwrap(),
            b"synthetic IME settings must remain exact"
        );
        assert_eq!(fs::read(other).unwrap(), b"unrelated synthetic data");
    }

    #[test]
    fn bounded_corrupt_json_and_non_utf8_can_only_be_explicitly_cleared() {
        for bytes in [b"{broken JSON".to_vec(), vec![0xff, 0xfe], b"[]".to_vec()] {
            let fixture = Fixture::new();
            fixture.write(&fixture.path(), &bytes);
            let store = fixture.store();
            assert!(matches!(store.load(), Err(AssistantStorageError::Invalid)));
            assert_eq!(store.save(&cloud()), Err(AssistantStorageError::Invalid));
            assert_eq!(fs::read(fixture.path()).unwrap(), bytes);
            store.clear().unwrap();
            assert!(!fixture.path().exists());
        }
    }

    #[test]
    fn duplicate_unknown_fields_and_raw_key_documents_are_preserved() {
        let original = AssistantConfig::default().to_json().to_string();
        for raw in [
            original.replacen('{', "{\"enabled\":true,", 1),
            original.replacen('{', "{\"api_key\":\"SYNTHETIC_RAW_KEY\",", 1),
            original.replacen('{', "{\"history\":[\"SYNTHETIC_CONVERSATION\"],", 1),
            original.replace("\"policy\":{", "\"policy\":{\"max_tokens\":1,"),
        ] {
            let fixture = Fixture::new();
            fixture.write(&fixture.path(), raw.as_bytes());
            let store = fixture.store();
            assert!(matches!(store.load(), Err(AssistantStorageError::Invalid)));
            assert_eq!(store.save(&cloud()), Err(AssistantStorageError::Invalid));
            assert_eq!(fs::read_to_string(fixture.path()).unwrap(), raw);
            store.clear().unwrap();
        }
    }

    #[test]
    fn exact_byte_limit_loads_but_oversized_files_never_authorize_clear() {
        let fixture = Fixture::new();
        let mut raw = AssistantConfig::default().to_json().to_string();
        raw.push_str(&" ".repeat(MAX_CONFIG_BYTES - raw.len()));
        fixture.write(&fixture.path(), raw.as_bytes());
        let store = fixture.store();
        assert!(store.load().unwrap().unwrap() == AssistantConfig::default());
        raw.push(' ');
        fixture.write(&fixture.path(), raw.as_bytes());
        assert!(matches!(store.load(), Err(AssistantStorageError::Invalid)));
        assert_eq!(
            store.save(&cloud()),
            Err(AssistantStorageError::Unavailable)
        );
        assert_eq!(store.clear(), Err(AssistantStorageError::Unavailable));
        assert_eq!(fs::read_to_string(fixture.path()).unwrap(), raw);
    }

    #[test]
    fn conflicting_writers_and_whitespace_only_edits_are_never_overwritten() {
        let fixture = Fixture::new();
        let first = fixture.store();
        let second = fixture.store();
        first.load().unwrap();
        second.load().unwrap();
        first.save(&cloud()).unwrap();
        let saved = fs::read(fixture.path()).unwrap();
        assert_eq!(
            second.save(&AssistantConfig::default()),
            Err(AssistantStorageError::Conflict)
        );
        assert_eq!(second.clear(), Err(AssistantStorageError::Conflict));
        assert_eq!(fs::read(fixture.path()).unwrap(), saved);
        second.load().unwrap();
        let mut edited = saved;
        edited.push(b' ');
        fixture.write(&fixture.path(), &edited);
        assert_eq!(second.save(&cloud()), Err(AssistantStorageError::Conflict));
        assert_eq!(second.clear(), Err(AssistantStorageError::Conflict));
        assert_eq!(fs::read(fixture.path()).unwrap(), edited);
        assert_eq!(fixture.leftovers(), 0);
    }

    #[test]
    fn corrupt_observation_also_protects_new_external_content_from_clear() {
        let fixture = Fixture::new();
        fixture.write(&fixture.path(), b"{broken");
        let store = fixture.store();
        assert!(matches!(store.load(), Err(AssistantStorageError::Invalid)));
        let external = cloud().to_json().to_string();
        fixture.write(&fixture.path(), external.as_bytes());
        assert_eq!(store.clear(), Err(AssistantStorageError::Conflict));
        assert_eq!(fs::read_to_string(fixture.path()).unwrap(), external);
        assert!(store.load().unwrap().unwrap() == cloud());
        store.clear().unwrap();
    }

    #[test]
    fn deleted_or_recreated_files_conflict_until_reloaded() {
        let fixture = Fixture::new();
        let store = fixture.store();
        store.load().unwrap();
        store.save(&cloud()).unwrap();
        fs::remove_file(fixture.path()).unwrap();
        assert_eq!(store.save(&cloud()), Err(AssistantStorageError::Conflict));
        assert_eq!(store.clear(), Err(AssistantStorageError::Conflict));
        store.load().unwrap();
        store.save(&AssistantConfig::default()).unwrap();
        assert!(store.load().unwrap().unwrap() == AssistantConfig::default());
    }

    #[test]
    fn rejected_configuration_does_not_replace_saved_bytes_or_leave_staging() {
        let fixture = Fixture::new();
        let store = fixture.store();
        store.load().unwrap();
        store.save(&cloud()).unwrap();
        let bytes = fs::read(fixture.path()).unwrap();
        let mut invalid = cloud();
        invalid.policy.timeout_ms = 0;
        assert_eq!(store.save(&invalid), Err(AssistantStorageError::Invalid));
        assert_eq!(fs::read(fixture.path()).unwrap(), bytes);
        assert_eq!(fixture.leftovers(), 0);
        store.save(&AssistantConfig::default()).unwrap();
    }

    #[test]
    fn a_failed_parent_write_does_not_create_a_partial_configuration() {
        let fixture = Fixture::new();
        let parent = fixture.0.join("blocked-parent");
        let store = AssistantConfigStore::new(parent.join(FILE_NAME)).unwrap();
        assert!(store.load().unwrap().is_none());
        fixture.write(&parent, b"synthetic non-directory");
        assert_eq!(store.save(&cloud()), Err(AssistantStorageError::Io));
        assert_eq!(fs::read(parent).unwrap(), b"synthetic non-directory");
        assert_eq!(fixture.leftovers(), 0);
    }

    #[test]
    fn independent_writer_lock_is_nonblocking_and_does_not_touch_ime_locks() {
        let fixture = Fixture::new();
        let store = fixture.store();
        store.load().unwrap();
        let lease = Lease::acquire(store.path()).unwrap();
        assert_eq!(store.save(&cloud()), Err(AssistantStorageError::Busy));
        assert_eq!(store.clear(), Err(AssistantStorageError::Busy));
        assert!(!fixture.0.join(".suzaku-settings-write.lock").exists());
        assert!(!fixture.0.join(".suzaku-data.lock").exists());
        drop(lease);
        store.save(&cloud()).unwrap();
    }

    #[test]
    fn errors_never_echo_paths_saved_content_or_credentials() {
        for error in [
            AssistantStorageError::Unavailable,
            AssistantStorageError::Invalid,
            AssistantStorageError::Conflict,
            AssistantStorageError::Busy,
            AssistantStorageError::Io,
        ] {
            let display = error.to_string();
            assert!(!display.contains("synthetic-private-path"));
            assert!(!display.contains("SYNTHETIC_RAW_KEY"));
            assert!(!format!("{error:?}").contains("SYNTHETIC_RAW_KEY"));
        }
    }

    #[test]
    fn non_regular_files_cannot_be_loaded_saved_or_cleared() {
        let fixture = Fixture::new();
        fs::create_dir(fixture.path()).unwrap();
        let store = fixture.store();
        assert!(matches!(
            store.load(),
            Err(AssistantStorageError::Unavailable)
        ));
        assert_eq!(
            store.save(&cloud()),
            Err(AssistantStorageError::Unavailable)
        );
        assert_eq!(store.clear(), Err(AssistantStorageError::Unavailable));
        assert!(fixture.path().is_dir());
    }

    #[cfg(unix)]
    #[test]
    fn saved_files_are_private_and_dangerous_permissions_disable_mutation() {
        use std::os::unix::fs::PermissionsExt;
        let fixture = Fixture::new();
        let store = fixture.store();
        store.load().unwrap();
        store.save(&cloud()).unwrap();
        assert_eq!(
            fs::metadata(fixture.path()).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            fs::metadata(fixture.0.join(LOCK_NAME))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        for mode in [0o644, 0o660, 0o700, 0o4600] {
            fs::set_permissions(fixture.path(), fs::Permissions::from_mode(mode)).unwrap();
            assert!(matches!(
                store.load(),
                Err(AssistantStorageError::Unavailable)
            ));
            assert_eq!(store.clear(), Err(AssistantStorageError::Unavailable));
            assert_eq!(
                store.save(&cloud()),
                Err(AssistantStorageError::Unavailable)
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn final_symlinks_and_hard_links_never_touch_the_linked_ime_file() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let ime = fixture.0.join("ime.json");
        fixture.write(&ime, b"synthetic IME data");
        symlink(&ime, fixture.path()).unwrap();
        let store = fixture.store();
        assert!(matches!(
            store.load(),
            Err(AssistantStorageError::Unavailable)
        ));
        assert_eq!(store.clear(), Err(AssistantStorageError::Unavailable));
        assert_eq!(
            store.save(&cloud()),
            Err(AssistantStorageError::Unavailable)
        );
        fs::remove_file(fixture.path()).unwrap();
        fs::hard_link(&ime, fixture.path()).unwrap();
        assert!(matches!(
            store.load(),
            Err(AssistantStorageError::Unavailable)
        ));
        assert_eq!(store.clear(), Err(AssistantStorageError::Unavailable));
        assert_eq!(fs::read(&ime).unwrap(), b"synthetic IME data");
    }

    #[cfg(unix)]
    #[test]
    fn ime_symlink_aliases_to_assistant_are_rejected_even_when_dangling() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let ime = fixture.0.join("settings.json");
        symlink(fixture.path(), &ime).unwrap();
        assert!(matches!(
            AssistantConfigStore::for_settings(&ime),
            Err(AssistantStorageError::Unavailable)
        ));
        let raw = cloud().to_json().to_string();
        fixture.write(&fixture.path(), raw.as_bytes());
        assert!(matches!(
            AssistantConfigStore::for_settings(&ime),
            Err(AssistantStorageError::Unavailable)
        ));
        assert_eq!(fs::read_to_string(fixture.path()).unwrap(), raw);
        assert!(fs::symlink_metadata(&ime).unwrap().file_type().is_symlink());
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_replacing_a_previously_missing_target_blocks_save_and_clear() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let store = fixture.store();
        store.load().unwrap();
        let ime = fixture.0.join("ime.json");
        fixture.write(&ime, b"synthetic IME data");
        symlink(&ime, fixture.path()).unwrap();
        assert_eq!(
            store.save(&cloud()),
            Err(AssistantStorageError::Unavailable)
        );
        assert_eq!(store.clear(), Err(AssistantStorageError::Unavailable));
        assert!(
            fs::symlink_metadata(fixture.path())
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read(ime).unwrap(), b"synthetic IME data");
    }

    #[cfg(unix)]
    #[test]
    fn unsafe_or_symlinked_lock_files_fail_closed_without_changing_config() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let fixture = Fixture::new();
        let store = fixture.store();
        store.load().unwrap();
        let lock = fixture.0.join(LOCK_NAME);
        let other = fixture.0.join("unrelated");
        fixture.write(&other, b"synthetic unrelated data");
        symlink(&other, &lock).unwrap();
        assert_eq!(
            store.save(&cloud()),
            Err(AssistantStorageError::Unavailable)
        );
        assert_eq!(fs::read(&other).unwrap(), b"synthetic unrelated data");
        fs::remove_file(&lock).unwrap();
        fixture.write(&lock, b"");
        fs::set_permissions(&lock, fs::Permissions::from_mode(0o666)).unwrap();
        assert_eq!(
            store.save(&cloud()),
            Err(AssistantStorageError::Unavailable)
        );
        assert!(!fixture.path().exists());
    }
}
