//! Versioned, bounded view of the active native composition. No surrounding text
//! or committed history crosses this channel; private contexts are always blank.
use super::candidate_mix::{CandidateKind, CandidateSource, display_label_for_seed};
use super::{Candidate, InputSource, Mode, Snapshot};
use crate::languages::BuiltinLanguage;
use serde::Deserialize;
use serde_json::{Value, json};

pub const MAX_FRAME_BYTES: usize = 65536;
pub const MAX_TEXT_BYTES: usize = 8192;
pub const MAX_CANDIDATES: usize = 32;
pub const MAX_CURSOR_DIMENSION: u32 = 65_535;

/// Native IBus candidates keep the host's six-slot pages and absolute indices.
/// This is presentation state only; a page gesture is a revision-bound Select.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeCandidatePage {
    pub start: usize,
    pub total: usize,
    pub busy: bool,
}

impl NativeCandidatePage {
    pub const SIZE: usize = 6;

    pub fn new(selected: usize, total: usize, busy: bool) -> Self {
        Self {
            start: selected.min(total.saturating_sub(1)) / Self::SIZE * Self::SIZE,
            total,
            busy,
        }
    }

    pub fn count(self) -> usize {
        self.total.div_ceil(Self::SIZE)
    }

    pub fn target(self, forward: bool) -> Option<usize> {
        if self.busy || self.total == 0 {
            return None;
        }
        if forward {
            self.start
                .checked_add(Self::SIZE)
                .filter(|next| *next < self.total)
        } else {
            self.start.checked_sub(Self::SIZE)
        }
    }
}

/// Absolute screen pixels supplied by the native input client. Geometry is
/// independent of candidate revisions and never contains surrounding text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeCursorRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl NativeCursorRect {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Option<Self> {
        let width = u32::try_from(width).ok()?;
        let height = u32::try_from(height).ok()?;
        if width > MAX_CURSOR_DIMENSION || height == 0 || height > MAX_CURSOR_DIMENSION {
            return None;
        }
        x.checked_add(i32::try_from(width).ok()?)?;
        y.checked_add(i32::try_from(height).ok()?)?;
        Some(Self {
            x,
            y,
            width,
            height,
        })
    }

    fn parse(value: &Value) -> Result<Self, String> {
        let component = |key: &str| {
            value[key]
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .ok_or_else(|| "Invalid native cursor rectangle".to_string())
        };
        Self::new(
            component("x")?,
            component("y")?,
            component("width")?,
            component("height")?,
        )
        .ok_or_else(|| "Invalid native cursor rectangle".into())
    }
}

#[derive(Clone, Debug)]
pub enum NativeOperation {
    Commit(usize),
    Select(usize),
    Adopt(usize),
    /// Restore the host's last adoption only. Requires an owned edit receipt.
    UndoAdoption,
    Replace(String),
    Clear,
    /// Resolve Compose cancellation/adoption undo in the owning native host.
    Backspace,
    /// Continue the writing stream, honoring only an explicitly chosen row.
    Continue,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct NativeCandidate {
    pub text: String,
    pub label: String,
    pub kind: CandidateKind,
    pub source: CandidateSource,
    pub weight: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeComposition {
    pub host: String,
    pub context: u64,
    pub revision: u64,
    pub focused: bool,
    pub private: bool,
    pub cursor: Option<NativeCursorRect>,
    pub language: String,
    pub seed: String,
    pub selected: usize,
    pub candidates: Vec<NativeCandidate>,
}

/// Optional display metadata. No provider messages, credentials or model text
/// cross this channel, and a status change does not change an edit target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NativePrediction {
    Pending,
    DeepPending,
    Received,
    Timeout,
    Unavailable,
}

impl NativePrediction {
    pub(crate) fn from_engine(engine: &super::XRTabletImeEngine) -> Option<Self> {
        use super::PredictionStatus;
        use crate::prediction::{PredictionError, PredictionOutput};
        match engine.prediction_status() {
            PredictionStatus::Disabled | PredictionStatus::Idle => None,
            PredictionStatus::Pending => Some(
                if engine.prediction_output() == Some(PredictionOutput::SentenceContinuation) {
                    Self::DeepPending
                } else {
                    Self::Pending
                },
            ),
            PredictionStatus::Ready => Some(Self::Received),
            PredictionStatus::Unavailable => Some(match engine.prediction_error() {
                Some(PredictionError::Timeout) => Self::Timeout,
                _ => Self::Unavailable,
            }),
        }
    }
}

/// Only the subscription consumes presentation hints. Actions, assistant
/// authorizations and edit receipts still use the bare composition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeDisplayFrame {
    pub composition: NativeComposition,
    pub prediction: Option<NativePrediction>,
}

