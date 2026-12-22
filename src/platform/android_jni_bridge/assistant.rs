//! JNI boundary for the keyboard's explicit chat. No pointer to the live IME,
//! no callback into Java while locked, and no retained prompt or credential.
use super::{from_java_string, into_java_string_array, session::AndroidSession};
use crate::{
    assistant::{AssistantCancellation, AssistantError, AssistantPolicy, mobile},
    model::HttpAssistantProvider,
};
use jni::{
    JNIEnv,
    objects::{JByteArray, JObject, JObjectArray, JString},
    sys::{jint, jlong, jobjectArray},
};
use std::{ptr::null_mut, sync::Mutex};
use zeroize::Zeroizing;

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeAssistantPage(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    code: JString<'_>,
    text: JString<'_>,
    page: jint,
) -> jobjectArray {
    let mut local = AndroidSession::default();
    let Some(language) = from_java_string(&mut env, code) else {
        return null_mut();
    };
    let Some(spelling) = from_java_string(&mut env, text) else {
        return null_mut();
    };
    if spelling.len() > crate::assistant::MAX_MESSAGE_BYTES || page < 0 {
        return null_mut();
    }
    local.activate();
    if !local.set_language(&language)
        || !local.replace(&spelling)
        || (page > 0 && !local.page_candidates(page as isize))
    {
        return null_mut();
    }
    into_java_string_array(&mut env, local.render_page()).unwrap_or(null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeAssistantCommand(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    input: JString<'_>,
) -> jobjectArray {
    from_java_string(&mut env, input)
        .and_then(|text| mobile::local(&text))
        .and_then(|data| into_java_string_array(&mut env, data.into()).ok())
        .unwrap_or(null_mut())
}

struct Ticket {
    id: jlong,
    claimed: bool,
    cancellation: AssistantCancellation,
}
static TICKET: Mutex<Option<Ticket>> = Mutex::new(None);

// Start the deadline before queueing work and unlocking the credential. A late
// worker cannot revive a cancelled request or consume a later request's slot.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeAssistantStart(
    _: JNIEnv<'_>,
    _: JObject<'_>,
    id: jlong,
) -> jni::sys::jboolean {
    let Ok(cancellation) = AssistantCancellation::start(&AssistantPolicy::default()) else {
        return 0;
    };
    let Ok(mut slot) = TICKET.lock() else {
        return 0;
    };
    if id <= 0 || slot.is_some() {
        return 0;
    }
    *slot = Some(Ticket {
        id,
        claimed: false,
        cancellation,
    });
    1
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeAssistantCancel(
    _: JNIEnv<'_>,
    _: JObject<'_>,
    id: jlong,
) {
    if let Ok(mut slot) = TICKET.lock()
        && let Some(ticket) = slot.take_if(|t| t.id == id)
    {
        ticket.cancellation.cancel();
    }
}

fn code(error: AssistantError) -> &'static str {
    use AssistantError::*;
    match error {
        Cancelled | StaleResult => "cancelled",
        Timeout => "timeout",
        InvalidConfiguration | ModelRequired => "config",
        CredentialsMissing | AccessDenied => "denied",
        QuotaExceeded => "quota",
        RateLimited => "rate",
        InvalidRequest => "length",
        InvalidResponse | InvalidProposal => "invalid",
        _ => "unavailable",
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeAssistantSend(
    mut env: JNIEnv<'_>,
    _: JObject<'_>,
    id: jlong,
    endpoint: JString<'_>,
    model: JString<'_>,
    protocol: JString<'_>,
    token: JByteArray<'_>,
    turns: JObjectArray<'_>,
) -> jobjectArray {
    use AssistantError::*;
    let call = || -> Result<Vec<String>, AssistantError> {
        let cancellation = {
            let mut slot = TICKET.lock().map_err(|_| Cancelled)?;
            let ticket = slot
                .as_mut()
                .filter(|t| t.id == id && !t.claimed)
                .ok_or(Cancelled)?;
            ticket.claimed = true;
            ticket.cancellation.clone()
        };
        cancellation.check()?;
        let config = mobile::config(
            from_java_string(&mut env, endpoint).ok_or(InvalidConfiguration)?,
            from_java_string(&mut env, model).ok_or(InvalidConfiguration)?,
            &from_java_string(&mut env, protocol).ok_or(InvalidConfiguration)?,
        )?;
        let count = env.get_array_length(&turns).map_err(|_| InvalidRequest)?;
        if !(1..=5).contains(&count) {
            return Err(InvalidRequest);
        }
        let mut texts = Vec::with_capacity(count as usize);
        for i in 0..count {
            let turn = env
                .get_object_array_element(&turns, i)
                .map_err(|_| InvalidRequest)?;
            texts.push(from_java_string(&mut env, turn.into()).ok_or(InvalidRequest)?);
        }
        let request = mobile::request(id as u64, texts)?;
        if !matches!(env.get_array_length(&token), Ok(1..=8192)) {
            return Err(CredentialsMissing);
        }
        let key = Zeroizing::new(
            env.convert_byte_array(&token)
                .map_err(|_| CredentialsMissing)?,
        );
        let provider = HttpAssistantProvider::new(config)?;
        mobile::reply(provider.respond_mobile(&request, &cancellation, &key)?)
    };
    let data = call().unwrap_or_else(|e| vec![code(e).into()]);
    into_java_string_array(&mut env, data).unwrap_or(null_mut())
}
