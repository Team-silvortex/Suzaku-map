//! User settings contain configuration only, never typed text or prediction history.

use super::shortcuts::{ShortcutBindings, ShortcutProfile};
use crate::languages::BuiltinLanguage;
use crate::model::{ModelProtocol, ModelProviderConfig, ModelScope};
use crate::prediction::PredictionOutput;
use serde_json::{Value, json};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

/// A durable temporary file plus the cooperating-writer and restore leases.
/// Dropping an uncommitted save removes only its private temporary file.
pub(crate) struct PreparedSettingsSave {
    staged: crate::data::files::StagedFile,
    _writer: crate::data::files::DataLease,
    _lease: crate::data::files::DataLease,
}

impl PreparedSettingsSave {
    pub(crate) fn commit(self) -> Result<(), String> {
        self.staged.replace().map_err(settings_save_error)
    }
}

fn settings_save_error(error: std::io::Error) -> String {
    format!("无法保存输入法设置（未应用修改）：{error}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImeSettings {
    pub language: BuiltinLanguage,
    pub llm_enabled: bool,
    pub completion_mode: PredictionOutput,
    pub shortcut_profile: ShortcutProfile,
    pub shortcut_bindings: ShortcutBindings,
    pub provider: ModelProviderConfig,
}

/// A narrow, atomic update: panel controls cannot overwrite language/model configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelImeSettingsPatch {
    pub enabled: Option<bool>,
    pub completion_mode: Option<PredictionOutput>,
    pub temperature_tenths: Option<u32>,
    pub shortcut_profile: Option<ShortcutProfile>,
    pub shortcut_bindings: Option<ShortcutBindings>,
}

impl PanelImeSettingsPatch {
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let value: Value =
            serde_json::from_str(raw).map_err(|_| "面板输入法设置不是有效的 JSON")?;
        let fields = value.as_object().ok_or("面板输入法设置必须是 JSON 对象")?;
        if fields.is_empty()
            || fields.keys().any(|key| {
                !matches!(
                    key.as_str(),
                    "llm_enabled"
                        | "llm_completion_mode"
                        | "llm_temperature_tenths"
                        | "shortcut_profile"
                        | "shortcut_bindings"
                )
            })
        {
            return Err("不支持的面板输入法设置字段".into());
        }
        let checked = ImeSettings::from_json(raw)?;
        Ok(Self {
            enabled: fields
                .contains_key("llm_enabled")
                .then_some(checked.llm_enabled),
            completion_mode: fields
                .contains_key("llm_completion_mode")
                .then_some(checked.completion_mode),
            temperature_tenths: fields
                .contains_key("llm_temperature_tenths")
                .then_some(checked.provider.temperature_tenths),
            shortcut_profile: fields
                .contains_key("shortcut_profile")
                .then_some(checked.shortcut_profile),
            shortcut_bindings: fields
                .contains_key("shortcut_bindings")
                .then_some(checked.shortcut_bindings),
        })
    }

    pub fn to_json(self) -> Value {
        let mut value = json!({});
        if let Some(enabled) = self.enabled {
            value["llm_enabled"] = enabled.into();
        }
        // A patch must explicitly convey a reset to standard. Only a full
        // settings snapshot may omit the default for older backup readers.
        if let Some(mode) = self.completion_mode {
            value["llm_completion_mode"] = mode.mode_id().into();
        }
        if let Some(temperature) = self.temperature_tenths {
            value["llm_temperature_tenths"] = temperature.into();
        }
        if let Some(profile) = self.shortcut_profile {
            value["shortcut_profile"] = profile.id().into();
        }
        if let Some(bindings) = self.shortcut_bindings {
            value["shortcut_bindings"] = bindings.to_json();
        }
        value
    }

    pub fn apply(self, settings: &mut ImeSettings) -> Result<(), String> {
        // Validate before changing any field, including patches constructed in Rust.
        let checked = Self::from_json(&self.to_json().to_string())?;
        let mut next = settings.clone();
        if let Some(enabled) = checked.enabled {
            next.llm_enabled = enabled;
        }
        if let Some(mode) = checked.completion_mode {
            next.completion_mode = mode;
        }
        if let Some(temperature) = checked.temperature_tenths {
            next.provider.temperature_tenths = temperature;
        }
        if let Some(profile) = checked.shortcut_profile {
            next.shortcut_profile = profile;
        }
        if let Some(bindings) = checked.shortcut_bindings {
            next.shortcut_bindings = bindings;
        }
        next.shortcut_bindings.validate(next.shortcut_profile)?;
        *settings = next;
        Ok(())
    }
}

