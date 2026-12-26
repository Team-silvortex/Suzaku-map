//! Phone keyboard preferences. A script can build an isolated list of proposals.
//! Only the Android owner can review and apply a change, with its own revision.
//! No script, grant or preview receipt is transferred to a device.
use super::{
    WorkerOptions,
    authority::{KEYBOARD_GRANTS, admit_operation, validate_grants_for},
    evaluate, prepare_task,
    registry::{Capability, OperationId, OperationSpec, Target},
};
use serde_json::{Value, json};
use std::{path::Path, time::Duration};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyboardSetting {
    Hand,
    NumberRow,
    Haptics,
    AutoCapitalization,
    Theme,
    DayNight,
}

impl KeyboardSetting {
    pub(super) const fn spec(self) -> OperationSpec {
        const SWITCH: &[(&str, &str)] = &[("state", "string"), ("revision", "integer")];
        let (name, parameters): (&str, &[(&str, &str)]) = match self {
            Self::Hand => (
                "suzaku.keyboard.hand",
                &[("hand", "string"), ("revision", "integer")],
            ),
            Self::NumberRow => ("suzaku.keyboard.number_row", SWITCH),
            Self::Haptics => ("suzaku.keyboard.haptics", SWITCH),
            Self::AutoCapitalization => ("suzaku.keyboard.auto_capitalization", SWITCH),
            Self::Theme => (
                "suzaku.keyboard.theme",
                &[("theme", "string"), ("revision", "integer")],
            ),
            Self::DayNight => (
                "suzaku.keyboard.day_night",
                &[
                    ("light", "string"),
                    ("dark", "string"),
                    ("revision", "integer"),
                ],
            ),
        };
        OperationSpec {
            id: OperationId::Keyboard(self),
            name,
            parameters,
            result: "integer",
            capability: Capability::Keyboard,
            mutates: true,
            local: false,
            native: false,
        }
    }

    pub(crate) fn command(self) -> &'static str {
        match self {
            Self::Hand => "hand",
            Self::NumberRow => "numbers",
            Self::Haptics => "haptics",
            Self::AutoCapitalization => "autocap",
            Self::Theme => "theme",
            Self::DayNight => "themes",
        }
    }

    fn choices(self) -> &'static [&'static str] {
        match self {
            Self::Hand => &["full", "left", "right"],
            Self::NumberRow | Self::Haptics | Self::AutoCapitalization => &["on", "off"],
            Self::Theme => &["suzaku", "baihu", "qinglong", "xuanwu", "system"],
            Self::DayNight => &["suzaku", "baihu", "qinglong", "xuanwu"],
        }
    }

    // Keep the command and JNI order separate from JSON object key order.
    pub(super) fn fields(self) -> impl Iterator<Item = &'static str> {
        self.spec()
            .parameters
            .iter()
            .map(|(key, _)| *key)
            .filter(|name| *name != "revision")
    }

    /// A closed vocabulary for the CLI, the model prompt and the phone parser.
    pub(crate) fn shape(self) -> Value {
        Value::Object(
            self.fields()
                .map(|key| (key.into(), json!(self.choices())))
                .collect(),
        )
    }

    #[cfg(any(target_os = "android", test))]
    pub(crate) fn parse(self, input: &str) -> Option<Value> {
        let mut args = input.split(' ');
        let mut values = serde_json::Map::new();
        for key in self.fields() {
            values.insert(key.into(), Value::from(args.next()?));
        }
        args.next().is_none().then_some(Value::Object(values))
    }

    /// Only exact enum members can cross JNI. A pair uses light then dark,
    /// independent of the order of keys in the incoming JSON object.
    pub(crate) fn prepare(self, arguments: &Value) -> Option<String> {
        let object = arguments.as_object()?;
        if object.len() != self.fields().count() {
            return None;
        }
        let values = self
            .fields()
            .map(|key| {
                let value = object.get(key)?.as_str()?;
                self.choices().contains(&value).then_some(value)
            })
            .collect::<Option<Vec<_>>>()?;
        Some(values.join(" "))
    }
}

