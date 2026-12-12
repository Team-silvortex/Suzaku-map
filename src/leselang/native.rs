//! Revision-bound preparation for the owning native composition controller.
//!
//! This module neither opens an IPC socket nor executes an edit. A trusted
//! owner queues each prepared operation at most once and supplies its own
//! authoritative, single-operation receipt to `accept`. A subscription frame
//! is not such a receipt: a later revision alone cannot prove execution.
//! Uncertain execution is never retried, rolled back, or treated as success.

use super::authority::{admit_operation, validate_grants};
use super::registry::{OperationId, Target};
use crate::ime::companion::{NativeCandidatePage, NativeComposition, NativeOperation};
use crate::languages::BuiltinLanguage;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

/// Only the trusted owner sees prepared operations; scripts receive a scalar
/// revision only after acknowledgement. In particular, preparation is not an
/// edit receipt. No Debug/Serialize implementation can expose draft contents.
pub enum NativeOutcome {
    Read(Value),
    Edit(PreparedNativeEdit),
}

/// A single-use preparation from this bridge and original target revision.
/// It has no public constructor and is intentionally neither Clone nor Debug.
pub struct PreparedNativeEdit {
    operation: NativeOperation,
    binding: EditBinding,
}

struct EditBinding {
    token: Arc<AtomicBool>,
    host: String,
    context: u64,
    revision: u64,
}

impl PreparedNativeEdit {
    /// Queue this existing semantic operation once in its owning controller.
    /// Never turn an unavailable controller or an unconfirmed result into a
    /// second send. The bridge performs no I/O and cannot enforce owner queues.
    pub fn operation(&self) -> &NativeOperation {
        &self.operation
    }

    pub fn origin_revision(&self) -> u64 {
        self.binding.revision
    }

    /// The owning queue shares revocation with the bridge, not a fresh flag
    /// that could outlive the authority which prepared this edit.
    #[cfg(target_os = "linux")]
    pub(super) fn cancellation(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.binding.token)
    }
}

/// An explicitly bound, process-local bridge. Construction grants nothing;
/// every operation is checked against the caller's explicit capabilities.
/// Pending edits, private fields and focus/context changes fail closed.
pub struct NativeOperationBridge {
    observed: NativeComposition,
    latest_seen: NativeComposition,
    grants: HashSet<String>,
    pending: Option<Arc<AtomicBool>>,
    uncertain: bool,
}