impl Default for ImeSettings {
    fn default() -> Self {
        Self {
            language: BuiltinLanguage::English,
            llm_enabled: false,
            completion_mode: PredictionOutput::default(),
            shortcut_profile: ShortcutProfile::default(),
            shortcut_bindings: ShortcutBindings::default(),
            provider: ModelProviderConfig::default(),
        }
    }
}

impl ImeSettings {
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let value: Value = serde_json::from_str(raw).map_err(|_| "输入法设置不是有效的 JSON")?;
        if !value.is_object() {
            return Err("输入法设置必须是 JSON 对象".into());
        }
        let mut settings = Self::default();
        if let Some(profile) = value.get("shortcut_profile") {
            settings.shortcut_profile = profile
                .as_str()
                .and_then(ShortcutProfile::from_id)
                .ok_or("shortcut_profile 必须为 standard 或 home-row")?;
        }
        if let Some(bindings) = value.get("shortcut_bindings") {
            settings.shortcut_bindings = ShortcutBindings::from_json(bindings)?;
        }
        settings
            .shortcut_bindings
            .validate(settings.shortcut_profile)?;
        if let Some(language) = value.get("language") {
            settings.language = language
                .as_str()
                .and_then(BuiltinLanguage::resolve)
                .ok_or("不支持的输入语言")?;
        }
        if let Some(enabled) = value.get("llm_enabled") {
            settings.llm_enabled = enabled.as_bool().ok_or("llm_enabled 必须是布尔值")?;
        }
        if let Some(mode) = value.get("llm_completion_mode") {
            settings.completion_mode = mode
                .as_str()
                .and_then(PredictionOutput::from_mode_id)
                .ok_or("llm_completion_mode 必须为 standard 或 deep")?;
        }
        if let Some(endpoint) = value.get("llm_endpoint") {
            settings.provider.endpoint = endpoint.as_str().ok_or("模型地址必须是字符串")?.into();
        }
        if let Some(scope) = value.get("llm_scope") {
            settings.provider.scope = match scope.as_str() {
                Some("local") => ModelScope::Local,
                Some("cloud") => ModelScope::Cloud,
                _ => return Err("llm_scope 必须为 local 或 cloud".into()),
            };
        }
        if let Some(protocol) = value.get("llm_protocol") {
            settings.provider.protocol = match protocol.as_str() {
                Some("auto") => ModelProtocol::Auto,
                Some("ollama") => ModelProtocol::Ollama,
                Some("openai-compatible") => ModelProtocol::OpenAiCompatible,
                Some("chat-completions") => ModelProtocol::ChatCompletions,
                Some("chat-completions-low") => ModelProtocol::ChatCompletionsReasoning,
                _ => return Err("不支持的模型接口协议".into()),
            };
        }
        if let Some(consent) = value.get("llm_cloud_consent") {
            settings.provider.cloud_consent = consent.as_bool().ok_or("云端授权必须是布尔值")?;
        }
        if let Some(key) = value.get("llm_api_key_env").filter(|v| !v.is_null()) {
            settings.provider.api_key_env =
                Some(key.as_str().ok_or("密钥环境变量名必须是字符串")?.into());
        }
        if let Some(model) = value.get("llm_model") {
            let model = model.as_str().ok_or("模型名称必须是字符串")?;
            if model.is_empty() || model.len() > 256 || model.chars().any(char::is_control) {
                return Err("模型名称无效".into());
            }
            settings.provider.model = model.into();
        }
        if let Some(timeout) = value.get("llm_timeout_ms") {
            settings.provider.timeout_ms = timeout
                .as_u64()
                .filter(|value| (20..=crate::prediction::MAX_PREDICTION_WAIT_MS).contains(value))
                .ok_or("模型超时必须为 20–5000 毫秒")?;
        }
        if let Some(temperature) = value.get("llm_temperature_tenths") {
            settings.provider.temperature_tenths = temperature
                .as_u64()
                .filter(|value| *value <= 10)
                .ok_or("模型温度必须为 0–10")?
                as u32;
        }
        settings
            .provider
            .validate()
            .map_err(|error| error.to_string())?;
        Ok(settings)
    }

    pub fn to_json(&self) -> Value {
        let mut value = json!({"language": self.language.id(), "llm_enabled": self.llm_enabled,
            "shortcut_profile": self.shortcut_profile.id(),
            "shortcut_bindings": self.shortcut_bindings.to_json(),
            "llm_scope": self.provider.scope.id(), "llm_protocol": self.provider.protocol.id(),
            "llm_cloud_consent": self.provider.cloud_consent, "llm_api_key_env": self.provider.api_key_env,
            "llm_endpoint": self.provider.endpoint, "llm_model": self.provider.model,
            "llm_temperature_tenths": self.provider.temperature_tenths});
        // Preserve the distinction across a mode switch, host snapshot or backup.
        if self.provider.timeout_ms != ModelProviderConfig::AUTO_TIMEOUT_MS {
            value["llm_timeout_ms"] = self.provider.timeout_ms.into();
        }
        // Older backup readers reject unknown keys. Keep standard exports compatible.
        if self.completion_mode != PredictionOutput::default() {
            value["llm_completion_mode"] = self.completion_mode.mode_id().into();
        }
        value
    }

    pub fn load() -> Result<Self, String> {
        let path = settings_path().ok_or("无法定位输入法设置目录")?;
        Self::load_at(&path)
    }

    pub(crate) fn load_at(path: &Path) -> Result<Self, String> {
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::OpenOptionsExt;
            // Opening a FIFO must not wait for a writer on the native event loop.
            // Keep existing symlink support, but validate the opened target below.
            options.custom_flags(libc::O_NONBLOCK);
        }
        let file = match options.open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(format!("无法读取输入法设置：{error}")),
        };
        if !file
            .metadata()
            .map_err(|error| format!("无法读取输入法设置：{error}"))?
            .is_file()
        {
            return Err("无法读取输入法设置：需要普通文件".into());
        }
        let mut raw = String::new();
        file.take(65_537)
            .read_to_string(&mut raw)
            .map_err(|error| format!("无法读取输入法设置：{error}"))?;
        if raw.len() > 65_536 {
            return Err("输入法设置文件过大".into());
        }
        Self::from_json(&raw)
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_checked(None)
    }

    /// Reject a stale read-modify-write, including a revoked cloud authorization.
    /// Both comparison and publication are protected against other Suzaku writers.
    pub fn save_if_unchanged(&self, expected: &Self) -> Result<(), String> {
        self.save_checked(Some(expected))
    }

    fn save_checked(&self, expected: Option<&Self>) -> Result<(), String> {
        let path = settings_path().ok_or("无法定位输入法设置目录")?;
        self.prepare_save_at(&path, expected)?.commit()
    }

    pub(crate) fn prepare_save_at(
        &self,
        path: &Path,
        expected: Option<&Self>,
    ) -> Result<PreparedSettingsSave, String> {
        let lease = crate::data::files::DataLease::settings_shared(path)?;
        let writer = crate::data::files::DataLease::settings_writer(path)?;
        if let Some(expected) = expected
            && Self::load_at(path)? != *expected
        {
            return Err(
                "配置已在其他位置更改；请先重新加载模型配置再重试（未覆盖已保存设置）".into(),
            );
        }
        let validated = Self::from_json(&self.to_json().to_string())?;
        let contents =
            serde_json::to_vec_pretty(&validated.to_json()).map_err(|e| e.to_string())?;
        let staged =
            crate::data::files::StagedFile::new(path, &contents).map_err(settings_save_error)?;
        // An editor need not honor our writer lease. Recheck after the slow
        // durable-write phase so a saved external edit is not silently replaced.
        if let Some(expected) = expected
            && Self::load_at(path)? != *expected
        {
            return Err(
                "配置已在其他位置更改；请先重新加载模型配置再重试（未覆盖已保存设置）".into(),
            );
        }
        Ok(PreparedSettingsSave {
            staged,
            _writer: writer,
            _lease: lease,
        })
    }
}

