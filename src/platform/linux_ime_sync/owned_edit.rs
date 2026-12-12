//! Same-connection native edit receipts for trusted application owners.
//!
//! `J` is intentionally separate from the legacy A/E protocols. A host that
//! cannot return an authoritative receipt must reject it, not silently edit
//! and leave the owner guessing from a subscription. No Commit or fallback is
//! admitted; a timeout/cancellation can still mean the edit was executed.

use crate::ime::companion::{MAX_FRAME_BYTES, NativeComposition, NativeOperation};
use crate::platform::linux_ipc::Deadline;
use std::{
    os::unix::net::UnixStream,
    path::Path,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

const MAX_DRAFT_BYTES: usize = 1024;
const MAX_DRAFT_SCALARS: usize = 256;
const TOTAL_TIMEOUT: Duration = Duration::from_millis(350);
const UNCONFIRMED: &str = "Native edit was not confirmed; action was not retried";

/// Send one typed non-Commit edit, at most once, with one 350 ms total budget.
/// A returned frame is frozen by the native owner immediately after this
/// action, not a separate observation. Do not repeat an unconfirmed operation.
pub fn send_native_edit_cancellable(
    path: &Path,
    frame: &NativeComposition,
    operation: &NativeOperation,
    stop: &AtomicBool,
) -> Result<NativeComposition, String> {
    send_native_edit_before(path, frame, operation, stop, Instant::now() + TOTAL_TIMEOUT)
}

/// Use an owner's original absolute deadline so queue waiting cannot restart
/// the request budget. Even a more distant deadline is capped at 350 ms here.
/// Expiration/cancellation before connection sends no request; after a write,
/// lack of confirmation never proves that the operation was not performed.
pub fn send_native_edit_before(
    path: &Path,
    frame: &NativeComposition,
    operation: &NativeOperation,
    stop: &AtomicBool,
    until: Instant,
) -> Result<NativeComposition, String> {
    let until = until.min(Instant::now() + TOTAL_TIMEOUT);
    let deadline = Deadline::cancellable_until(until, stop);
    let command = command(frame, operation)?;
    let mut stream = deadline.connect(path).map_err(|_| UNCONFIRMED)?;
    deadline
        .send(&mut stream, command.as_bytes())
        .map_err(|_| UNCONFIRMED)?;
    let receipt = read_receipt(&mut stream, frame, &deadline)?;
    // Only the owning host knows the previous spelling. In particular, an
    // acknowledgement with an unchanged seed cannot establish an undo.
    match operation {
        NativeOperation::UndoAdoption
            if receipt.seed.is_empty()
                || receipt.seed == frame.seed
                || !valid_draft(&receipt.seed) =>
        {
            Err(UNCONFIRMED.into())
        }
        NativeOperation::Backspace if !valid_draft(&receipt.seed) => Err(UNCONFIRMED.into()),
        _ => Ok(receipt),
    }
}

fn valid_draft(text: &str) -> bool {
    text.len() <= MAX_DRAFT_BYTES
        && text.chars().count() <= MAX_DRAFT_SCALARS
        && !text.chars().any(char::is_control)
}

fn command(frame: &NativeComposition, operation: &NativeOperation) -> Result<String, String> {
    if !frame.focused || frame.private || !canonical_host(&frame.host) {
        return Err("Native edit target is not public/valid".into());
    }
    if frame.revision == u64::MAX {
        return Err("Native edit revision is exhausted".into());
    }
    let action = match operation {
        NativeOperation::Commit(_) => return Err("Native edit cannot commit text".into()),
        NativeOperation::Select(index) | NativeOperation::Adopt(index) => {
            if frame.seed.is_empty() || *index >= frame.candidates.len() {
                return Err("Native candidate is no longer available".into());
            }
            format!(
                "{}{index}",
                if matches!(operation, NativeOperation::Select(_)) {
                    'N'
                } else {
                    'D'
                }
            )
        }
        NativeOperation::UndoAdoption => {
            if frame.seed.is_empty() || !valid_draft(&frame.seed) {
                return Err("Invalid native undo draft".into());
            }
            "U".into()
        }
        NativeOperation::Replace(text) => {
            if !valid_draft(text) {
                return Err("Invalid native edit draft".into());
            }
            format!("T{text}")
        }
        NativeOperation::Clear => "X".into(),
        NativeOperation::Backspace => "B".into(),
        NativeOperation::Continue => "S".into(),
    };
    Ok(format!(
        "J{} {} {} {}",
        frame.host, frame.context, frame.revision, action
    ))
}

fn canonical_host(host: &str) -> bool {
    host.len() == 36
        && host.bytes().enumerate().all(|(index, byte)| {
            if [8, 13, 18, 23].contains(&index) {
                byte == b'-'
            } else {
                byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
            }
        })
}

fn read_receipt(
    stream: &mut UnixStream,
    original: &NativeComposition,
    deadline: &Deadline<'_>,
) -> Result<NativeComposition, String> {
    let mut acknowledged = [0];
    deadline
        .read_exact(stream, &mut acknowledged)
        .map_err(|_| UNCONFIRMED)?;
    if acknowledged != [b'1'] {
        return Err(UNCONFIRMED.into());
    }
    let raw = deadline
        .read_to_end(stream, MAX_FRAME_BYTES)
        .map_err(|_| UNCONFIRMED)?;
    let body = raw
        .strip_suffix(b"\n")
        .filter(|body| !body.contains(&b'\n'))
        .ok_or(UNCONFIRMED)?;
    // Reject recursive duplicates before the legacy frame decoder projects
    // them into Value. Otherwise a later public/version/target field could
    // conceal a contradictory one in a broken or incompatible host response.
    crate::strict_json::parse(body).map_err(|_| UNCONFIRMED)?;
    let receipt = NativeComposition::parse(body).map_err(|_| UNCONFIRMED)?;
    if receipt.host != original.host
        || receipt.context != original.context
        || receipt.revision <= original.revision
        || !receipt.focused
        || receipt.private
    {
        return Err(UNCONFIRMED.into());
    }
    Ok(receipt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ime::companion::NativeCandidate;
    use crate::platform::linux_ipc::tests::Endpoint;
    use std::{
        io::{self, Read, Write},
        sync::atomic::Ordering,
    };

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
            candidates: vec![NativeCandidate {
                text: "hello".into(),
                label: "hello".into(),
                ..Default::default()
            }],
        }
    }

    #[test]
    fn typed_edit_protocol_binds_host_context_revision_and_never_uses_legacy_opcodes() {
        let frame = frame();
        for (operation, suffix) in [
            (NativeOperation::Select(0), "N0"),
            (NativeOperation::Adopt(0), "D0"),
            (NativeOperation::UndoAdoption, "U"),
            (NativeOperation::Replace("  猫😀  ".into()), "T  猫😀  "),
            (NativeOperation::Clear, "X"),
            (NativeOperation::Backspace, "B"),
            (NativeOperation::Continue, "S"),
        ] {
            assert_eq!(
                command(&frame, &operation).unwrap(),
                format!("J{} 12 41 {suffix}", frame.host)
            );
        }
        assert!(command(&frame, &NativeOperation::Commit(0)).is_err());
        assert!(command(&frame, &NativeOperation::Select(1)).is_err());
    }

    #[test]
    fn typed_edit_rejects_invalid_targets_and_drafts_before_any_connection() {
        let endpoint = Endpoint::new();
        let stop = AtomicBool::new(false);
        let frame = frame();
        for text in [
            "x".repeat(257),
            "😀".repeat(257),
            "bad\ntext".into(),
            "bad\ttext".into(),
            "bad\0text".into(),
        ] {
            assert!(
                send_native_edit_cancellable(
                    &endpoint.path,
                    &frame,
                    &NativeOperation::Replace(text),
                    &stop
                )
                .is_err()
            );
        }
        assert!(command(&frame, &NativeOperation::Replace("😀".repeat(256))).is_ok());
        for seed in [String::new(), "界".repeat(257), "bad\ntext".into()] {
            let invalid = NativeComposition {
                seed,
                ..frame.clone()
            };
            assert!(
                send_native_edit_cancellable(
                    &endpoint.path,
                    &invalid,
                    &NativeOperation::UndoAdoption,
                    &stop,
                )
                .is_err()
            );
        }
        for kind in ["private", "focus", "host", "revision"] {
            let mut invalid = frame.clone();
            match kind {
                "private" => invalid.private = true,
                "focus" => invalid.focused = false,
                "host" => invalid.host = invalid.host.to_uppercase(),
                _ => invalid.revision = u64::MAX,
            }
            assert!(
                send_native_edit_cancellable(
                    &endpoint.path,
                    &invalid,
                    &NativeOperation::Clear,
                    &stop
                )
                .is_err()
            );
        }
        assert_eq!(
            endpoint.listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
    }

    #[test]
    fn typed_edit_sends_once_and_accepts_fragmented_same_connection_unicode_receipt() {
        let endpoint = Endpoint::new();
        let original = frame();
        let mut result = original.clone();
        result.revision += 1;
        result.seed = "你好 café😀 ".into();
        let response = format!("1{}\n", result.to_json());
        std::thread::scope(|scope| {
            let server = scope.spawn(|| {
                let mut peer = endpoint.accept();
                let mut request = String::new();
                peer.read_to_string(&mut request).unwrap();
                assert_eq!(
                    request,
                    command(&original, &NativeOperation::Continue).unwrap()
                );
                for chunk in response.as_bytes().chunks(3) {
                    peer.write_all(chunk).unwrap();
                }
            });
            assert_eq!(
                send_native_edit_cancellable(
                    &endpoint.path,
                    &original,
                    &NativeOperation::Continue,
                    &AtomicBool::new(false)
                )
                .unwrap(),
                result
            );
            server.join().unwrap();
        });
        assert_eq!(
            endpoint.listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
    }

    #[test]
    fn typed_edit_receipt_requires_exactly_one_complete_new_public_same_context_frame() {
        let original = frame();
        let mut result = original.clone();
        result.revision += 1;
        let mut responses = vec![
            b"0".to_vec(),
            b"1".to_vec(),
            b"1{}\n".to_vec(),
            format!("1{}", result.to_json()).into_bytes(),
            format!("1{}\n{}\n", result.to_json(), result.to_json()).into_bytes(),
            format!("1\n{}\n", result.to_json()).into_bytes(),
            [b"1".as_slice(), &vec![b'x'; MAX_FRAME_BYTES + 1]].concat(),
        ];
        for kind in ["host", "context", "revision", "private", "focus"] {
            let mut invalid = result.clone();
            match kind {
                "host" => invalid.host = "00000000-0000-0000-0000-000000000002".into(),
                "context" => invalid.context += 1,
                "revision" => invalid.revision = original.revision,
                "private" => {
                    invalid.private = true;
                    invalid.seed.clear();
                    invalid.candidates.clear();
                }
                _ => {
                    invalid.focused = false;
                    invalid.seed.clear();
                    invalid.candidates.clear();
                }
            }
            responses.push(format!("1{}\n", invalid.to_json()).into_bytes());
        }
        for response in responses {
            let (mut reader, mut writer) = UnixStream::pair().unwrap();
            writer.write_all(&response).unwrap();
            drop(writer);
            assert_eq!(
                read_receipt(
                    &mut reader,
                    &original,
                    &Deadline::new(Duration::from_millis(100))
                )
                .unwrap_err(),
                UNCONFIRMED
            );
        }
    }

    #[test]
    fn typed_edit_receipt_rejects_ambiguous_fields_before_legacy_value_projection() {
        let original = frame();
        let mut result = original.clone();
        result.revision += 1;
        let valid = result.to_json().to_string();
        for body in [
            format!("{{\"version\":0,{}", &valid[1..]),
            format!("{{\"private\":true,{}", &valid[1..]),
            format!("{{\"context\":999,{}", &valid[1..]),
            valid.replacen(
                "\"text\":\"hello\"",
                "\"text\":\"wrong\",\"text\":\"hello\"",
                1,
            ),
        ] {
            // Freeze the failure in the old decoder so this is not a vector
            // which would already be rejected for an unrelated reason.
            assert_eq!(NativeComposition::parse(body.as_bytes()).unwrap(), result);
            let (mut reader, mut writer) = UnixStream::pair().unwrap();
            writer.write_all(format!("1{body}\n").as_bytes()).unwrap();
            drop(writer);
            assert_eq!(
                read_receipt(
                    &mut reader,
                    &original,
                    &Deadline::new(Duration::from_millis(100))
                )
                .unwrap_err(),
                UNCONFIRMED
            );
        }
    }

    #[test]
    fn typed_edit_old_host_rejection_never_falls_back_or_retries() {
        let endpoint = Endpoint::new();
        std::thread::scope(|scope| {
            let server = scope.spawn(|| {
                let mut peer = endpoint.accept();
                let mut request = String::new();
                peer.read_to_string(&mut request).unwrap();
                assert!(request.starts_with('J'));
                peer.write_all(b"0").unwrap();
            });
            assert_eq!(
                send_native_edit_cancellable(
                    &endpoint.path,
                    &frame(),
                    &NativeOperation::Clear,
                    &AtomicBool::new(false)
                )
                .unwrap_err(),
                UNCONFIRMED
            );
            server.join().unwrap();
        });
        assert_eq!(
            endpoint.listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
    }

    #[test]
    fn typed_edit_queue_expiration_and_prior_cancellation_send_no_bytes() {
        let endpoint = Endpoint::new();
        let stop = AtomicBool::new(false);
        let expired = Instant::now() - Duration::from_millis(1);
        assert_eq!(
            send_native_edit_before(
                &endpoint.path,
                &frame(),
                &NativeOperation::Clear,
                &stop,
                expired
            )
            .unwrap_err(),
            UNCONFIRMED
        );
        stop.store(true, Ordering::Release);
        assert_eq!(
            send_native_edit_cancellable(&endpoint.path, &frame(), &NativeOperation::Clear, &stop)
                .unwrap_err(),
            UNCONFIRMED
        );
        assert_eq!(
            endpoint.listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
    }

    #[test]
    fn typed_edit_absolute_budget_bounds_stalled_partial_receipts_without_reset() {
        let original = frame();
        let (mut reader, mut writer) = UnixStream::pair().unwrap();
        writer.write_all(b"1").unwrap();
        let stop = AtomicBool::new(false);
        let started = Instant::now();
        let until = started + Duration::from_millis(20);
        assert_eq!(
            read_receipt(
                &mut reader,
                &original,
                &Deadline::cancellable_until(until, &stop)
            )
            .unwrap_err(),
            UNCONFIRMED
        );
        assert!(started.elapsed() < Duration::from_millis(200));
        stop.store(true, Ordering::Release);
        assert_eq!(
            read_receipt(
                &mut reader,
                &original,
                &Deadline::cancellable_until(Instant::now() + Duration::from_secs(1), &stop)
            )
            .unwrap_err(),
            UNCONFIRMED
        );
    }
}