impl NativeDisplayFrame {
    pub fn parse(raw: &[u8]) -> Result<Self, String> {
        if raw.len() > MAX_FRAME_BYTES {
            return Err("Native frame too large".into());
        }
        let v: Value = serde_json::from_slice(raw).map_err(|_| "Invalid native frame")?;
        let composition = NativeComposition::from_json(&v)?;
        // Older hosts omit the hint. Ignore unknown future values without
        // throwing away an otherwise valid local candidate list.
        let prediction = v
            .get("prediction")
            .filter(|value| composition.visible() && value.is_string())
            .and_then(|value| NativePrediction::deserialize(value).ok());
        Ok(Self {
            composition,
            prediction,
        })
    }

    pub fn to_json(&self) -> Value {
        let mut v = self.composition.to_json();
        if self.composition.visible()
            && let Some(status) = self.prediction
        {
            v["prediction"] = json!(status);
        }
        v
    }
}

impl NativeComposition {
    pub fn visible(&self) -> bool {
        self.focused && !self.private && !self.seed.is_empty()
    }

    pub fn to_json(&self) -> Value {
        json!({"version":1,"host":self.host,"context":self.context,"revision":self.revision,
            "focused":self.focused,"private":self.private,"language":self.language,
            "cursor":self.cursor.map(|r| json!({"x":r.x,"y":r.y,"width":r.width,"height":r.height})),
            "seed":self.seed,"selected":self.selected,"candidates":self.candidates.iter()
                .map(|c| json!({"text":c.text,"label":c.label,"kind":c.kind.id(),"source":c.source.id(),"weight":c.weight,
                    "ibus_label":display_label_for_seed(&self.language,&self.seed,&c.text,c.kind,c.source,c.weight)})).collect::<Vec<_>>()})
    }

    pub fn parse(raw: &[u8]) -> Result<Self, String> {
        NativeDisplayFrame::parse(raw).map(|frame| frame.composition)
    }

