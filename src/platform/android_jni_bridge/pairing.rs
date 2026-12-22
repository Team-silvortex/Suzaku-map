//! This short-lived pairing state never enters the keyboard session. All
//! transitions are keyed to the current invitation so a stale activity cannot
//! consume or close a later pairing. Only a confirmed import crosses as bytes.
use super::{from_java_string, into_java_string};
use crate::model::pairing::{
    Invitation, PairError, PendingImport, Receiver, check_target, fingerprint, qr,
};
use jni::{
    JNIEnv,
    objects::{JByteArray, JObject, JString},
    sys::{jbyteArray, jint, jstring},
};
use std::{ptr::null_mut, sync::Mutex};
use zeroize::Zeroizing;

enum Stage {
    Scanning(Receiver),
    Reviewed(PendingImport),
}
static CURRENT: Mutex<Option<(String, Stage)>> = Mutex::new(None);

fn output(env: &JNIEnv<'_>, bytes: &[u8]) -> jbyteArray {
    env.byte_array_from_slice(bytes)
        .map(JByteArray::into_raw)
        .unwrap_or(null_mut())
}

fn take_if(id: &str) -> Option<Stage> {
    let mut guard = CURRENT.lock().ok()?;
    guard
        .take_if(|(existing, _)| existing == id)
        .map(|(_, stage)| stage)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_OfflinePairing_begin(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
) -> jstring {
    let Ok(rx) = Receiver::begin() else {
        return null_mut();
    };
    let frame = rx.invitation().frame().to_owned();
    let Ok(mut guard) = CURRENT.lock() else {
        return null_mut();
    };
    let result = into_java_string(&mut env, &frame);
    if !result.is_null() {
        *guard = Some((frame, Stage::Scanning(rx)));
    }
    result
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_OfflinePairing_cancel(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    id: JString<'_>,
) {
    if let Some(id) = from_java_string(&mut env, id) {
        drop(take_if(&id));
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_OfflinePairing_review(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    id: JString<'_>,
    response: JString<'_>,
) -> jstring {
    let Some(id) = from_java_string(&mut env, id) else {
        return null_mut();
    };
    let Some(response) = from_java_string(&mut env, response) else {
        return null_mut();
    };
    let Ok(mut guard) = CURRENT.lock() else {
        return null_mut();
    };
    let Some((_, Stage::Scanning(receiver))) = guard.take_if(|(active, _)| active == &id) else {
        return null_mut();
    };
    let Ok(pending) = receiver.review(&response) else {
        return null_mut();
    };
    let result = into_java_string(&mut env, pending.endpoint());
    if !result.is_null() {
        *guard = Some((id, Stage::Reviewed(pending)));
    }
    result
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_OfflinePairing_accept(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    id: JString<'_>,
    target: JString<'_>,
) -> jbyteArray {
    let Some(id) = from_java_string(&mut env, id) else {
        return null_mut();
    };
    let Some(Stage::Reviewed(pending)) = take_if(&id) else {
        return null_mut();
    };
    if from_java_string(&mut env, target).as_deref() != Some(pending.endpoint()) {
        return null_mut();
    }
    let Ok(secret) = pending.accept() else {
        return null_mut();
    };
    output(&env, &secret)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_OfflinePairing_seal(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    invitation: JString<'_>,
    endpoint: JString<'_>,
    secret: JByteArray<'_>,
) -> jstring {
    let Some(value) = from_java_string(&mut env, invitation) else {
        return null_mut();
    };
    let Some(endpoint) = from_java_string(&mut env, endpoint) else {
        return null_mut();
    };
    let Ok(invite) = Invitation::parse(&value) else {
        return null_mut();
    };
    if !matches!(env.get_array_length(&secret), Ok(1..=8192)) {
        return null_mut();
    }
    let Ok(bytes) = env.convert_byte_array(&secret) else {
        return null_mut();
    };
    match invite.seal(&endpoint, &Zeroizing::new(bytes)) {
        Ok(frame) => into_java_string(&mut env, frame),
        Err(PairError::TooLarge) => into_java_string(&mut env, "oversize"),
        Err(_) => null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_OfflinePairing_targetPolicy(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    endpoint: JString<'_>,
) -> jint {
    let Some(endpoint) = from_java_string(&mut env, endpoint) else {
        return 0;
    };
    match check_target(&endpoint) {
        Ok(()) => 1,
        Err(PairError::Restricted) => -1,
        Err(_) => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_OfflinePairing_expiry(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    invitation: JString<'_>,
    endpoint: JString<'_>,
) -> jni::sys::jlong {
    let Some(value) = from_java_string(&mut env, invitation) else {
        return 0;
    };
    let Some(endpoint) = from_java_string(&mut env, endpoint) else {
        return 0;
    };
    let Ok(invite) = Invitation::parse(&value) else {
        return 0;
    };
    if !endpoint.is_empty() {
        match invite.check_target(&endpoint) {
            Ok(()) => (),
            Err(PairError::Restricted) => return -1,
            Err(_) => return 0,
        }
    }
    invite.expires() as i64
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_OfflinePairing_code(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    frame: JString<'_>,
) -> jstring {
    let Some(frame) = from_java_string(&mut env, frame) else {
        return null_mut();
    };
    into_java_string(&mut env, fingerprint(&frame))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_OfflinePairing_modules(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    frame: JString<'_>,
) -> jbyteArray {
    let Some(frame) = from_java_string(&mut env, frame) else {
        return null_mut();
    };
    let Ok(pixels) = qr::modules(&frame) else {
        return null_mut();
    };
    output(&env, &pixels)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_OfflinePairing_scan(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    w: jint,
    h: jint,
    pixels: JByteArray<'_>,
) -> jstring {
    if !matches!(env.get_array_length(&pixels), Ok(1024..=2073600)) {
        return null_mut();
    }
    let Ok(bytes) = env.convert_byte_array(&pixels) else {
        return null_mut();
    };
    let Some(frame) = qr::scan(w as usize, h as usize, &Zeroizing::new(bytes)) else {
        return null_mut();
    };
    into_java_string(&mut env, frame)
}
