use super::*;
const URL: &str = "https://models.example.invalid/v1/chat/completions";
const FIXTURE: &[u8] = b"synthetic-owner-only-never-use";

fn optical(frame: &str) -> String {
    let image = qr::modules(frame).unwrap();
    let size = image.len().isqrt();
    let edge = size * 4;
    let mut frame = vec![0; edge * edge];
    // Counter-clockwise quarter turn as seen by a rear camera.
    for y in 0..edge {
        for x in 0..edge {
            frame[(edge - x - 1) * edge + y] = image[(y / 4) * size + x / 4];
        }
    }
    qr::scan(edge, edge, &frame).expect("camera can decode the rendered QR")
}

#[test]
fn two_rotated_scans_move_the_bound_credential_to_just_one_session() {
    let receiver = Receiver::begin().unwrap();
    let invitation = Invitation::parse(&optical(receiver.invitation().frame())).unwrap();
    assert_eq!(
        fingerprint(invitation.frame()),
        fingerprint(receiver.invitation().frame())
    );
    let response = invitation.seal(URL, FIXTURE).unwrap();
    assert!(!response.contains("synthetic") && !response.contains("models.example"));
    let decoded = optical(&response);
    assert_eq!(fingerprint(&response), fingerprint(&decoded));
    assert!(Receiver::begin().unwrap().review(&decoded).is_err());
    let pending = receiver.review(&decoded).unwrap();
    assert_eq!(pending.endpoint(), URL);
    assert!(pending.accept().unwrap().as_slice() == FIXTURE);
}

#[test]
fn rejects_tampering_mismatched_roles_and_changed_invitation_expiry() {
    let receiver = Receiver::begin().unwrap();
    let original = receiver.invitation().frame();
    let mut issued = BASE64
        .decode(original.strip_prefix(INVITE).unwrap())
        .unwrap();
    issued[..8].copy_from_slice(&(receiver.invitation.expires - 10).to_be_bytes());
    let altered = Invitation::parse(&format!("{INVITE}{}", BASE64.encode(&issued))).unwrap();
    let wrong = altered.seal(URL, FIXTURE).unwrap();
    assert!(receiver.review(&wrong).is_err());
    let receiver = Receiver::begin().unwrap();
    let sealed = receiver.invitation.seal(URL, FIXTURE).unwrap();
    assert!(Invitation::parse(&sealed).is_err());
    let mut bytes = BASE64
        .decode(sealed.strip_prefix(RESPONSE).unwrap())
        .unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    assert!(
        receiver
            .review(&format!("{RESPONSE}{}", BASE64.encode(bytes)))
            .is_err()
    );
    for bad in [
        "",
        "https://example.invalid",
        "suzaku-pair:2:abc",
        "suzaku-sealed:1:",
    ] {
        assert!(Invitation::parse(bad).is_err());
        assert!(qr::modules(bad).is_err());
    }
    assert!(qr::scan(usize::MAX, 500, &[]).is_none());
    assert!(qr::scan(320, 240, &[1; 64]).is_none());
}

#[test]
fn stale_invites_and_slow_confirmations_cannot_import() {
    for seconds in [0, now().unwrap(), now().unwrap() + TTL.as_secs() + 45] {
        let mut bytes = [0u8; 40];
        bytes[..8].copy_from_slice(&seconds.to_be_bytes());
        assert!(matches!(
            Invitation::parse(&format!("{INVITE}{}", BASE64.encode(bytes))),
            Err(PairError::Expired)
        ));
    }
    let receiver = Receiver::begin().unwrap();
    let response = receiver.invitation.seal(URL, FIXTURE).unwrap();
    let mut pending = receiver.review(&response).unwrap();
    pending.expires = now().unwrap();
    assert!(matches!(pending.accept(), Err(PairError::Expired)));
}

#[test]
fn restricted_providers_and_overflow_never_create_a_transfer() {
    let rx = Receiver::begin().unwrap();
    let invite = rx.invitation();
    for bad in [
        "http://example.invalid/model",
        "https://a.invalid/v1?token=x",
        "https://x.invalid/a/../b",
        "https://x.invalid/path%2f",
        "https://x.invalid//a",
        "https://api.openai.com/v1/chat/completions",
        "https://API.OpenAI.Com.:443/v1/chat/completions",
        "https://api.deepseek.com/v1/chat/completions",
        "https://DEEPSEEK.com./v1/chat/completions",
    ] {
        assert!(invite.seal(bad, FIXTURE).is_err());
    }
    assert!(invite.seal(URL, b"x\ny").is_err());
    assert!(
        invite
            .seal("https://example.invalid/local/deepseek/chat", FIXTURE)
            .is_ok()
    );
    let mut max = vec![b'x'; MAX_PAYLOAD - URL.len() - 1];
    let frame = invite.seal(URL, &max).unwrap();
    max.push(b'y');
    assert_eq!(invite.seal(URL, &max), Err(PairError::TooLarge));
    assert_eq!(optical(&frame), frame);
}