impl NativeOperationBridge {
    pub fn new(frame: &NativeComposition, grants: &[String]) -> Result<Self, &'static str> {
        validate_frame(frame)?;
        Ok(Self {
            observed: frame.clone(),
            latest_seen: frame.clone(),
            grants: validate_grants(grants)?,
            pending: None,
            uncertain: false,
        })
    }

    /// Change only authority, never target or input. Revoking/replacing grants
    /// while an edit is pending retires its token immediately. Regranting does
    /// not revive it; the owner must resolve uncertainty and explicitly rebind.
    pub fn set_grants(&mut self, grants: &[String]) -> Result<(), &'static str> {
        let grants = validate_grants(grants)?;
        if grants != self.grants {
            self.grants = grants;
            if self.pending.is_some() {
                self.mark_uncertain();
            }
        }
        Ok(())
    }

    /// Explicit owner recovery only. This never restores revoked permissions,
    /// resends a former edit, opens a socket, or pretends to undo an effect.
    /// The owner must have accounted for any outstanding operation beforehand.
    pub fn rebind(&mut self, frame: &NativeComposition) -> Result<(), &'static str> {
        // An attempted target transition retires the former preparation even
        // when the proposed replacement is private, unfocused or malformed.
        // Otherwise a failed rebind could leave an old edit acknowledgeable.
        self.mark_uncertain();
        validate_frame(frame)?;
        self.observed = frame.clone();
        self.latest_seen = frame.clone();
        self.pending = None;
        self.uncertain = false;
        Ok(())
    }

    /// Use when the owning action fails, times out, is cancelled or otherwise
    /// lacks a trustworthy receipt. It may already have changed native text.
    pub fn mark_uncertain(&mut self) {
        if let Some(token) = self.pending.take() {
            token.store(true, Ordering::Release);
        }
        self.uncertain = true;
    }

    /// Feed every authoritative owner update, including focus/privacy changes.
    /// This observes state only; it does not acknowledge an operation.
    pub fn observe_frame(&mut self, frame: &NativeComposition) -> Result<(), &'static str> {
        self.observe(frame)
    }

    pub fn is_uncertain(&self) -> bool {
        self.uncertain
    }

    pub fn has_pending_edit(&self) -> bool {
        self.pending.is_some()
    }

    /// Read or prepare against the latest authoritative frame from the owner.
    /// There is no Commit operation and no implicit change of host/context.
    pub fn dispatch(
        &mut self,
        name: &str,
        arguments: &Value,
        frame: &NativeComposition,
    ) -> Result<NativeOutcome, &'static str> {
        self.observe(frame)?;
        if self.pending.is_some() {
            return Err("native_operation_pending");
        }
        let specification = admit_operation(
            name,
            arguments,
            Target::Native,
            &self.grants,
            frame.revision,
        )?;
        if specification.mutates && frame.revision == u64::MAX {
            return Err("revision_exhausted");
        }

        let operation = match specification.id {
            OperationId::Revision => return read_integer(frame.revision),
            OperationId::DraftRead => {
                let draft = frame
                    .candidates
                    .get(frame.selected)
                    .map_or("", |candidate| candidate.text.as_str());
                return read_string(draft);
            }
            OperationId::SeedRead => return read_string(&frame.seed),
            OperationId::LanguageRead => return read_string(&frame.language),
            OperationId::CandidatesList | OperationId::CandidatesListAt => {
                return Ok(NativeOutcome::Read(json!(
                    frame
                        .candidates
                        .iter()
                        .map(|candidate| candidate.text.as_str())
                        .collect::<Vec<_>>()
                )));
            }
            OperationId::CandidatesCount => {
                return read_integer(frame.candidates.len() as u64);
            }
            OperationId::CandidatesSelected => {
                if frame.candidates.is_empty() {
                    return Err("no_candidates");
                }
                return read_integer(frame.selected as u64);
            }
            OperationId::CandidatesKind
            | OperationId::CandidatesSource
            | OperationId::CandidatesWeight
            | OperationId::CandidatesKindAt
            | OperationId::CandidatesSourceAt
            | OperationId::CandidatesWeightAt => {
                let index = usize::try_from(super::integer(&arguments["index"])?)
                    .map_err(|_| "invalid_candidate_index")?;
                let candidate = frame
                    .candidates
                    .get(index)
                    .ok_or("invalid_candidate_index")?;
                return match specification.id {
                    OperationId::CandidatesKind | OperationId::CandidatesKindAt => {
                        read_string(candidate.kind.id())
                    }
                    OperationId::CandidatesSource | OperationId::CandidatesSourceAt => {
                        read_string(candidate.source.id())
                    }
                    OperationId::CandidatesWeight | OperationId::CandidatesWeightAt => {
                        read_integer(u64::from(candidate.weight))
                    }
                    _ => unreachable!("metadata branch admits only metadata operations"),
                };
            }
            OperationId::CompositionMode => {
                return read_string(if frame.visible() { "composing" } else { "idle" });
            }
            OperationId::DraftReplace => {
                let text = arguments["text"].as_str().ok_or("invalid_draft")?;
                super::valid_draft(text)?;
                NativeOperation::Replace(text.into())
            }
            OperationId::DraftAppend => {
                let fragment = arguments["text"].as_str().ok_or("invalid_draft")?;
                super::valid_draft(fragment)?;
                let mut text = frame.seed.clone();
                text.push_str(fragment);
                super::valid_draft(&text)?;
                NativeOperation::Replace(text)
            }
            OperationId::DraftClear => NativeOperation::Clear,
            OperationId::DraftDeleteLast => {
                let mut text = frame.seed.clone();
                text.pop().ok_or("empty_draft")?;
                super::valid_draft(&text)?;
                NativeOperation::Replace(text)
            }
            OperationId::CandidatesSelect
            | OperationId::CandidatesAdopt
            | OperationId::CandidatesAdoptSelected => {
                let index = if specification.id == OperationId::CandidatesAdoptSelected {
                    if frame.candidates.is_empty() {
                        return Err("no_candidates");
                    }
                    // The validated frame stores an absolute index across all pages.
                    frame.selected
                } else {
                    usize::try_from(super::integer(&arguments["index"])?)
                        .map_err(|_| "invalid_candidate_index")?
                };
                let candidate = frame
                    .candidates
                    .get(index)
                    .ok_or("invalid_candidate_index")?;
                if frame.seed.is_empty() {
                    return Err("no_candidates");
                }
                if specification.id == OperationId::CandidatesSelect {
                    NativeOperation::Select(index)
                } else {
                    super::valid_draft(&candidate.text)?;
                    NativeOperation::Adopt(index)
                }
            }
            OperationId::CandidatesNext | OperationId::CandidatesPrevious => {
                if frame.candidates.is_empty() {
                    return Err("no_candidates");
                }
                let index = if specification.id == OperationId::CandidatesNext {
                    frame
                        .selected
                        .checked_add(1)
                        .filter(|next| *next < frame.candidates.len())
                } else {
                    frame.selected.checked_sub(1)
                }
                .ok_or("selection_boundary")?;
                NativeOperation::Select(index)
            }
            OperationId::CandidatesPageNext | OperationId::CandidatesPagePrevious => {
                if frame.candidates.is_empty() {
                    return Err("no_candidates");
                }
                let page = NativeCandidatePage::new(frame.selected, frame.candidates.len(), false);
                let next = specification.id == OperationId::CandidatesPageNext;
                NativeOperation::Select(page.target(next).ok_or("selection_boundary")?)
            }
            OperationId::CandidatesUndoAdoption => {
                if frame.seed.is_empty() {
                    return Err("empty_draft");
                }
                super::valid_draft(&frame.seed)?;
                NativeOperation::UndoAdoption
            }
            OperationId::DraftBackspace => NativeOperation::Backspace,
            OperationId::CompositionContinue => {
                // The public frame does not carry explicit-selection locking.
                // Do not guess which row Space will adopt. Require every
                // possible result to fit before asking the owning host.
                continuation_fits(&frame.seed)?;
                for candidate in &frame.candidates {
                    continuation_fits(&candidate.text)?;
                }
                NativeOperation::Continue
            }
            // Discovery and matching are target-bound. Keep this exhaustive so
            // adding an operation cannot silently gain native execution.
            OperationId::LanguageSet
            | OperationId::LanguagesList
            | OperationId::PredictionStatus
            | OperationId::SettingsRevision
            | OperationId::CompletionRead
            | OperationId::CompletionSet
            | OperationId::InputLanguageSet
            | OperationId::TranslationPrepare => {
                return Err("operation_unavailable_for_target");
            }
        };

        let token = Arc::new(AtomicBool::new(false));
        self.pending = Some(Arc::clone(&token));
        Ok(NativeOutcome::Edit(PreparedNativeEdit {
            operation,
            binding: EditBinding {
                token,
                host: frame.host.clone(),
                context: frame.context,
                revision: frame.revision,
            },
        }))
    }

    /// Accept only the trusted owner's authoritative result of this exact,
    /// once-queued operation. This must not receive an asynchronous subscriber
    /// snapshot or a script-supplied frame: a new revision cannot identify an
    /// action. The owner must associate its action acknowledgement with this
    /// preparation before invoking this method.
    ///
    /// Every rejection for the current preparation leaves execution uncertain;
    /// an old/cross-instance token does not disturb a different pending edit.
    pub fn accept(
        &mut self,
        prepared: &PreparedNativeEdit,
        receipt: &NativeComposition,
    ) -> Result<Value, &'static str> {
        if self.uncertain {
            return Err("native_execution_uncertain");
        }
        let Some(pending) = &self.pending else {
            return Err("no_pending_native_edit");
        };
        if !Arc::ptr_eq(pending, &prepared.binding.token) {
            return Err("invalid_prepared_native_edit");
        }
        let result = self.validate_receipt(prepared, receipt);
        if let Err(error) = result {
            self.mark_uncertain();
            return Err(error);
        }
        self.observed = receipt.clone();
        self.latest_seen = receipt.clone();
        if let Some(token) = self.pending.take() {
            token.store(true, Ordering::Release);
        }
        Ok(json!(receipt.revision.to_string()))
    }

    fn observe(&mut self, frame: &NativeComposition) -> Result<(), &'static str> {
        if self.uncertain {
            return Err("native_execution_uncertain");
        }
        if frame.host != self.observed.host || frame.context != self.observed.context {
            self.mark_uncertain();
            return Err("native_target_changed");
        }
        if let Err(error) = validate_frame(frame) {
            self.mark_uncertain();
            return Err(error);
        }
        if frame.revision < self.latest_seen.revision {
            return Err("stale_native_frame");
        }
        if frame.revision == self.latest_seen.revision
            && !same_composition(frame, &self.latest_seen)
        {
            self.mark_uncertain();
            return Err("native_frame_changed_without_revision");
        }
        // An outstanding operation owns its acknowledgement barrier. Do not
        // absorb a subscriber's update and later mistake it for that receipt.
        if self.pending.is_none() {
            self.observed = frame.clone();
        }
        self.latest_seen = frame.clone();
        Ok(())
    }

    fn validate_receipt(
        &self,
        prepared: &PreparedNativeEdit,
        receipt: &NativeComposition,
    ) -> Result<(), &'static str> {
        validate_frame(receipt)?;
        if receipt.host != prepared.binding.host
            || receipt.context != prepared.binding.context
            || receipt.host != self.observed.host
            || receipt.context != self.observed.context
            || prepared.binding.revision != self.observed.revision
        {
            return Err("native_target_changed");
        }
        if receipt.revision <= prepared.binding.revision {
            return Err("native_receipt_not_new");
        }
        if receipt.revision < self.latest_seen.revision {
            return Err("stale_native_receipt");
        }
        if receipt.revision == self.latest_seen.revision
            && !same_composition(receipt, &self.latest_seen)
        {
            return Err("native_receipt_mismatch");
        }
        if receipt.language != self.observed.language {
            return Err("native_receipt_mismatch");
        }
        let matches = match &prepared.operation {
            NativeOperation::Replace(text) => receipt.seed == *text,
            NativeOperation::Clear => receipt.seed.is_empty(),
            NativeOperation::Select(index) => {
                receipt.seed == self.observed.seed
                    && receipt.selected == *index
                    && receipt
                        .candidates
                        .get(*index)
                        .map(|candidate| &candidate.text)
                        == self
                            .observed
                            .candidates
                            .get(*index)
                            .map(|candidate| &candidate.text)
            }
            NativeOperation::Adopt(index) => self
                .observed
                .candidates
                .get(*index)
                .is_some_and(|candidate| receipt.seed == candidate.text),
            // These are host-owned semantic edits (Compose, explicit choice,
            // adoption undo). Do not invent their text from an old frame.
            NativeOperation::UndoAdoption => {
                super::valid_draft(&receipt.seed)?;
                !receipt.seed.is_empty() && receipt.seed != self.observed.seed
            }
            NativeOperation::Backspace | NativeOperation::Continue => {
                // An owner with additional Compose state may produce more
                // than the visible seed/candidates predicted. Never publish
                // an over-budget semantic result as a successful Lese edit.
                super::valid_draft(&receipt.seed)?;
                true
            }
            NativeOperation::Commit(_) => false,
        };
        if !matches {
            return Err("native_receipt_mismatch");
        }
        Ok(())
    }
}