pub fn settings_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("SUZAKU_IME_CONFIG") {
        return (!path.is_empty()).then(|| PathBuf::from(path));
    }
    let root = crate::data::paths::config_home();
    root.map(|root| root.join("suzaku-ime/settings.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SaveFixture(PathBuf);

    impl SaveFixture {
        fn new() -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            use std::time::{SystemTime, UNIX_EPOCH};
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "suzaku-settings-test-{}-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> PathBuf {
            self.0.join("ime.json")
        }

        fn staged_count(&self) -> usize {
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

    impl Drop for SaveFixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn prepared_save_is_invisible_and_drop_releases_files_and_leases() {
        let fixture = SaveFixture::new();
        let path = fixture.path();
        let before = ImeSettings::default();
        let changed = ImeSettings {
            language: BuiltinLanguage::Japanese,
            ..before.clone()
        };
        let prepared = changed.prepare_save_at(&path, Some(&before)).unwrap();
        assert!(!path.exists());
        assert_eq!(ImeSettings::load_at(&path).unwrap(), before);
        assert_eq!(fixture.staged_count(), 1);
        assert!(crate::data::files::DataLease::settings_writer(&path).is_err());
        assert!(
            crate::data::files::DataLease::acquire(&fixture.0.join(".suzaku-data.lock"), true)
                .is_err()
        );
        drop(prepared);
        assert!(!path.exists());
        assert_eq!(fixture.staged_count(), 0);
        assert!(crate::data::files::DataLease::settings_writer(&path).is_ok());
        assert!(
            crate::data::files::DataLease::acquire(&fixture.0.join(".suzaku-data.lock"), true)
                .is_ok()
        );
    }

    #[test]
    fn prepared_save_publishes_at_commit_and_preserves_stale_baselines() {
        let fixture = SaveFixture::new();
        let path = fixture.path();
        let before = ImeSettings::default();
        let changed = ImeSettings {
            language: BuiltinLanguage::ChineseSimplified,
            ..before.clone()
        };
        fs::write(&path, before.to_json().to_string()).unwrap();
        let bytes = fs::read(&path).unwrap();
        let prepared = changed.prepare_save_at(&path, Some(&before)).unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
        prepared.commit().unwrap();
        assert_eq!(ImeSettings::load_at(&path).unwrap(), changed);
        assert_eq!(fixture.staged_count(), 0);
        assert!(before.prepare_save_at(&path, Some(&before)).is_err());
        assert_eq!(ImeSettings::load_at(&path).unwrap(), changed);
        assert_eq!(fixture.staged_count(), 0);
    }

    #[test]
    fn failed_prepared_publication_cleans_up_without_removing_the_destination() {
        let fixture = SaveFixture::new();
        let path = fixture.path();
        let prepared = ImeSettings::default().prepare_save_at(&path, None).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(prepared.commit().unwrap_err().contains("未应用修改"));
        assert!(path.is_dir());
        assert_eq!(fixture.staged_count(), 0);
        assert!(crate::data::files::DataLease::settings_writer(&path).is_ok());
    }

    #[test]
    fn shortcut_profiles_migrate_validate_and_patch_without_changing_models() {
        assert_eq!(
            ImeSettings::from_json("{}").unwrap().shortcut_profile,
            ShortcutProfile::Standard
        );
        let mut settings =
            ImeSettings::from_json(r#"{"language":"zh-Hans","llm_model":"fixture"}"#).unwrap();
        let mut expected = settings.clone();
        expected.shortcut_profile = ShortcutProfile::HomeRow;
        let patch = PanelImeSettingsPatch::from_json(r#"{"shortcut_profile":"home-row"}"#).unwrap();
        assert_eq!(patch.to_json(), json!({"shortcut_profile":"home-row"}));
        patch.apply(&mut settings).unwrap();
        assert_eq!(settings, expected);
        assert_eq!(
            ImeSettings::from_json(&settings.to_json().to_string()).unwrap(),
            settings
        );
        for raw in [
            r#"{"shortcut_profile":null}"#,
            r#"{"shortcut_profile":true}"#,
            r#"{"shortcut_profile":"unknown"}"#,
            r#"{"llm_enabled":true,"shortcut_profile":"custom"}"#,
        ] {
            assert!(ImeSettings::from_json(raw).is_err(), "{raw}");
            assert!(PanelImeSettingsPatch::from_json(raw).is_err(), "{raw}");
        }
        assert_eq!(settings, expected);
    }

    #[test]
    fn custom_shortcuts_migrate_round_trip_and_patch_only_the_owned_configuration() {
        assert_eq!(
            ImeSettings::from_json("{}").unwrap().shortcut_bindings,
            ShortcutBindings::default()
        );
        assert_eq!(
            ImeSettings::from_json(r#"{"shortcut_bindings":{}}"#)
                .unwrap()
                .shortcut_bindings,
            ShortcutBindings::default()
        );
        let mut settings = ImeSettings::from_json(r#"{"language":"ja","llm_model":"fixture","llm_temperature_tenths":7,"shortcut_profile":"home-row"}"#).unwrap();
        let before = settings.clone();
        let patch = PanelImeSettingsPatch::from_json(
            r#"{"shortcut_bindings":{"adopt":"Ctrl+Shift+A","switch-language":"Ctrl+L"}}"#,
        )
        .unwrap();
        assert_eq!(
            patch.to_json(),
            json!({"shortcut_bindings":{"adopt":"Ctrl+Shift+A","switch-language":"Ctrl+L"}})
        );
        patch.apply(&mut settings).unwrap();
        let mut expected = before.clone();
        expected.shortcut_bindings = ShortcutBindings::from_json(
            &json!({"adopt":"Ctrl+Shift+A","switch-language":"Ctrl+L"}),
        )
        .unwrap();
        assert_eq!(settings, expected);
        assert_eq!(
            ImeSettings::from_json(&settings.to_json().to_string()).unwrap(),
            settings
        );
        // Equal-value and clearing patches preserve every other setting.
        patch.apply(&mut settings).unwrap();
        assert_eq!(settings, expected);
        PanelImeSettingsPatch::from_json(r#"{"shortcut_bindings":{}}"#)
            .unwrap()
            .apply(&mut settings)
            .unwrap();
        assert_eq!(settings, before);
    }

    #[test]
    fn shortcut_profile_and_bindings_are_validated_as_one_atomic_target() {
        for raw in [
            r#"{"shortcut_bindings":null}"#,
            r#"{"shortcut_bindings":[]}"#,
            r#"{"shortcut_bindings":{"adopt":true}}"#,
            r#"{"shortcut_bindings":{"unknown":"Ctrl+A"}}"#,
            r#"{"shortcut_bindings":{"adopt":"Ctrl+Alt+A"}}"#,
            r#"{"shortcut_bindings":{"adopt":"Ctrl+Shift+Space"}}"#,
            r#"{"shortcut_bindings":{"previous":"Ctrl+A","next":"ctrl+a"}}"#,
            r#"{"shortcut_profile":"home-row","shortcut_bindings":{"adopt":"Alt+J"}}"#,
        ] {
            assert!(ImeSettings::from_json(raw).is_err(), "{raw}");
            assert!(PanelImeSettingsPatch::from_json(raw).is_err(), "{raw}");
        }
        let mut settings = ImeSettings::from_json(
            r#"{"language":"zh-Hans","llm_model":"fixture","shortcut_bindings":{"adopt":"Alt+J"}}"#,
        )
        .unwrap();
        let before = settings.clone();
        let profile_patch = PanelImeSettingsPatch::from_json(
            r#"{"llm_enabled":true,"llm_temperature_tenths":8,"shortcut_profile":"home-row"}"#,
        )
        .unwrap();
        assert!(profile_patch.apply(&mut settings).is_err());
        assert_eq!(
            settings, before,
            "rejected profile changed unrelated fields"
        );
        PanelImeSettingsPatch::from_json(
            r#"{"shortcut_profile":"home-row","shortcut_bindings":{}}"#,
        )
        .unwrap()
        .apply(&mut settings)
        .unwrap();
        let before = settings.clone();
        let binding_patch = PanelImeSettingsPatch::from_json(
            r#"{"llm_enabled":true,"shortcut_bindings":{"adopt":"Alt+J"}}"#,
        )
        .unwrap();
        assert!(binding_patch.apply(&mut settings).is_err());
        assert_eq!(
            settings, before,
            "rejected binding changed unrelated fields"
        );
        let duplicate = ShortcutBindings::default()
            .with_binding(
                super::super::shortcuts::ShortcutAction::Adopt,
                Some(super::super::shortcuts::ShortcutChord::parse("Ctrl+A").unwrap()),
            )
            .with_binding(
                super::super::shortcuts::ShortcutAction::Previous,
                Some(super::super::shortcuts::ShortcutChord::parse("Ctrl+A").unwrap()),
            );
        assert!(
            PanelImeSettingsPatch {
                enabled: Some(true),
                shortcut_bindings: Some(duplicate),
                ..Default::default()
            }
            .apply(&mut settings)
            .is_err()
        );
        assert_eq!(
            settings, before,
            "Rust-constructed invalid patch was partially applied"
        );
    }

    #[test]
    fn defaults_are_local_auto_but_legacy_model_and_language_are_preserved() {
        let defaults = ImeSettings::from_json("{}").unwrap();
        assert_eq!(defaults.provider.model, "auto");
        assert_eq!(defaults.provider.scope, ModelScope::Local);
        assert!(!defaults.llm_enabled);
        assert!(!defaults.provider.cloud_consent);
        let legacy = ImeSettings::from_json(
            r#"{"language":"ja","llm_model":"llama3.2:3b","llm_enabled":true}"#,
        )
        .unwrap();
        assert_eq!(legacy.provider.model, "llama3.2:3b");
        assert_eq!(legacy.language, BuiltinLanguage::Japanese);
        assert!(legacy.llm_enabled);
    }

    #[test]
    fn completion_mode_is_explicit_and_independent_of_provider_and_panel_controls() {
        for raw in ["{}", r#"{"llm_completion_mode":"standard"}"#] {
            let standard = ImeSettings::from_json(raw).unwrap();
            assert_eq!(
                standard.completion_mode,
                PredictionOutput::CompleteDraftReplacement
            );
            assert!(standard.to_json().get("llm_completion_mode").is_none());
        }
        let mut deep = ImeSettings::from_json(r#"{"llm_completion_mode":"deep"}"#).unwrap();
        assert_eq!(deep.completion_mode, PredictionOutput::SentenceContinuation);
        assert_eq!(deep.provider, ModelProviderConfig::default());
        assert!(!deep.llm_enabled);
        assert_eq!(deep.to_json()["llm_completion_mode"], "deep");
        assert_eq!(
            ImeSettings::from_json(&deep.to_json().to_string()).unwrap(),
            deep
        );
        PanelImeSettingsPatch::from_json(r#"{"llm_temperature_tenths":7}"#)
            .unwrap()
            .apply(&mut deep)
            .unwrap();
        assert_eq!(deep.completion_mode, PredictionOutput::SentenceContinuation);
        let before = deep.clone();
        for mode in [
            PredictionOutput::CompleteDraftReplacement,
            PredictionOutput::SentenceContinuation,
        ] {
            let raw = json!({"llm_completion_mode": mode.mode_id()});
            let patch = PanelImeSettingsPatch::from_json(&raw.to_string()).unwrap();
            assert_eq!(patch.to_json(), raw);
            patch.apply(&mut deep).unwrap();
            assert_eq!(
                deep,
                ImeSettings {
                    completion_mode: mode,
                    ..before.clone()
                }
            );
        }
        for value in [
            json!(null),
            json!(true),
            json!(1),
            json!(""),
            json!("Deep"),
            json!("deep "),
        ] {
            let raw = json!({"llm_completion_mode": value}).to_string();
            assert!(ImeSettings::from_json(&raw).is_err(), "{raw}");
            assert!(PanelImeSettingsPatch::from_json(&raw).is_err(), "{raw}");
        }
    }

    #[test]
    fn completion_patch_preserves_existing_cloud_authorization_and_timeout() {
        let config = json!({
            "llm_scope": "cloud", "llm_protocol": "chat-completions",
            "llm_endpoint": "https://models.example/v1/chat/completions",
            "llm_model": "fixture", "llm_api_key_env": "SUZAKU_MODEL_KEY",
            "llm_enabled": true, "llm_cloud_consent": true, "llm_timeout_ms": 2400
        });
        let mut settings = ImeSettings::from_json(&config.to_string()).unwrap();
        let mut expected = settings.clone();
        expected.completion_mode = PredictionOutput::SentenceContinuation;
        PanelImeSettingsPatch::from_json(r#"{"llm_completion_mode":"deep"}"#)
            .unwrap()
            .apply(&mut settings)
            .unwrap();
        assert_eq!(settings, expected);
        assert_eq!(
            ImeSettings::from_json(&settings.to_json().to_string()).unwrap(),
            expected
        );
    }

    #[test]
    fn explicit_chat_completions_profile_roundtrips_without_implicit_cloud_consent() {
        let value = json!({
            "llm_scope":"cloud", "llm_protocol":"chat-completions",
            "llm_endpoint":"https://models.example/v1/chat/completions",
            "llm_model":"arbitrary-family", "llm_api_key_env":"SUZAKU_MODEL_KEY"
        });
        let settings = ImeSettings::from_json(&value.to_string()).unwrap();
        assert_eq!(settings.provider.protocol, ModelProtocol::ChatCompletions);
        assert!(!settings.provider.cloud_consent);
        assert!(!settings.llm_enabled);
        let saved = settings.to_json();
        assert_eq!(saved["llm_protocol"], "chat-completions");
        assert_eq!(saved["llm_api_key_env"], "SUZAKU_MODEL_KEY");
        assert!(saved.get("llm_api_key").is_none());
        assert_eq!(
            ImeSettings::from_json(&saved.to_string()).unwrap(),
            settings
        );
        for protocol in [
            "chat-completion",
            "chat-completions-v2",
            "responses",
            "invented",
        ] {
            let mut invalid = value.clone();
            invalid["llm_protocol"] = protocol.into();
            assert!(ImeSettings::from_json(&invalid.to_string()).is_err());
        }
    }

    #[test]
    fn cloud_needs_explicit_scope_and_model_and_persists_only_a_key_reference() {
        let settings = ImeSettings::from_json(r#"{"llm_scope":"cloud","llm_protocol":"openai-compatible","llm_endpoint":"https://models.example/v1/chat/completions","llm_model":"any-family","llm_api_key_env":"SUZAKU_MODEL_KEY","llm_enabled":true}"#).unwrap();
        assert!(!settings.provider.cloud_consent);
        assert_eq!(
            ImeSettings::from_json(&settings.to_json().to_string()).unwrap(),
            settings
        );
        let json = settings.to_json();
        assert!(json.get("llm_api_key").is_none());
        assert_eq!(json["llm_api_key_env"], "SUZAKU_MODEL_KEY");
        for (key, value) in [
            ("llm_scope", json!("local")),
            ("llm_model", json!("auto")),
            (
                "llm_endpoint",
                json!("http://remote.example/v1/chat/completions"),
            ),
            ("llm_api_key_env", json!("KEY=secret")),
            ("llm_cloud_consent", json!("true")),
            ("llm_protocol", json!("invented")),
        ] {
            let mut invalid = json.clone();
            invalid[key] = value;
            assert!(
                ImeSettings::from_json(&invalid.to_string()).is_err(),
                "{key}"
            );
        }
    }
    #[test]
    fn prediction_patch_is_validated_atomically_and_preserves_other_settings() {
        let mut settings = ImeSettings {
            language: BuiltinLanguage::Japanese,
            ..Default::default()
        };
        settings.provider.model = "llama3.2:1b".into();
        let before = settings.clone();
        PanelImeSettingsPatch::from_json(r#"{"llm_temperature_tenths":7}"#)
            .unwrap()
            .apply(&mut settings)
            .unwrap();
        assert_eq!(settings.provider.temperature_tenths, 7);
        let mut expected = before;
        expected.provider.temperature_tenths = 7;
        assert_eq!(settings, expected);
        for raw in [
            "{}",
            "null",
            r#"{"llm_model":"other"}"#,
            r#"{"llm_completion_mode":"deep","llm_timeout_ms":3000}"#,
            r#"{"llm_completion_mode":"deep","llm_cloud_consent":true}"#,
            r#"{"llm_enabled":true,"llm_temperature_tenths":11}"#,
            r#"{"llm_temperature_tenths":-1}"#,
            r#"{"llm_temperature_tenths":"7"}"#,
        ] {
            assert!(PanelImeSettingsPatch::from_json(raw).is_err(), "{raw}");
        }
        assert!(
            PanelImeSettingsPatch {
                enabled: Some(true),
                completion_mode: Some(PredictionOutput::SentenceContinuation),
                temperature_tenths: Some(11),
                shortcut_profile: None,
                shortcut_bindings: None,
            }
            .apply(&mut settings)
            .is_err()
        );
        assert_eq!(settings, expected);
    }
    #[test]
    fn english_is_the_default_without_overwriting_saved_language_choices() {
        assert_eq!(ImeSettings::default().language, BuiltinLanguage::English);
        assert_eq!(
            ImeSettings::from_json("{}").unwrap().language,
            BuiltinLanguage::English
        );
        for language in BuiltinLanguage::ALL {
            let raw = json!({"language":language.id()}).to_string();
            assert_eq!(ImeSettings::from_json(&raw).unwrap().language, language);
        }
    }
    #[test]
    fn settings_roundtrip_all_languages_without_input_history() {
        for language in BuiltinLanguage::ALL {
            let settings = ImeSettings {
                language,
                llm_enabled: true,
                ..Default::default()
            };
            let json = settings.to_json().to_string();
            assert_eq!(ImeSettings::from_json(&json).unwrap(), settings);
            assert!(!json.contains("context"));
        }
    }
    #[test]
    fn low_reasoning_profile_roundtrips_without_changing_input_preferences_or_authorizing() {
        let raw = r#"{"language":"ja","llm_enabled":true,"shortcut_profile":"home-row","llm_scope":"cloud","llm_protocol":"chat-completions-low","llm_endpoint":"https://models.example/v1/chat/completions","llm_model":"arbitrary-family","llm_api_key_env":"SYNTHETIC_REFERENCE","llm_timeout_ms":1400,"llm_temperature_tenths":7}"#;
        let settings = ImeSettings::from_json(raw).unwrap();
        assert_eq!(
            settings.provider.protocol,
            ModelProtocol::ChatCompletionsReasoning
        );
        assert!(!settings.provider.cloud_consent);
        assert_eq!(settings.language, BuiltinLanguage::Japanese);
        assert!(settings.llm_enabled);
        assert_eq!(settings.shortcut_profile, ShortcutProfile::HomeRow);
        assert_eq!(settings.provider.timeout_ms, 1400);
        assert_eq!(settings.provider.temperature_tenths, 7);
        assert_eq!(
            ImeSettings::from_json(&settings.to_json().to_string()).unwrap(),
            settings
        );
        assert_eq!(
            ImeSettings::default().provider.protocol,
            ModelProtocol::Auto
        );
    }

    #[test]
    fn bad_language_remote_endpoint_and_invalid_types_are_rejected() {
        for value in [
            r#"{"language":"zh-Hant"}"#,
            r#"{"llm_enabled":"true"}"#,
            r#"{"llm_endpoint":"http://example.com"}"#,
            r#"{"llm_timeout_ms":999999}"#,
            r#"{"llm_model":""}"#,
        ] {
            assert!(ImeSettings::from_json(value).is_err());
        }
    }
}