#[derive(Default)]
pub(super) struct KeyboardPreview {
    revision: u64,
    proposals: Vec<Value>,
}

impl KeyboardPreview {
    pub(super) fn dispatch(
        &mut self,
        name: &str,
        arguments: &Value,
        grants: &[String],
    ) -> Result<Value, &'static str> {
        let grants = validate_grants_for(grants, &KEYBOARD_GRANTS)?;
        let spec = admit_operation(name, arguments, Target::Keyboard, &grants, self.revision)?;
        match spec.id {
            OperationId::SettingsRevision => {}
            OperationId::Keyboard(setting) => {
                let mut data = arguments.clone();
                data.as_object_mut()
                    .ok_or("invalid_fields")?
                    .remove("revision");
                setting.prepare(&data).ok_or("invalid_keyboard_setting")?;
                self.revision = self.revision.checked_add(1).ok_or("revision_exhausted")?;
                self.proposals
                    .push(json!({"operation": spec.name, "arguments": data}));
            }
            _ => return Err("operation_unavailable_for_target"),
        }
        Ok(json!(self.revision.to_string()))
    }
}

/// A successful report shows only proposals witnessed by this fresh preview.
/// It grants no authority over the user's keyboard or typing service.
pub fn preview(
    worker: &Path,
    source: &str,
    grants: &[String],
    timeout: Duration,
    arguments: Vec<(String, String)>,
    features: WorkerOptions,
) -> Result<Value, String> {
    let task = prepare_task(source, timeout, arguments, features)?;
    validate_grants_for(grants, &KEYBOARD_GRANTS)?;
    let mut state = KeyboardPreview::default();
    let (report, profile) = evaluate(worker, task, Target::Keyboard, grants, |request| {
        let name = request["operation"].as_str().ok_or("unknown_operation")?;
        state.dispatch(name, &request["arguments"], grants)
    })?;
    let mut result = json!({
        "schema_version":1, "kind":"suzaku_leselang_run", "mode":"isolated_keyboard_preview",
        "revision":state.revision.to_string(), "proposals":state.proposals,
        "effects":report["effects"], "evaluator":report, "persisted":false, "device_attached":false,
    });
    if let Some(sample) = profile {
        result["worker_profile"] = sample;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_reviewable_values_can_consume_the_isolated_revision() {
        let mut preview = KeyboardPreview::default();
        let grants = ["suzaku.keyboard".to_owned()];
        let op = "suzaku.keyboard.hand";
        let args = json!({"hand":"left","revision":"0"});
        assert_eq!(preview.dispatch(op, &args, &[]), Err("capability_denied"));
        assert_eq!(
            preview.dispatch(op, &args, &["suzaku.edit".into()]),
            Err("invalid_grant")
        );
        assert_eq!(
            preview.dispatch("suzaku.draft.clear", &json!({"revision":"0"}), &grants),
            Err("operation_unavailable_for_target")
        );
        assert_eq!(
            preview.dispatch(
                op,
                &json!({"hand":"left","revision":"0","key":"value"}),
                &grants
            ),
            Err("invalid_fields")
        );
        assert_eq!(
            preview.dispatch(op, &json!({"hand":"both","revision":"0"}), &grants),
            Err("invalid_keyboard_setting")
        );
        assert!(preview.proposals.is_empty());
        assert_eq!(preview.dispatch(op, &args, &grants), Ok(json!("1")));
        assert_eq!(preview.dispatch(op, &args, &grants), Err("stale_revision"));
        assert_eq!(
            preview.proposals,
            [json!({"operation":op,"arguments":{"hand":"left"}})]
        );
        preview.revision = u64::MAX;
        assert_eq!(
            preview.dispatch(
                op,
                &json!({"hand":"right","revision":u64::MAX.to_string()}),
                &grants
            ),
            Err("revision_exhausted")
        );
        assert_eq!(preview.proposals.len(), 1);
    }
}