fn validate_frame(frame: &NativeComposition) -> Result<(), &'static str> {
    if !frame.focused || frame.private {
        return Err("native_target_not_public");
    }
    if frame.host.len() != 36
        || frame.host.bytes().enumerate().any(|(index, byte)| {
            if [8, 13, 18, 23].contains(&index) {
                byte != b'-'
            } else {
                !byte.is_ascii_digit() && !(b'a'..=b'f').contains(&byte)
            }
        })
        || BuiltinLanguage::resolve(&frame.language).is_none()
        || frame.selected >= frame.candidates.len().max(1)
        || (frame.seed.is_empty() && !frame.candidates.is_empty())
    {
        return Err("invalid_native_frame");
    }
    bounded_string(&frame.seed)?;
    bounded_string(&frame.language)?;
    if frame.candidates.len() > crate::ime::companion::MAX_CANDIDATES
        || frame.candidates.len() > 64
        || frame
            .candidates
            .iter()
            .map(|candidate| candidate.text.len())
            .sum::<usize>()
            > 4096
    {
        return Err("oversized_native_candidates");
    }
    for candidate in &frame.candidates {
        bounded_string(&candidate.text)?;
        if candidate.label.len() > crate::ime::companion::MAX_TEXT_BYTES
            || candidate.label.chars().any(char::is_control)
            || candidate.weight > 100
        {
            return Err("invalid_native_candidate");
        }
    }
    Ok(())
}

fn bounded_string(text: &str) -> Result<(), &'static str> {
    if text.len() > 4096 || text.chars().any(char::is_control) {
        return Err("oversized_native_scalar");
    }
    Ok(())
}

fn continuation_fits(text: &str) -> Result<(), &'static str> {
    let mut continued = text.to_owned();
    continued.push(' ');
    super::valid_draft(&continued)
}

fn same_composition(left: &NativeComposition, right: &NativeComposition) -> bool {
    // Cursor-only movement intentionally does not create a text revision.
    left.host == right.host
        && left.context == right.context
        && left.revision == right.revision
        && left.focused == right.focused
        && left.private == right.private
        && left.language == right.language
        && left.seed == right.seed
        && left.selected == right.selected
        && left.candidates == right.candidates
}

fn read_integer(number: u64) -> Result<NativeOutcome, &'static str> {
    Ok(NativeOutcome::Read(json!(number.to_string())))
}