    fn from_json(v: &Value) -> Result<Self, String> {
        let text = |value: &Value| -> Result<String, String> {
            let s = value.as_str().ok_or("Missing native text")?;
            if s.len() > MAX_TEXT_BYTES || s.chars().any(char::is_control) {
                return Err("Invalid native text".into());
            }
            Ok(s.into())
        };
        if v["version"] != 1 {
            return Err("Unsupported native protocol".into());
        }
        let host = text(&v["host"])?;
        if host.len() != 36 || !host.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
            return Err("Invalid host identity".into());
        }
        let language = text(&v["language"])?;
        if BuiltinLanguage::resolve(&language).is_none() {
            return Err("Unsupported native language".into());
        }
        let entries = v["candidates"]
            .as_array()
            .ok_or("Missing native candidates")?;
        if entries.len() > MAX_CANDIDATES {
            return Err("Too many native candidates".into());
        }
        let candidates = entries
            .iter()
            .map(|c| {
                Ok(NativeCandidate {
                    text: text(&c["text"])?,
                    label: text(&c["label"])?,
                    kind: c
                        .get("kind")
                        .map(|v| {
                            v.as_str()
                                .and_then(CandidateKind::parse)
                                .ok_or("Invalid candidate kind")
                        })
                        .transpose()?
                        .unwrap_or_default(),
                    source: c
                        .get("source")
                        .map(|v| {
                            v.as_str()
                                .and_then(CandidateSource::parse)
                                .ok_or("Invalid candidate source")
                        })
                        .transpose()?
                        .unwrap_or_default(),
                    weight: c
                        .get("weight")
                        .map(|v| {
                            v.as_u64()
                                .filter(|n| *n <= 100)
                                .ok_or("Invalid candidate weight")
                        })
                        .transpose()?
                        .unwrap_or(0) as u8,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let frame = Self {
            host,
            context: v["context"].as_u64().ok_or("Missing context")?,
            revision: v["revision"].as_u64().ok_or("Missing revision")?,
            focused: v["focused"].as_bool().ok_or("Missing focus")?,
            private: v["private"].as_bool().ok_or("Missing privacy")?,
            cursor: v
                .get("cursor")
                .filter(|value| !value.is_null())
                .map(NativeCursorRect::parse)
                .transpose()?,
            language,
            seed: text(&v["seed"])?,
            selected: v["selected"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .ok_or("Invalid selection")?,
            candidates,
        };
        if (!frame.focused || frame.private || frame.seed.is_empty())
            && (!frame.seed.is_empty() || !frame.candidates.is_empty())
        {
            return Err("Non-public native composition was not redacted".into());
        }
        if frame.selected >= frame.candidates.len().max(1) {
            return Err("Invalid native selection".into());
        }
        if (!frame.focused || frame.private) && frame.cursor.is_some() {
            return Err("Non-public native cursor was not redacted".into());
        }
        Ok(frame)
    }

    pub fn engine_candidates(&self) -> Vec<Candidate> {
        self.candidates
            .iter()
            .map(|c| Candidate {
                text: c.text.clone(),
                label: c.label.clone(),
                score: f32::from(c.weight),
                kind: c.kind,
                source: c.source,
            })
            .collect()
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            mode: if self.visible() {
                Mode::Composing
            } else {
                Mode::Idle
            },
            seed_text: self.seed.clone(),
            active_language: self.language.clone(),
            selected_index: self.selected,
            draft_text: self
                .candidates
                .get(self.selected)
                .map(|c| c.text.clone())
                .unwrap_or_default(),
            committed_text: String::new(),
            active_source: InputSource::HardwareKeyboard,
            candidate_labels: self.candidates.iter().map(|c| c.label.clone()).collect(),
            confidence: 1.0,
            degraded: false,
            warnings: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    pub fn sample() -> NativeComposition {
        NativeComposition {
            host: "00000000-0000-0000-0000-000000000001".into(),
            context: 1,
            revision: 2,
            focused: true,
            private: false,
            cursor: None,
            language: "en".into(),
            seed: "hel".into(),
            selected: 0,
            candidates: vec![NativeCandidate {
                text: "hello".into(),
                label: "hello · AI".into(),
                ..Default::default()
            }],
        }
    }
    #[test]
    fn prediction_is_optional_public_display_metadata_only() {
        let composition = sample();
        let display = NativeDisplayFrame {
            composition: composition.clone(),
            prediction: Some(NativePrediction::DeepPending),
        };
        let mut value = display.to_json();
        assert_eq!(value["prediction"], "deep_pending");
        let bytes = value.to_string();
        assert_eq!(
            NativeDisplayFrame::parse(bytes.as_bytes()).unwrap(),
            display
        );
        assert_eq!(
            NativeComposition::parse(bytes.as_bytes()).unwrap(),
            composition
        );
        for unknown in [json!("new_status"), json!({"received":null}), json!(42)] {
            value["prediction"] = unknown;
            let parsed = NativeDisplayFrame::parse(value.to_string().as_bytes()).unwrap();
            assert_eq!(parsed.prediction, None);
            assert_eq!(parsed.composition, composition);
        }
        let legacy = composition.to_json();
        assert_eq!(
            NativeDisplayFrame::parse(legacy.to_string().as_bytes())
                .unwrap()
                .prediction,
            None
        );
        for (focused, private) in [(false, false), (true, true), (true, false)] {
            let mut blank = display.clone();
            blank.composition.focused = focused;
            blank.composition.private = private;
            blank.composition.seed.clear();
            blank.composition.candidates.clear();
            let mut wire = blank.to_json();
            assert!(wire.get("prediction").is_none());
            wire["prediction"] = json!("deep_pending");
            assert_eq!(
                NativeDisplayFrame::parse(wire.to_string().as_bytes())
                    .unwrap()
                    .prediction,
                None
            );
        }
    }

    #[test]
    fn native_frame_roundtrip_preserves_full_candidates_and_selection() {
        let frame = sample();
        assert_eq!(
            NativeComposition::parse(frame.to_json().to_string().as_bytes()).unwrap(),
            frame
        );
        assert_eq!(frame.snapshot().candidate_labels, vec!["hello · AI"]);
        assert_eq!(frame.snapshot().committed_text, "");
    }

    #[test]
    fn optional_cursor_roundtrips_zero_width_and_legacy_frames() {
        let mut frame = sample();
        frame.cursor = NativeCursorRect::new(-1_900, -240, 0, 24);
        let value = frame.to_json();
        assert_eq!(
            NativeComposition::parse(value.to_string().as_bytes()).unwrap(),
            frame
        );
        for missing in [false, true] {
            let mut legacy = value.clone();
            if missing {
                legacy.as_object_mut().unwrap().remove("cursor");
            } else {
                legacy["cursor"] = Value::Null;
            }
            assert_eq!(
                NativeComposition::parse(legacy.to_string().as_bytes())
                    .unwrap()
                    .cursor,
                None
            );
        }
        frame.seed.clear();
        frame.candidates.clear();
        assert_eq!(
            NativeComposition::parse(frame.to_json().to_string().as_bytes()).unwrap(),
            frame
        );
    }

    #[test]
    fn invalid_native_cursor_rectangles_are_rejected() {
        let valid = json!({"x":100,"y":200,"width":0,"height":24});
        for (key, value) in [
            ("x", json!(i64::from(i32::MIN) - 1)),
            ("y", json!(i64::from(i32::MAX) + 1)),
            ("x", json!(1.5)),
            ("y", json!("200")),
            ("width", json!(-1)),
            ("height", json!(-1)),
            ("height", json!(0)),
            ("width", json!(MAX_CURSOR_DIMENSION + 1)),
            ("height", json!(MAX_CURSOR_DIMENSION + 1)),
            ("height", Value::Null),
        ] {
            let mut raw = sample().to_json();
            raw["cursor"] = valid.clone();
            raw["cursor"][key] = value;
            assert!(
                NativeComposition::parse(raw.to_string().as_bytes()).is_err(),
                "{raw}"
            );
        }
        for cursor in [
            json!([]),
            json!(42),
            json!({}),
            json!({"x":i32::MAX,"y":0,"width":1,"height":1}),
            json!({"x":0,"y":i32::MAX,"width":0,"height":1}),
        ] {
            let mut raw = sample().to_json();
            raw["cursor"] = cursor;
            assert!(NativeComposition::parse(raw.to_string().as_bytes()).is_err());
        }
        assert!(NativeCursorRect::new(i32::MIN, i32::MIN, 0, 1).is_some());
        assert!(NativeCursorRect::new(i32::MAX, i32::MAX - 1, 0, 1).is_some());
    }

    #[test]
    fn non_public_cursor_is_rejected_even_when_composition_is_empty() {
        for (focused, private) in [(false, false), (true, true), (false, true)] {
            let mut frame = sample();
            frame.seed.clear();
            frame.candidates.clear();
            frame.focused = focused;
            frame.private = private;
            frame.cursor = NativeCursorRect::new(100, 200, 0, 24);
            assert!(NativeComposition::parse(frame.to_json().to_string().as_bytes()).is_err());
            frame.cursor = None;
            assert!(NativeComposition::parse(frame.to_json().to_string().as_bytes()).is_ok());
        }
    }
    #[test]
    fn rejects_unredacted_private_unfocused_and_empty_frames() {
        for change in ["private", "focused", "seed"] {
            let mut value = sample().to_json();
            value[change] = match change {
                "private" => json!(true),
                "focused" => json!(false),
                _ => json!(""),
            };
            assert!(NativeComposition::parse(value.to_string().as_bytes()).is_err());
        }
    }
    #[test]
    fn rejects_invalid_versions_indices_text_and_oversized_frames() {
        for (key, value) in [
            ("version", json!(2)),
            ("selected", json!(22)),
            ("seed", json!("secret\n")),
            ("host", json!("bad")),
            ("language", json!("unknown")),
        ] {
            let mut raw = sample().to_json();
            raw[key] = value;
            assert!(NativeComposition::parse(raw.to_string().as_bytes()).is_err());
        }
        assert!(NativeComposition::parse(&vec![b' '; MAX_FRAME_BYTES + 1]).is_err());
    }

    #[test]
    fn optional_candidate_metadata_roundtrips_without_changing_plain_labels_or_commit_text() {
        let mut frame = sample();
        frame.candidates[0].kind = CandidateKind::Word;
        frame.candidates[0].source = CandidateSource::Model;
        frame.candidates[0].weight = 93;
        let mut value = frame.to_json();
        assert_eq!(value["candidates"][0]["ibus_label"], "hello ᵂᴬᴵ₉₃");
        let parsed = NativeComposition::parse(value.to_string().as_bytes()).unwrap();
        assert_eq!(parsed, frame);
        assert_eq!(parsed.engine_candidates()[0].text, "hello");
        assert_eq!(parsed.engine_candidates()[0].score, 93.0);
        assert_eq!(parsed.snapshot().candidate_labels, ["hello · AI"]);
        for key in ["kind", "source", "weight", "ibus_label"] {
            value["candidates"][0].as_object_mut().unwrap().remove(key);
        }
        let legacy = NativeComposition::parse(value.to_string().as_bytes()).unwrap();
        assert_eq!(legacy.candidates[0].kind, CandidateKind::Unspecified);
        assert_eq!(legacy.candidates[0].weight, 0);
    }

    #[test]
    fn invalid_candidate_metadata_is_rejected() {
        for (key, invalid) in [
            ("kind", json!("command")),
            ("source", json!("remote")),
            ("weight", json!(-1)),
            ("weight", json!(101)),
            ("weight", json!(0.5)),
            ("weight", json!("90")),
        ] {
            let mut value = sample().to_json();
            value["candidates"][0][key] = invalid;
            assert!(NativeComposition::parse(value.to_string().as_bytes()).is_err());
        }
    }
}
