//! Isolated prediction calls. A result is preview text, never an editor command.
use super::{
    as_jboolean, from_java_string, into_java_string_array, session::language, ticket::Slot,
};
use crate::{model::mobile, prediction::PredictionError};
use jni::{
    JNIEnv,
    objects::{JByteArray, JObject, JString},
    sys::{jboolean, jint, jlong, jobjectArray},
};
use std::ptr::null_mut;
use zeroize::Zeroizing;

static TICKET: Slot<mobile::TypingTicket> = Slot::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeSmartStart(
    _: JNIEnv<'_>,
    _: JObject<'_>,
    id: jlong,
    wait_ms: jlong,
    choices: jint,
) -> jboolean {
    as_jboolean(
        mobile::TypingTicket::new(wait_ms, choices).is_some_and(|ticket| TICKET.start(id, ticket)),
    )
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeSmartCancel(
    _: JNIEnv<'_>,
    _: JObject<'_>,
    id: jlong,
) {
    if let Some(ticket) = TICKET.take(id) {
        ticket.cancellation.cancel();
    }
}

fn status(error: PredictionError) -> &'static str {
    use PredictionError::*;
    match error {
        Cancelled => "cancelled",
        Timeout => "timeout",
        InvalidRequest => "length",
        MissingCredentials | HttpStatus(401 | 403) => "denied",
        HttpStatus(429) => "rate",
        HttpStatus(402) => "quota",
        HttpStatus(400 | 404 | 405 | 422) => "profile",
        InvalidEndpoint | UnsupportedProtocol | CloudConsentRequired => "config",
        NoCandidates => "empty",
        InvalidResponse | ResponseTooLarge => "invalid",
        _ => "unavailable",
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeSmartSend(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    id: jlong,
    endpoint: JString<'_>,
    model: JString<'_>,
    protocol: JString<'_>,
    token: JByteArray<'_>,
    code: JString<'_>,
    spelling: JString<'_>,
    workspace_before: JString<'_>,
    whole_draft: jboolean,
) -> jobjectArray {
    use PredictionError::*;
    let call = || -> Result<Vec<String>, PredictionError> {
        let ticket = TICKET.claim(id).ok_or(Cancelled)?;
        ticket.cancellation.check()?;
        let connection = mobile::connection(
            from_java_string(&mut env, endpoint).ok_or(InvalidEndpoint)?,
            from_java_string(&mut env, model).ok_or(InvalidEndpoint)?,
            &from_java_string(&mut env, protocol).ok_or(InvalidEndpoint)?,
        )?;
        let language = language(&from_java_string(&mut env, code).ok_or(InvalidRequest)?)
            .ok_or(InvalidRequest)?;
        let text = from_java_string(&mut env, spelling).ok_or(InvalidRequest)?;
        let before = from_java_string(&mut env, workspace_before).ok_or(InvalidRequest)?;
        let writing = mobile::WritingContext {
            before: &before,
            whole: whole_draft == jni::sys::JNI_TRUE,
        };
        if !matches!(env.get_array_length(&token), Ok(1..=8192)) {
            return Err(MissingCredentials);
        }
        let key = Zeroizing::new(
            env.convert_byte_array(&token)
                .map_err(|_| MissingCredentials)?,
        );
        let choices = mobile::predict(
            connection, id as u64, language, text, writing, &key, &ticket,
        )?;
        ticket.cancellation.check()?;
        if choices.is_empty() {
            return Err(NoCandidates);
        }
        let mut data = vec!["ok".to_owned()];
        data.extend(choices);
        Ok(data)
    };
    let data = call().unwrap_or_else(|e| vec![status(e).into()]);
    into_java_string_array(&mut env, data).unwrap_or(null_mut())
}