fn read_string(text: &str) -> Result<NativeOutcome, &'static str> {
    bounded_string(text)?;
    Ok(NativeOutcome::Read(json!(text)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ime::candidate_mix::{CandidateKind, CandidateSource};
    use crate::ime::companion::{NativeCandidate, NativeCursorRect};

    fn frame() -> NativeComposition {
        NativeComposition {
            host: "b59c20b6-82a7-44a7-87c9-7254f9cfc5de".into(),
            context: 12,
            revision: 41,
            focused: true,
            private: false,
            cursor: None,
            language: "en".into(),
            seed: "hel".into(),
            selected: 0,
            candidates: ["hello", "help"]
                .map(|text| NativeCandidate {
                    text: text.into(),
                    label: text.into(),
                    ..Default::default()
                })
                .into(),
        }
    }

    fn paged_frame(total: usize, selected: usize) -> NativeComposition {
        NativeComposition {
            selected,
            candidates: (0..total)
                .map(|index| NativeCandidate {
                    text: format!("candidate {index}"),
                    label: format!("label {index}"),
                    ..Default::default()
                })
                .collect(),
            ..frame()
        }
    }

    fn bridge(frame: &NativeComposition) -> NativeOperationBridge {
        NativeOperationBridge::new(frame, &["suzaku.read".into(), "suzaku.edit".into()]).unwrap()
    }

    fn read(outcome: NativeOutcome) -> Value {
        match outcome {
            NativeOutcome::Read(value) => value,
            NativeOutcome::Edit(_) => panic!("expected read"),
        }
    }

    fn edit(outcome: NativeOutcome) -> PreparedNativeEdit {
        match outcome {
            NativeOutcome::Edit(prepared) => prepared,
            NativeOutcome::Read(_) => panic!("expected preparation"),
        }
    }

    fn error<T>(result: Result<T, &'static str>) -> &'static str {
        match result {
            Ok(_) => panic!("expected static rejection"),
            Err(error) => error,
        }
    }

    #[test]
    fn native_bridge_construction_does_not_grant_and_keeps_preview_distinct_from_seed() {
        let frame = frame();
        let mut denied = NativeOperationBridge::new(&frame, &[]).unwrap();
        assert_eq!(
            error(denied.dispatch("suzaku.seed.read", &json!({}), &frame)),
            "capability_denied"
        );
        let mut bridge = bridge(&frame);
        assert_eq!(
            read(
                bridge
                    .dispatch("suzaku.seed.read", &json!({}), &frame)
                    .unwrap()
            ),
            "hel"
        );
        assert_eq!(
            read(
                bridge
                    .dispatch("suzaku.draft.read", &json!({}), &frame)
                    .unwrap()
            ),
            "hello"
        );
        assert_eq!(
            read(
                bridge
                    .dispatch("suzaku.revision", &json!({}), &frame)
                    .unwrap()
            ),
            "41"
        );
        for operation in [
            "suzaku.language.set",
            "suzaku.languages.list",
            "suzaku.prediction.status",
        ] {
            assert_eq!(
                error(bridge.dispatch(operation, &json!({}), &frame)),
                "operation_unavailable_for_target"
            );
        }
        assert_eq!(
            error(bridge.dispatch("suzaku.commit", &json!({}), &frame)),
            "unknown_operation"
        );
    }

    #[test]
    fn native_candidate_metadata_reads_typed_rows_without_mutation_or_decoration() {
        let mut frame = frame();
        frame.candidates = [
            (CandidateKind::Unspecified, CandidateSource::Local, 0),
            (CandidateKind::Literal, CandidateSource::Local, 100),
            (CandidateKind::Word, CandidateSource::Model, 42),
            (CandidateKind::Sentence, CandidateSource::Model, 99),
        ]
        .map(|(kind, source, weight)| NativeCandidate {
            text: "same opaque text".into(),
            label: "not a kind, source, or weight".into(),
            kind,
            source,
            weight,
        })
        .into();
        let before = frame.clone();
        let mut bridge = NativeOperationBridge::new(&frame, &["suzaku.read".into()]).unwrap();
        for (index, candidate) in frame.candidates.iter().enumerate() {
            for (operation, expected) in [
                ("suzaku.candidates.kind", candidate.kind.id().to_owned()),
                ("suzaku.candidates.source", candidate.source.id().to_owned()),
                ("suzaku.candidates.weight", candidate.weight.to_string()),
            ] {
                assert_eq!(
                    read(
                        bridge
                            .dispatch(operation, &json!({"index":index.to_string()}), &frame)
                            .unwrap()
                    ),
                    json!(expected),
                    "{operation} row {index}"
                );
                assert!(!bridge.has_pending_edit());
                assert!(!bridge.is_uncertain());
            }
        }
        assert_eq!(frame, before);
        assert_eq!(bridge.observed, before);
    }

    #[test]
    fn native_candidate_metadata_requires_read_grants_exact_fields_and_canonical_indices() {
        let frame = frame();
        for operation in [
            "suzaku.candidates.kind",
            "suzaku.candidates.source",
            "suzaku.candidates.weight",
        ] {
            for grants in [
                vec![],
                vec!["suzaku.edit".into()],
                vec!["suzaku.language".into()],
            ] {
                let mut denied = NativeOperationBridge::new(&frame, &grants).unwrap();
                assert_eq!(
                    error(denied.dispatch(operation, &json!({"index":"0"}), &frame)),
                    "capability_denied"
                );
                assert!(!denied.has_pending_edit());
                assert!(!denied.is_uncertain());
            }
            let mut bridge = bridge(&frame);
            for index in [
                json!(0),
                json!("00"),
                json!("-1"),
                json!("+1"),
                json!("1.0"),
                json!("18446744073709551616"),
            ] {
                assert_eq!(
                    error(bridge.dispatch(operation, &json!({"index":index}), &frame)),
                    "invalid_integer"
                );
            }
            for arguments in [
                json!({}),
                json!({"index":"0","revision":"41"}),
                json!({"index":"0","grants":["suzaku.read"]}),
                json!({"index":"0","unexpected":true}),
            ] {
                assert_eq!(
                    error(bridge.dispatch(operation, &arguments, &frame)),
                    "invalid_fields"
                );
            }
            for index in ["2", "18446744073709551615"] {
                assert_eq!(
                    error(bridge.dispatch(operation, &json!({"index":index}), &frame)),
                    "invalid_candidate_index"
                );
            }
            let mut empty = frame.clone();
            empty.revision += 1;
            empty.seed.clear();
            empty.candidates.clear();
            assert_eq!(
                error(bridge.dispatch(operation, &json!({"index":"0"}), &empty)),
                "invalid_candidate_index"
            );
            assert!(!bridge.has_pending_edit());
            assert!(!bridge.is_uncertain());
        }
    }

    #[test]
    fn native_candidate_metadata_respects_public_target_and_revision_boundaries() {
        let frame = frame();
        for operation in [
            "suzaku.candidates.kind",
            "suzaku.candidates.source",
            "suzaku.candidates.weight",
        ] {
            for boundary in ["focus", "privacy", "context", "host"] {
                let mut bridge = bridge(&frame);
                let mut changed = frame.clone();
                match boundary {
                    "focus" => changed.focused = false,
                    "privacy" => changed.private = true,
                    "context" => changed.context += 1,
                    _ => changed.host = "798c2c9f-c508-428a-baa9-be39b0721b2c".into(),
                }
                assert_eq!(
                    error(bridge.dispatch(operation, &json!({"index":"0"}), &changed)),
                    if matches!(boundary, "focus" | "privacy") {
                        "native_target_not_public"
                    } else {
                        "native_target_changed"
                    },
                    "{operation}: {boundary}"
                );
                assert!(bridge.is_uncertain());
                assert_eq!(
                    error(bridge.dispatch(operation, &json!({"index":"0"}), &frame)),
                    "native_execution_uncertain"
                );
            }
            let mut bridge = bridge(&frame);
            let mut newer = frame.clone();
            newer.revision += 1;
            bridge.observe_frame(&newer).unwrap();
            assert_eq!(
                error(bridge.dispatch(operation, &json!({"index":"0"}), &frame)),
                "stale_native_frame"
            );
            assert!(!bridge.is_uncertain());
        }
    }

    #[test]
    fn native_candidate_metadata_changes_without_a_revision_retire_the_binding() {
        let frame = frame();
        for metadata in ["kind", "source", "weight"] {
            let mut bridge = bridge(&frame);
            let mut changed = frame.clone();
            match metadata {
                "kind" => changed.candidates[0].kind = CandidateKind::Sentence,
                "source" => changed.candidates[0].source = CandidateSource::Model,
                _ => changed.candidates[0].weight = 100,
            }
            assert_eq!(
                error(bridge.dispatch(
                    &format!("suzaku.candidates.{metadata}"),
                    &json!({"index":"0"}),
                    &changed
                )),
                "native_frame_changed_without_revision"
            );
            assert!(bridge.is_uncertain());
            assert_eq!(
                error(bridge.dispatch("suzaku.seed.read", &json!({}), &frame)),
                "native_execution_uncertain"
            );
        }
    }

    #[test]
    fn native_candidate_metadata_cannot_bypass_an_unconfirmed_edit_or_cancellation() {
        let frame = frame();
        let mut bridge = bridge(&frame);
        let _prepared = edit(
            bridge
                .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        for operation in [
            "suzaku.candidates.kind",
            "suzaku.candidates.source",
            "suzaku.candidates.weight",
        ] {
            assert_eq!(
                error(bridge.dispatch(operation, &json!({"index":"0"}), &frame)),
                "native_operation_pending"
            );
        }
        bridge.mark_uncertain();
        for operation in [
            "suzaku.candidates.kind",
            "suzaku.candidates.source",
            "suzaku.candidates.weight",
        ] {
            assert_eq!(
                error(bridge.dispatch(operation, &json!({"index":"0"}), &frame)),
                "native_execution_uncertain"
            );
        }
    }

    fn fenced_candidate_arguments(operation: &str, revision: &str) -> Value {
        if operation == "suzaku.candidates.list_at" {
            json!({"revision":revision})
        } else {
            json!({"index":"0","revision":revision})
        }
    }

    const FENCED_CANDIDATE_READS: [&str; 4] = [
        "suzaku.candidates.list_at",
        "suzaku.candidates.kind_at",
        "suzaku.candidates.source_at",
        "suzaku.candidates.weight_at",
    ];

    #[test]
    fn native_fenced_candidate_reads_match_existing_values_without_mutation() {
        let mut frame = frame();
        frame.candidates[0].kind = CandidateKind::Word;
        frame.candidates[0].source = CandidateSource::Local;
        frame.candidates[0].weight = 0;
        frame.candidates[1].kind = CandidateKind::Sentence;
        frame.candidates[1].source = CandidateSource::Model;
        frame.candidates[1].weight = 100;
        frame.candidates[1].label = "opaque decoration, not candidate text".into();
        let before = frame.clone();
        let mut bridge = NativeOperationBridge::new(&frame, &["suzaku.read".into()]).unwrap();
        for operation in FENCED_CANDIDATE_READS {
            let indexed = operation != "suzaku.candidates.list_at";
            for index in 0..if indexed { frame.candidates.len() } else { 1 } {
                let mut arguments = fenced_candidate_arguments(operation, "41");
                if indexed {
                    arguments["index"] = json!(index.to_string());
                }
                let actual = read(bridge.dispatch(operation, &arguments, &frame).unwrap());
                arguments.as_object_mut().unwrap().remove("revision");
                let expected = read(
                    bridge
                        .dispatch(operation.trim_end_matches("_at"), &arguments, &frame)
                        .unwrap(),
                );
                assert_eq!(actual, expected, "{operation} row {index}");
                if !indexed {
                    assert_eq!(actual, json!(["hello", "help"]));
                }
                assert!(!bridge.has_pending_edit());
                assert!(!bridge.is_uncertain());
            }
        }
        assert_eq!(frame, before);
        assert_eq!(bridge.observed, before);
        assert_eq!(bridge.latest_seen, before);
    }

    #[test]
    fn native_fenced_candidate_reads_require_grants_exact_fields_and_canonical_revision() {
        let frame = frame();
        for operation in FENCED_CANDIDATE_READS {
            let arguments = fenced_candidate_arguments(operation, "41");
            for grants in [
                vec![],
                vec!["suzaku.edit".into()],
                vec!["suzaku.language".into()],
            ] {
                let mut denied = NativeOperationBridge::new(&frame, &grants).unwrap();
                assert_eq!(
                    error(denied.dispatch(operation, &arguments, &frame)),
                    "capability_denied"
                );
                assert!(!denied.has_pending_edit());
                assert!(!denied.is_uncertain());
            }
            let mut bridge = bridge(&frame);
            for revision in ["40", "42"] {
                assert_eq!(
                    error(bridge.dispatch(
                        operation,
                        &fenced_candidate_arguments(operation, revision),
                        &frame,
                    )),
                    "stale_revision",
                    "{operation}: {revision}"
                );
            }
            for revision in [
                json!(41),
                json!("041"),
                json!("-1"),
                json!("+41"),
                json!("41.0"),
                json!("18446744073709551616"),
                Value::Null,
            ] {
                let mut invalid = arguments.clone();
                invalid["revision"] = revision;
                assert_eq!(
                    error(bridge.dispatch(operation, &invalid, &frame)),
                    "invalid_integer"
                );
            }
            let mut missing = arguments.clone();
            missing.as_object_mut().unwrap().remove("revision");
            let mut extra = arguments.clone();
            extra["force"] = json!(true);
            for invalid in [json!({}), missing, extra] {
                assert_eq!(
                    error(bridge.dispatch(operation, &invalid, &frame)),
                    "invalid_fields"
                );
            }
            if operation == "suzaku.candidates.list_at" {
                let mut invalid = arguments.clone();
                invalid["index"] = json!("0");
                assert_eq!(
                    error(bridge.dispatch(operation, &invalid, &frame)),
                    "invalid_fields"
                );
            } else {
                for index in [json!(0), json!("00"), json!("-1"), json!("+1")] {
                    let mut invalid = arguments.clone();
                    invalid["index"] = index;
                    assert_eq!(
                        error(bridge.dispatch(operation, &invalid, &frame)),
                        "invalid_integer"
                    );
                }
                for index in ["2", "18446744073709551615"] {
                    assert_eq!(
                        error(bridge.dispatch(
                            operation,
                            &json!({"index":index,"revision":"41"}),
                            &frame,
                        )),
                        "invalid_candidate_index"
                    );
                }
                assert_eq!(
                    error(bridge.dispatch(
                        operation,
                        &json!({"index":"2","revision":"40"}),
                        &frame,
                    )),
                    "stale_revision",
                    "the revision fence precedes row lookup"
                );
            }
            assert_eq!(bridge.observed, frame);
            assert!(!bridge.has_pending_edit());
            assert!(!bridge.is_uncertain());
        }
    }

    #[test]
    fn native_fenced_candidate_reads_allow_max_revision_and_explicit_empty_results() {
        for revision in [41, u64::MAX] {
            let mut frame = frame();
            frame.revision = revision;
            let revision = revision.to_string();
            let mut bridge = bridge(&frame);
            for operation in FENCED_CANDIDATE_READS {
                let mut arguments = fenced_candidate_arguments(operation, &revision);
                let actual = read(bridge.dispatch(operation, &arguments, &frame).unwrap());
                arguments.as_object_mut().unwrap().remove("revision");
                assert_eq!(
                    actual,
                    read(
                        bridge
                            .dispatch(operation.trim_end_matches("_at"), &arguments, &frame)
                            .unwrap()
                    )
                );
            }
            frame.seed.clear();
            frame.candidates.clear();
            let mut empty = NativeOperationBridge::new(&frame, &["suzaku.read".into()]).unwrap();
            for operation in FENCED_CANDIDATE_READS {
                let result = empty.dispatch(
                    operation,
                    &fenced_candidate_arguments(operation, &revision),
                    &frame,
                );
                if operation == "suzaku.candidates.list_at" {
                    assert_eq!(read(result.unwrap()), json!([]));
                } else {
                    assert_eq!(error(result), "invalid_candidate_index");
                }
                assert!(!empty.has_pending_edit());
                assert!(!empty.is_uncertain());
            }
        }
    }

    #[test]
    fn native_fenced_candidate_reads_reject_owner_updates_between_calls() {
        let frame = frame();
        for operation in FENCED_CANDIDATE_READS {
            let mut bridge = bridge(&frame);
            read(
                bridge
                    .dispatch(
                        operation,
                        &fenced_candidate_arguments(operation, "41"),
                        &frame,
                    )
                    .unwrap(),
            );
            let mut updated = frame.clone();
            updated.revision += 1;
            updated.candidates[0].text = "new candidate at the same index".into();
            updated.candidates[0].kind = CandidateKind::Sentence;
            updated.candidates[0].source = CandidateSource::Model;
            updated.candidates[0].weight = 99;
            bridge.observe_frame(&updated).unwrap();
            assert_eq!(
                error(bridge.dispatch(
                    operation,
                    &fenced_candidate_arguments(operation, "41"),
                    &updated,
                )),
                "stale_revision"
            );
            let mut arguments = fenced_candidate_arguments(operation, "42");
            let actual = read(bridge.dispatch(operation, &arguments, &updated).unwrap());
            arguments.as_object_mut().unwrap().remove("revision");
            assert_eq!(
                actual,
                read(
                    bridge
                        .dispatch(operation.trim_end_matches("_at"), &arguments, &updated)
                        .unwrap()
                )
            );
            assert_eq!(
                error(bridge.dispatch(
                    operation,
                    &fenced_candidate_arguments(operation, "41"),
                    &frame,
                )),
                "stale_native_frame"
            );
            assert!(!bridge.has_pending_edit());
            assert!(!bridge.is_uncertain());
        }
    }

    #[test]
    fn native_fenced_candidate_reads_preserve_target_metadata_and_pending_barriers() {
        let frame = frame();
        for operation in FENCED_CANDIDATE_READS {
            let arguments = fenced_candidate_arguments(operation, "41");
            for boundary in [
                "focus", "privacy", "context", "host", "kind", "source", "weight",
            ] {
                let mut bridge = bridge(&frame);
                let mut changed = frame.clone();
                match boundary {
                    "focus" => changed.focused = false,
                    "privacy" => changed.private = true,
                    "context" => changed.context += 1,
                    "host" => changed.host = "798c2c9f-c508-428a-baa9-be39b0721b2c".into(),
                    "kind" => changed.candidates[0].kind = CandidateKind::Sentence,
                    "source" => changed.candidates[0].source = CandidateSource::Model,
                    _ => changed.candidates[0].weight = 100,
                }
                let expected = match boundary {
                    "focus" | "privacy" => "native_target_not_public",
                    "context" | "host" => "native_target_changed",
                    _ => "native_frame_changed_without_revision",
                };
                assert_eq!(
                    error(bridge.dispatch(operation, &arguments, &changed)),
                    expected,
                    "{operation}: {boundary}"
                );
                assert!(bridge.is_uncertain());
                assert_eq!(
                    error(bridge.dispatch(operation, &arguments, &frame)),
                    "native_execution_uncertain"
                );
            }
        }
        let mut bridge = bridge(&frame);
        let _prepared = edit(
            bridge
                .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        for operation in FENCED_CANDIDATE_READS {
            assert_eq!(
                error(bridge.dispatch(
                    operation,
                    &fenced_candidate_arguments(operation, "41"),
                    &frame
                )),
                "native_operation_pending"
            );
            assert!(bridge.has_pending_edit());
            assert!(!bridge.is_uncertain());
        }
        bridge.mark_uncertain();
        for operation in FENCED_CANDIDATE_READS {
            assert_eq!(
                error(bridge.dispatch(
                    operation,
                    &fenced_candidate_arguments(operation, "41"),
                    &frame
                )),
                "native_execution_uncertain"
            );
            assert!(!bridge.has_pending_edit());
            assert!(bridge.is_uncertain());
        }
    }

    #[test]
    fn native_bridge_preserves_literal_append_and_deletes_one_unicode_scalar() {
        let mut frame = frame();
        frame.seed = "  猫😀 ".into();
        let mut bridge = bridge(&frame);
        let append = edit(
            bridge
                .dispatch(
                    "suzaku.draft.append",
                    &json!({"text":" tail  ","revision":"41"}),
                    &frame,
                )
                .unwrap(),
        );
        assert!(
            matches!(append.operation(), NativeOperation::Replace(text) if text == "  猫😀  tail  ")
        );
        assert_eq!(frame.seed, "  猫😀 ");
        frame.seed = "  猫😀  tail  ".into();
        frame.revision += 1;
        assert_eq!(bridge.accept(&append, &frame).unwrap(), "42");

        frame.seed = "猫😀".into();
        frame.revision += 1;
        let delete = edit(
            bridge
                .dispatch(
                    "suzaku.draft.delete_last",
                    &json!({"revision":"43"}),
                    &frame,
                )
                .unwrap(),
        );
        assert!(matches!(delete.operation(), NativeOperation::Replace(text) if text == "猫"));
    }

    #[test]
    fn native_bridge_uses_semantic_edits_without_commit_or_text_guessing() {
        let frame = frame();
        for (operation, expected) in [
            ("suzaku.candidates.adopt", "adopt"),
            ("suzaku.candidates.undo_adoption", "undo"),
            ("suzaku.draft.backspace", "backspace"),
            ("suzaku.composition.continue", "continue"),
            ("suzaku.draft.clear", "clear"),
        ] {
            let mut bridge = bridge(&frame);
            let arguments = if expected == "adopt" {
                json!({"index":"1","revision":"41"})
            } else {
                json!({"revision":"41"})
            };
            let prepared = edit(bridge.dispatch(operation, &arguments, &frame).unwrap());
            assert!(matches!(
                (expected, prepared.operation()),
                ("adopt", NativeOperation::Adopt(1))
                    | ("undo", NativeOperation::UndoAdoption)
                    | ("backspace", NativeOperation::Backspace)
                    | ("continue", NativeOperation::Continue)
                    | ("clear", NativeOperation::Clear)
            ));
            assert!(bridge.has_pending_edit());
            assert_eq!(frame.seed, "hel");
        }
    }

    #[test]
    fn undo_adoption_requires_a_current_nonempty_draft_and_never_takes_replacement_text() {
        let name = "suzaku.candidates.undo_adoption";
        let args = json!({"revision":"41"});
        let initial = frame();
        let mut denied = NativeOperationBridge::new(&initial, &["suzaku.read".into()]).unwrap();
        assert_eq!(
            error(denied.dispatch(name, &args, &initial)),
            "capability_denied"
        );
        let mut owner = bridge(&initial);
        for (arguments, code) in [
            (json!({"revision":"40"}), "stale_revision"),
            (json!({"revision":"41","text":"guessed"}), "invalid_fields"),
        ] {
            assert_eq!(error(owner.dispatch(name, &arguments, &initial)), code);
        }
        assert!(!owner.has_pending_edit());
        for (seed, code) in [
            (String::new(), "empty_draft"),
            ("界".repeat(257), "invalid_draft"),
        ] {
            let current = NativeComposition {
                seed,
                candidates: vec![],
                ..frame()
            };
            let mut owner = bridge(&current);
            assert_eq!(error(owner.dispatch(name, &args, &current)), code);
            assert!(!owner.has_pending_edit());
        }
    }

    #[test]
    fn undo_adoption_rejects_a_noop_or_wrong_target_and_bounds_hidden_backspace_results() {
        let initial = frame();
        let undo = "suzaku.candidates.undo_adoption";
        for (name, seed, context, code) in [
            (undo, initial.seed.clone(), 12, "native_receipt_mismatch"),
            (undo, String::new(), 12, "native_receipt_mismatch"),
            (undo, "other".into(), 13, "native_target_changed"),
            (undo, "界".repeat(257), 12, "invalid_draft"),
            (
                "suzaku.draft.backspace",
                "界".repeat(257),
                12,
                "invalid_draft",
            ),
        ] {
            let mut owner = bridge(&initial);
            let prepared = edit(
                owner
                    .dispatch(name, &json!({"revision":"41"}), &initial)
                    .unwrap(),
            );
            let receipt = NativeComposition {
                seed,
                context,
                revision: initial.revision + 1,
                candidates: vec![],
                ..initial.clone()
            };
            assert_eq!(error(owner.accept(&prepared, &receipt)), code);
            assert!(owner.is_uncertain());
        }
    }

    #[test]
    fn adopt_selected_binds_the_absolute_highlight_and_requires_its_text_in_the_receipt() {
        let name = "suzaku.candidates.adopt_selected";
        let args = json!({"revision":"41"});
        for selected in [0, 6, 31] {
            let frame = paged_frame(32, selected);
            let mut bridge = bridge(&frame);
            let prepared = edit(bridge.dispatch(name, &args, &frame).unwrap());
            assert!(matches!(prepared.operation(), NativeOperation::Adopt(i) if *i == selected));
            let mut receipt = frame.clone();
            receipt.revision += 1;
            receipt.seed = frame.candidates[selected].text.clone();
            receipt.selected = 0;
            receipt.candidates.clear();
            assert_eq!(bridge.accept(&prepared, &receipt).unwrap(), json!("42"));
            assert_eq!(
                error(bridge.dispatch(name, &args, &receipt)),
                "stale_revision"
            );
        }

        let frame = paged_frame(7, 6);
        let mut bridge = bridge(&frame);
        let prepared = edit(bridge.dispatch(name, &args, &frame).unwrap());
        let mut receipt = frame.clone();
        receipt.revision += 1;
        receipt.seed = frame.candidates[0].text.clone();
        assert_eq!(
            error(bridge.accept(&prepared, &receipt)),
            "native_receipt_mismatch"
        );
        assert!(bridge.is_uncertain());
    }

    #[test]
    fn adopt_selected_refuses_missing_invalid_or_over_budget_rows_before_preparation() {
        let name = "suzaku.candidates.adopt_selected";
        let args = json!({"revision":"41"});
        let frame = paged_frame(7, 6);
        let mut denied = NativeOperationBridge::new(&frame, &["suzaku.read".into()]).unwrap();
        assert_eq!(
            error(denied.dispatch(name, &args, &frame)),
            "capability_denied"
        );
        let mut owner = bridge(&frame);
        assert_eq!(
            error(owner.dispatch(name, &json!({"revision":"41","index":"0"}), &frame)),
            "invalid_fields"
        );
        assert!(!owner.has_pending_edit());

        let mut oversized = frame.clone();
        oversized.candidates[6].text = "界".repeat(257);
        for (mut changed, reason) in [
            (paged_frame(0, 0), "no_candidates"),
            (oversized, "invalid_draft"),
            (paged_frame(7, 7), "invalid_native_frame"),
        ] {
            let mut owner = bridge(&frame);
            changed.revision += 1;
            assert_eq!(
                error(owner.dispatch(name, &json!({"revision":"42"}), &changed)),
                reason
            );
            assert!(!owner.has_pending_edit());
        }
    }

    #[test]
    fn continuation_receipts_cannot_expand_past_the_budget_through_hidden_compose_state() {
        let mut original = frame();
        original.seed = "x".repeat(255);
        original.candidates.clear();
        let mut bridge = bridge(&original);
        let prepared = edit(
            bridge
                .dispatch(
                    "suzaku.composition.continue",
                    &json!({"revision":"41"}),
                    &original,
                )
                .unwrap(),
        );
        let mut receipt = original.clone();
        receipt.revision += 1;
        receipt.seed.push_str("界界");
        assert_eq!(receipt.seed.chars().count(), 257);
        assert!(
            validate_frame(&receipt).is_ok(),
            "the native public frame is otherwise valid"
        );
        assert_eq!(error(bridge.accept(&prepared, &receipt)), "invalid_draft");
        assert!(
            bridge.is_uncertain(),
            "the owner may already have executed; do not claim rollback"
        );
    }

    #[test]
    fn native_bridge_requires_exact_revision_types_bounds_and_real_selection_moves() {
        let frame = frame();
        let mut bridge = bridge(&frame);
        for arguments in [
            json!({"revision":41}),
            json!({"revision":"041"}),
            json!({"revision":"40"}),
        ] {
            assert!(
                bridge
                    .dispatch("suzaku.draft.clear", &arguments, &frame)
                    .is_err()
            );
        }
        assert_eq!(
            error(bridge.dispatch(
                "suzaku.candidates.previous",
                &json!({"revision":"41"}),
                &frame
            )),
            "selection_boundary"
        );
        assert_eq!(
            error(bridge.dispatch(
                "suzaku.candidates.select",
                &json!({"revision":"41","index":"2"}),
                &frame
            )),
            "invalid_candidate_index"
        );
        assert!(
            bridge
                .dispatch(
                    "suzaku.draft.append",
                    &json!({"revision":"41","text":"x".repeat(254)}),
                    &frame
                )
                .is_err()
        );
        let prepared = edit(
            bridge
                .dispatch("suzaku.candidates.next", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        assert!(matches!(prepared.operation(), NativeOperation::Select(1)));
    }

    #[test]
    fn native_page_selects_exact_absolute_first_row_and_checks_its_receipt() {
        let next = "suzaku.candidates.page_next";
        let previous = "suzaku.candidates.page_previous";
        let args = json!({"revision":"41"});
        for (total, selected, name, target) in [
            (7, 5, next, 6),
            (13, 7, next, 12),
            (13, 12, previous, 6),
            (12, 11, previous, 0),
            (32, 25, next, 30),
            (32, 31, previous, 24),
        ] {
            let frame = paged_frame(total, selected);
            let mut bridge = bridge(&frame);
            let prepared = edit(bridge.dispatch(name, &args, &frame).unwrap());
            assert!(
                matches!(prepared.operation(),NativeOperation::Select(index) if *index==target)
            );
            let mut receipt = frame.clone();
            receipt.revision += 1;
            receipt.selected = target;
            assert_eq!(bridge.accept(&prepared, &receipt).unwrap(), json!("42"));
            assert_eq!(
                error(bridge.dispatch(name, &args, &receipt)),
                "stale_revision"
            );
        }
        let frame = paged_frame(10, 1);
        let mut bridge = bridge(&frame);
        let prepared = edit(bridge.dispatch(next, &args, &frame).unwrap());
        let mut receipt = frame.clone();
        receipt.selected = 6;
        receipt.revision += 1;
        receipt.candidates[6].text = "replacement".into();
        assert_eq!(
            error(bridge.accept(&prepared, &receipt)),
            "native_receipt_mismatch"
        );
    }

    #[test]
    fn native_page_does_not_wrap_or_fall_back_to_a_row_move() {
        for (total, selected, name, reason) in [
            (0, 0, "suzaku.candidates.page_next", "no_candidates"),
            (6, 0, "suzaku.candidates.page_next", "selection_boundary"),
            (
                7,
                5,
                "suzaku.candidates.page_previous",
                "selection_boundary",
            ),
            (32, 30, "suzaku.candidates.page_next", "selection_boundary"),
        ] {
            let frame = paged_frame(total, selected);
            let mut bridge = bridge(&frame);
            let args = json!({"revision":"41"});
            assert_eq!(error(bridge.dispatch(name, &args, &frame)), reason);
            let mut denied = NativeOperationBridge::new(&frame, &["suzaku.read".into()]).unwrap();
            assert_eq!(
                error(denied.dispatch(name, &args, &frame)),
                "capability_denied"
            );
            assert!(!bridge.has_pending_edit());
        }
    }

    #[test]
    fn native_bridge_single_flight_and_receipts_never_invent_success() {
        let frame = frame();
        let mut bridge = bridge(&frame);
        let prepared = edit(
            bridge
                .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        assert_eq!(
            error(bridge.dispatch("suzaku.seed.read", &json!({}), &frame)),
            "native_operation_pending"
        );
        assert_eq!(
            error(bridge.accept(&prepared, &frame)),
            "native_receipt_not_new"
        );
        assert!(bridge.is_uncertain());
        assert_eq!(
            error(bridge.dispatch("suzaku.seed.read", &json!({}), &frame)),
            "native_execution_uncertain"
        );
        bridge.rebind(&frame).unwrap();
        assert_eq!(
            error(bridge.accept(&prepared, &frame)),
            "no_pending_native_edit"
        );
        let replacement = edit(
            bridge
                .dispatch(
                    "suzaku.draft.replace",
                    &json!({"revision":"41","text":"different"}),
                    &frame,
                )
                .unwrap(),
        );
        let mut mismatch = frame.clone();
        mismatch.revision += 1;
        assert_eq!(
            error(bridge.accept(&replacement, &mismatch)),
            "native_receipt_mismatch"
        );
        assert!(bridge.is_uncertain());
    }

    #[test]
    fn native_bridge_context_focus_and_privacy_changes_retire_bindings_permanently() {
        let frame = frame();
        let mut changed_context = frame.clone();
        changed_context.context += 1;
        let mut changed_host = frame.clone();
        changed_host.host = "798c2c9f-c508-428a-baa9-be39b0721b2c".into();
        for changed in [changed_context, changed_host] {
            let mut bridge = bridge(&frame);
            assert_eq!(
                error(bridge.dispatch("suzaku.seed.read", &json!({}), &changed)),
                "native_target_changed"
            );
            assert_eq!(
                error(bridge.dispatch("suzaku.seed.read", &json!({}), &frame)),
                "native_execution_uncertain"
            );
        }
        for (focused, private) in [(false, false), (true, true)] {
            let mut bridge = bridge(&frame);
            let mut changed = frame.clone();
            changed.focused = focused;
            changed.private = private;
            assert_eq!(
                error(bridge.dispatch("suzaku.seed.read", &json!({}), &changed)),
                "native_target_not_public"
            );
            assert!(bridge.is_uncertain());
            assert!(NativeOperationBridge::new(&changed, &[]).is_err());
        }
    }

    #[test]
    fn native_bridge_grant_changes_and_cross_instance_tokens_cannot_revive_edits() {
        let frame = frame();
        let mut first = bridge(&frame);
        let mut second = bridge(&frame);
        let first_edit = edit(
            first
                .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        let second_edit = edit(
            second
                .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        let mut receipt = frame.clone();
        receipt.revision += 1;
        receipt.seed.clear();
        receipt.candidates.clear();
        assert_eq!(
            error(second.accept(&first_edit, &receipt)),
            "invalid_prepared_native_edit"
        );
        assert_eq!(second.accept(&second_edit, &receipt).unwrap(), "42");
        first.set_grants(&[]).unwrap();
        assert!(first.is_uncertain());
        first
            .set_grants(&["suzaku.read".into(), "suzaku.edit".into()])
            .unwrap();
        assert_eq!(
            error(first.accept(&first_edit, &receipt)),
            "native_execution_uncertain"
        );
        first.set_grants(&[]).unwrap();
        first.rebind(&frame).unwrap();
        assert_eq!(
            error(first.dispatch("suzaku.seed.read", &json!({}), &frame)),
            "capability_denied"
        );
        assert_eq!(error(first.set_grants(&["*".into()])), "invalid_grant");
    }

    #[test]
    fn native_bridge_accepts_only_new_owner_receipt_and_never_replays_token() {
        let frame = frame();
        let mut bridge = bridge(&frame);
        let prepared = edit(
            bridge
                .dispatch(
                    "suzaku.candidates.adopt",
                    &json!({"index":"1","revision":"41"}),
                    &frame,
                )
                .unwrap(),
        );
        let mut receipt = frame.clone();
        receipt.revision += 1;
        receipt.seed = "help".into();
        assert_eq!(bridge.accept(&prepared, &receipt).unwrap(), "42");
        assert_eq!(
            error(bridge.accept(&prepared, &receipt)),
            "no_pending_native_edit"
        );
        assert_eq!(
            read(
                bridge
                    .dispatch("suzaku.seed.read", &json!({}), &receipt)
                    .unwrap()
            ),
            "help"
        );
    }

    #[test]
    fn native_bridge_allows_cursor_only_frames_but_rejects_unrevisioned_text_and_bad_scalars() {
        let frame = frame();
        let mut bridge = bridge(&frame);
        let mut geometry = frame.clone();
        geometry.cursor = NativeCursorRect::new(42, 20, 8, 18);
        assert_eq!(
            read(
                bridge
                    .dispatch("suzaku.seed.read", &json!({}), &geometry)
                    .unwrap()
            ),
            "hel"
        );
        geometry.seed = "changed".into();
        assert_eq!(
            error(bridge.dispatch("suzaku.seed.read", &json!({}), &geometry)),
            "native_frame_changed_without_revision"
        );
        let mut oversized = frame.clone();
        oversized.seed = "x".repeat(4097);
        assert!(NativeOperationBridge::new(&oversized, &[]).is_err());
        oversized = frame.clone();
        oversized.candidates[0].text = "bad\ntext".into();
        assert!(NativeOperationBridge::new(&oversized, &[]).is_err());
    }

    #[test]
    fn native_registry_subset_is_fully_dispatched_with_strict_scalar_results() {
        for specification in super::super::registry::OPERATIONS
            .iter()
            .filter(|specification| specification.available_for(Target::Native))
        {
            let mut frame = frame();
            match specification.id {
                OperationId::CandidatesPrevious => frame.selected = 1,
                OperationId::CandidatesPageNext => frame = paged_frame(7, 0),
                OperationId::CandidatesPagePrevious => frame = paged_frame(7, 6),
                _ => {}
            }
            let mut bridge = bridge(&frame);
            let arguments: serde_json::Map<String, Value> = specification
                .parameters
                .iter()
                .map(|(name, value_type)| {
                    let value = match (*name, *value_type) {
                        ("revision", "integer") => json!("41"),
                        ("index", "integer") => json!("1"),
                        ("text", "string") => json!("test"),
                        _ => panic!("unexpected native signature"),
                    };
                    ((*name).into(), value)
                })
                .collect();
            let outcome = bridge
                .dispatch(specification.name, &Value::Object(arguments), &frame)
                .unwrap();
            if specification.mutates {
                assert!(matches!(outcome, NativeOutcome::Edit(_)));
            } else {
                let value = read(outcome);
                match specification.result {
                    "integer" => assert!(
                        value
                            .as_str()
                            .is_some_and(|number| number.parse::<u64>().is_ok())
                    ),
                    "string" => assert!(value.as_str().is_some()),
                    "string_list" => assert!(
                        value
                            .as_array()
                            .is_some_and(|values| values.iter().all(Value::is_string))
                    ),
                    _ => panic!("unexpected native result"),
                }
            }
        }
    }

    #[test]
    fn native_bridge_older_tokens_cannot_acknowledge_a_rebound_pending_edit() {
        let frame = frame();
        let mut bridge = bridge(&frame);
        let old = edit(
            bridge
                .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        bridge.mark_uncertain();
        bridge.rebind(&frame).unwrap();
        let current = edit(
            bridge
                .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        let mut receipt = frame.clone();
        receipt.revision += 1;
        receipt.seed.clear();
        receipt.candidates.clear();
        assert_eq!(
            error(bridge.accept(&old, &receipt)),
            "invalid_prepared_native_edit"
        );
        assert!(bridge.has_pending_edit());
        assert_eq!(bridge.accept(&current, &receipt).unwrap(), "42");
    }

    #[test]
    fn native_bridge_semantic_backspace_accepts_owner_undo_without_guessing_last_scalar() {
        let frame = frame();
        let mut bridge = bridge(&frame);
        let prepared = edit(
            bridge
                .dispatch("suzaku.draft.backspace", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        let mut receipt = frame.clone();
        receipt.revision += 1;
        receipt.seed = "earlier editable draft".into();
        assert_eq!(bridge.accept(&prepared, &receipt).unwrap(), "42");
        assert_eq!(
            read(
                bridge
                    .dispatch("suzaku.seed.read", &json!({}), &receipt)
                    .unwrap()
            ),
            "earlier editable draft"
        );
    }

    #[test]
    fn native_bridge_does_not_roll_back_a_newer_authoritative_revision_for_late_receipt() {
        let frame = frame();
        let mut bridge = bridge(&frame);
        let prepared = edit(
            bridge
                .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        let mut newer = frame.clone();
        newer.revision = 43;
        newer.seed = "newer keyboard input".into();
        assert_eq!(
            error(bridge.dispatch("suzaku.seed.read", &json!({}), &newer)),
            "native_operation_pending"
        );
        let mut receipt = frame.clone();
        receipt.revision = 42;
        receipt.seed.clear();
        receipt.candidates.clear();
        assert_eq!(
            error(bridge.accept(&prepared, &receipt)),
            "stale_native_receipt"
        );
        assert!(bridge.is_uncertain());
    }

    #[test]
    fn failed_rebind_retires_the_old_preparation_before_validating_its_target() {
        let frame = frame();
        for (focused, private) in [(false, false), (true, true)] {
            let mut bridge = bridge(&frame);
            let prepared = edit(
                bridge
                    .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &frame)
                    .unwrap(),
            );
            let mut unavailable = frame.clone();
            unavailable.focused = focused;
            unavailable.private = private;
            assert_eq!(
                error(bridge.rebind(&unavailable)),
                "native_target_not_public"
            );
            assert!(bridge.is_uncertain());
            assert!(!bridge.has_pending_edit());
            let mut receipt = frame.clone();
            receipt.revision = 42;
            receipt.seed.clear();
            receipt.candidates.clear();
            assert_eq!(
                error(bridge.accept(&prepared, &receipt)),
                "native_execution_uncertain"
            );
            bridge.rebind(&frame).unwrap();
            assert_eq!(
                error(bridge.accept(&prepared, &receipt)),
                "no_pending_native_edit"
            );
        }
    }

    #[test]
    fn pending_edits_detect_different_text_at_the_latest_observed_revision() {
        let frame = frame();
        let mut bridge = bridge(&frame);
        let prepared = edit(
            bridge
                .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        let mut first_seen = frame.clone();
        first_seen.revision = 42;
        first_seen.seed.clear();
        first_seen.candidates.clear();
        assert_eq!(
            error(bridge.dispatch("suzaku.seed.read", &json!({}), &first_seen)),
            "native_operation_pending"
        );
        let mut conflicting = first_seen.clone();
        conflicting.seed = "different draft at the same revision".into();
        assert_eq!(
            error(bridge.dispatch("suzaku.seed.read", &json!({}), &conflicting)),
            "native_frame_changed_without_revision"
        );
        assert_eq!(
            error(bridge.accept(&prepared, &first_seen)),
            "native_execution_uncertain"
        );
    }

    #[test]
    fn owner_receipts_must_match_the_latest_seen_composition_at_equal_revision() {
        let frame = frame();
        for changes_text in [true, false] {
            let mut bridge = bridge(&frame);
            let prepared = edit(
                bridge
                    .dispatch("suzaku.draft.backspace", &json!({"revision":"41"}), &frame)
                    .unwrap(),
            );
            let mut first_seen = frame.clone();
            first_seen.revision = 42;
            first_seen.seed = "he".into();
            assert_eq!(
                error(bridge.dispatch("suzaku.seed.read", &json!({}), &first_seen)),
                "native_operation_pending"
            );
            let mut receipt = first_seen.clone();
            if changes_text {
                receipt.seed = "conflicting owner text".into();
            } else {
                receipt.candidates[0].text = "conflicting candidate".into();
            }
            assert_eq!(
                error(bridge.accept(&prepared, &receipt)),
                "native_receipt_mismatch"
            );
            assert!(bridge.is_uncertain());
        }
    }

    #[test]
    fn cursor_only_changes_are_allowed_for_pending_frames_and_owner_receipts() {
        let frame = frame();
        let mut bridge = bridge(&frame);
        let prepared = edit(
            bridge
                .dispatch("suzaku.draft.backspace", &json!({"revision":"41"}), &frame)
                .unwrap(),
        );
        let mut first_seen = frame.clone();
        first_seen.revision = 42;
        first_seen.seed = "he".into();
        assert_eq!(
            error(bridge.dispatch("suzaku.seed.read", &json!({}), &first_seen)),
            "native_operation_pending"
        );
        let mut geometry = first_seen.clone();
        geometry.cursor = NativeCursorRect::new(42, 20, 8, 18);
        assert_eq!(
            error(bridge.dispatch("suzaku.seed.read", &json!({}), &geometry)),
            "native_operation_pending"
        );
        let mut receipt = geometry.clone();
        receipt.cursor = NativeCursorRect::new(46, 20, 8, 18);
        assert_eq!(bridge.accept(&prepared, &receipt).unwrap(), "42");
    }
}
