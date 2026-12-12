//! The owner supplies the confirmed mode and revision. The optional language
//! fields record explicit choices only. Dispatch never persists a setting,
//! reads a draft or sends a translation request.

use super::authority::{SETTINGS_GRANTS, admit_operation, validate_grants_for};
use super::registry::{OperationId, Target};
use crate::languages::{BuiltinLanguage, translation::TranslationLanguage};
use crate::prediction::PredictionOutput;
use serde_json::{Value, json};

pub struct SettingsPreview {
    mode: PredictionOutput,
    input_language: Option<BuiltinLanguage>,
    translation_target: Option<TranslationLanguage>,
    revision: u64,
}

impl SettingsPreview {
    pub fn new(mode: PredictionOutput, revision: u64) -> Self {
        Self {
            mode,
            input_language: None,
            translation_target: None,
            revision,
        }
    }

    pub fn mode(&self) -> PredictionOutput {
        self.mode
    }

    pub fn input_language(&self) -> Option<BuiltinLanguage> {
        self.input_language
    }

    pub fn translation_target(&self) -> Option<TranslationLanguage> {
        self.translation_target
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Each accepted change consumes one revision, even for the same choice.
    pub fn dispatch(
        &mut self,
        name: &str,
        arguments: &Value,
        grants: &[String],
    ) -> Result<Value, &'static str> {
        let grants = validate_grants_for(grants, &SETTINGS_GRANTS)?;
        let spec = admit_operation(name, arguments, Target::Settings, &grants, self.revision)?;
        let advance = || self.revision.checked_add(1).ok_or("revision_exhausted");
        match spec.id {
            OperationId::SettingsRevision => return Ok(json!(self.revision.to_string())),
            OperationId::CompletionRead => return Ok(json!(self.mode.mode_id())),
            OperationId::CompletionSet => {
                let mode = arguments["mode"]
                    .as_str()
                    .and_then(PredictionOutput::from_mode_id)
                    .ok_or("invalid_completion_mode")?;
                self.revision = advance()?;
                self.mode = mode;
            }
            OperationId::InputLanguageSet => {
                let language = BuiltinLanguage::ALL
                    .into_iter()
                    .find(|language| arguments["language"] == language.id())
                    .ok_or("unsupported_language")?;
                self.revision = advance()?;
                self.input_language = Some(language);
            }
            OperationId::TranslationPrepare => {
                let target = TranslationLanguage::ALL
                    .into_iter()
                    .find(|target| arguments["target"] == target.id())
                    .ok_or("unsupported_translation_target")?;
                self.revision = advance()?;
                self.translation_target = Some(target);
            }
            _ => return Err("operation_unavailable_for_target"),
        }
        Ok(json!(self.revision.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SET: &str = "suzaku.completion.set";
    const READ: &str = "suzaku.completion.read";

    #[test]
    fn settings_are_scoped_to_explicit_read_and_completion_grants() {
        let mut state = SettingsPreview::new(PredictionOutput::default(), 17);
        let read = ["suzaku.read".to_owned()];
        let set = ["suzaku.completion".to_owned()];
        let change = json!({"mode":"deep","revision":"17"});
        assert_eq!(
            state.dispatch(READ, &json!({}), &set),
            Err("capability_denied")
        );
        assert_eq!(
            state.dispatch(SET, &change, &read),
            Err("capability_denied")
        );
        for grants in [
            vec!["suzaku.edit".into()],
            vec![set[0].clone(), set[0].clone()],
        ] {
            assert_eq!(state.dispatch(SET, &change, &grants), Err("invalid_grant"));
        }
        assert_eq!(
            state.dispatch("suzaku.seed.read", &json!({}), &read),
            Err("operation_unavailable_for_target")
        );
        assert_eq!(
            state.dispatch("suzaku.settings.revision", &json!({}), &read),
            Ok(json!("17"))
        );
        assert_eq!(
            state.dispatch(READ, &json!({}), &read),
            Ok(json!("standard"))
        );
        assert_eq!(state.dispatch(SET, &change, &set), Ok(json!("18")));
        assert_eq!(state.dispatch(SET, &change, &set), Err("stale_revision"));
        assert_eq!(state.dispatch(READ, &json!({}), &read), Ok(json!("deep")));
        assert_eq!(
            state.dispatch(SET, &json!({"mode":"standard","revision":"18"}), &set),
            Ok(json!("19"))
        );
        assert_eq!(state.mode(), PredictionOutput::default());
    }

    #[test]
    fn settings_preview_accepts_only_canonical_language_and_translation_choices() {
        let mut state = SettingsPreview::new(PredictionOutput::default(), 0);
        let input = "suzaku.settings.language.set";
        let target = "suzaku.translation.prepare";
        let input_grant = ["suzaku.language".into()];
        let target_grant = ["suzaku.translation".into()];
        assert_eq!(state.input_language(), None);
        assert_eq!(state.translation_target(), None);
        for invalid in ["zh", "zh-CN", "en-US", "ja_JP", "fr ", "DE", ""] {
            assert!(
                state
                    .dispatch(
                        input,
                        &json!({"language": invalid, "revision":"0"}),
                        &input_grant
                    )
                    .is_err()
            );
            assert!(
                state
                    .dispatch(
                        target,
                        &json!({"target": invalid, "revision":"0"}),
                        &target_grant
                    )
                    .is_err()
            );
        }
        assert_eq!(
            state.dispatch(
                input,
                &json!({"language":"ko","revision":"0"}),
                &input_grant
            ),
            Err("unsupported_language")
        );
        assert_eq!(
            state.dispatch(
                target,
                &json!({"target":"ko","text":"not allowed","revision":"0"}),
                &target_grant
            ),
            Err("invalid_fields")
        );
        assert_eq!(
            state.dispatch(
                input,
                &json!({"language":"ja","revision":"0"}),
                &target_grant
            ),
            Err("capability_denied")
        );
        assert_eq!(
            state.dispatch(target, &json!({"target":"ja","revision":"0"}), &input_grant),
            Err("capability_denied")
        );
        assert_eq!(
            state.dispatch(
                "suzaku.language.set",
                &json!({"language":"ja","revision":"0"}),
                &input_grant
            ),
            Err("operation_unavailable_for_target")
        );
        assert_eq!(state.revision(), 0);
        for language in BuiltinLanguage::ALL {
            let revision = state.revision().to_string();
            state
                .dispatch(
                    input,
                    &json!({"language":language.id(),"revision":revision}),
                    &input_grant,
                )
                .unwrap();
            assert_eq!(state.input_language(), Some(language));
            assert_eq!(state.translation_target(), None);
            assert_eq!(
                state.dispatch(
                    target,
                    &json!({"target":"ja","revision":revision}),
                    &target_grant
                ),
                Err("stale_revision")
            );
        }
        let saved = state.input_language();
        for language in TranslationLanguage::ALL {
            let revision = state.revision().to_string();
            state
                .dispatch(
                    target,
                    &json!({"target":language.id(),"revision":revision}),
                    &target_grant,
                )
                .unwrap();
            assert_eq!(state.translation_target(), Some(language));
            assert_eq!(state.input_language(), saved);
        }
        assert_eq!(state.revision(), 11);
        assert_eq!(state.mode(), PredictionOutput::default());
        let mut exhausted = SettingsPreview::new(PredictionOutput::default(), u64::MAX);
        let revision = u64::MAX.to_string();
        assert_eq!(
            exhausted.dispatch(
                input,
                &json!({"language":"ja","revision":revision}),
                &input_grant
            ),
            Err("revision_exhausted")
        );
        assert_eq!(
            exhausted.dispatch(
                target,
                &json!({"target":"ja","revision":revision}),
                &target_grant
            ),
            Err("revision_exhausted")
        );
        assert_eq!(exhausted.input_language(), None);
        assert_eq!(exhausted.translation_target(), None);
    }

    #[test]
    fn invalid_settings_never_change_mode_or_consume_the_revision() {
        let mut state = SettingsPreview::new(PredictionOutput::default(), u64::MAX - 1);
        let set = ["suzaku.completion".to_owned()];
        let revision = state.revision().to_string();
        for bad in [
            json!({"mode":"deep"}),
            json!({"mode":"deep","revision":revision, "llm_enabled":true}),
            json!({"mode":"deep","revision":u64::MAX - 1}),
            json!({"mode":"deep","revision":format!("0{revision}")}),
            json!({"mode":"Deep","revision":revision}),
            json!({"mode":"deep ","revision":revision}),
            json!({"mode":true,"revision":revision}),
        ] {
            assert!(state.dispatch(SET, &bad, &set).is_err());
            assert_eq!(state.mode(), PredictionOutput::default());
            assert_eq!(state.revision(), u64::MAX - 1);
        }
        let last = u64::MAX.to_string();
        assert_eq!(
            state.dispatch(SET, &json!({"mode":"standard","revision":revision}), &set),
            Ok(json!(last))
        );
        assert_eq!(
            state.dispatch(SET, &json!({"mode":"deep","revision":last}), &set),
            Err("revision_exhausted")
        );
        assert_eq!(state.revision(), u64::MAX);
        assert_eq!(state.mode(), PredictionOutput::default());
    }
}
