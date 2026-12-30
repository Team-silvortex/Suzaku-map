#[cfg(target_os = "android")]
use super::{
    TargetPlatform, android_ime, ime_host_adapter, ime_host_dispatch, panel_companion_dispatch,
};
#[cfg(target_os = "android")]
mod assistant;
#[cfg(target_os = "android")]
mod pairing;
#[cfg(any(target_os = "android", test))]
mod session;
#[cfg(target_os = "android")]
mod smart;
#[cfg(any(target_os = "android", test))]
mod ticket;

#[cfg(target_os = "android")]
use jni::JNIEnv;
#[cfg(target_os = "android")]
use jni::objects::{JObject, JString};
#[cfg(target_os = "android")]
use jni::sys::{jboolean, jint, jobjectArray, jstring};
use std::ffi::{CString, c_char};
#[cfg(any(target_os = "android", test))]
use std::sync::{LazyLock, Mutex, MutexGuard};

#[cfg(any(target_os = "android", test))]
fn session() -> MutexGuard<'static, session::AndroidSession> {
    static SESSION: LazyLock<Mutex<session::AndroidSession>> = LazyLock::new(Mutex::default);
    SESSION.lock().unwrap_or_else(|error| {
        let mut guard = error.into_inner();
        *guard = session::AndroidSession::default();
        SESSION.clear_poison();
        guard
    })
}

// Map the exact Android wire code without locking the live session.
#[cfg(any(target_os = "android", test))]
fn warm_input_language(code: &str) -> bool {
    session::language(code).is_some_and(crate::ime::offline::warm_language)
}

#[cfg(target_os = "android")]
const JNI_FALSE: jboolean = 0;
#[cfg(target_os = "android")]
const JNI_TRUE: jboolean = 1;

#[cfg(target_os = "android")]
fn as_jboolean(value: bool) -> jboolean {
    if value { JNI_TRUE } else { JNI_FALSE }
}

#[cfg(target_os = "android")]
fn into_java_string(env: &mut JNIEnv<'_>, value: impl AsRef<str>) -> jstring {
    // A pending VM allocation exception belongs to the caller. A Rust
    // panic crossing this JNI boundary would abort the keyboard process.
    env.new_string(value.as_ref())
        .map(JString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}

#[cfg(target_os = "android")]
fn into_java_string_array(
    env: &mut JNIEnv<'_>,
    values: Vec<String>,
) -> jni::errors::Result<jobjectArray> {
    let array = env.new_object_array(values.len() as jint, "java/lang/String", JObject::null())?;
    for (index, value) in values.into_iter().enumerate() {
        let string = env.new_string(value)?;
        env.set_object_array_element(&array, index as jint, string)?;
    }
    Ok(array.into_raw())
}

#[cfg(any(target_os = "android", test))]
fn decode_spelling(text: &jni::strings::JNIStr) -> String {
    // JNI uses modified UTF-8 for NUL and supplementary characters.
    std::borrow::Cow::<str>::from(text).into_owned()
}

#[cfg(target_os = "android")]
fn from_java_string(env: &mut JNIEnv<'_>, value: JString<'_>) -> Option<String> {
    env.get_string(&value)
        .ok()
        .map(|text| decode_spelling(&text))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeDescribeImeHost(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jstring {
    into_java_string(
        &mut env,
        ime_host_adapter::adapter_profile_for(TargetPlatform::Android).describe(),
    )
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeDescribeImeDispatch(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jstring {
    into_java_string(
        &mut env,
        ime_host_dispatch::dispatch_for(TargetPlatform::Android).describe(),
    )
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeDescribePanelCompanion(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jstring {
    into_java_string(
        &mut env,
        panel_companion_dispatch::dispatch_for(TargetPlatform::Android).describe(),
    )
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeDescribeBootstrap(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jstring {
    into_java_string(&mut env, android_ime::bootstrap_status().describe())
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeRegistrationHint(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jstring {
    into_java_string(
        &mut env,
        ime_host_adapter::adapter_profile_for(TargetPlatform::Android).registration_hint,
    )
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeRegistrationTarget(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jstring {
    into_java_string(
        &mut env,
        ime_host_adapter::adapter_profile_for(TargetPlatform::Android).registration_target,
    )
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeRegistrationReady(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jboolean {
    as_jboolean(ime_host_adapter::adapter_profile_for(TargetPlatform::Android).registration_ready)
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeActivateSession(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jboolean {
    session().activate();
    JNI_TRUE
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeActivateConversionSession(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jboolean {
    session().activate_conversion_only();
    JNI_TRUE
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeDeactivateSession(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
) {
    session().deactivate();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeSetInputLanguage(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
    value: JString<'_>,
) -> jboolean {
    as_jboolean(from_java_string(&mut env, value).is_some_and(|code| session().set_language(&code)))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeWarmInputLanguage(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
    value: JString<'_>,
) -> jboolean {
    as_jboolean(from_java_string(&mut env, value).is_some_and(|code| warm_input_language(&code)))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeReplaceMarkedText(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
    value: JString<'_>,
) -> jboolean {
    as_jboolean(from_java_string(&mut env, value).is_some_and(|text| session().replace(&text)))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeClearMarkedText(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
) {
    session().clear();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeMoveSelection(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    delta: jint,
) {
    session().move_selection(delta as isize);
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativePageCandidates(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    delta: jint,
) -> jboolean {
    as_jboolean(session().page_candidates(delta as isize))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeSelectCandidate(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    index: jint,
) {
    if index >= 0 {
        session().select(index as usize);
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeCommitCandidate(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
    language: JString<'_>,
    spelling: JString<'_>,
    page: jint,
    index: jint,
    text: JString<'_>,
) -> jboolean {
    // Decode before locking. Validation, selection and preparation share a
    // single lock acquisition and never fall through to an implicit commit.
    let Some(code) = from_java_string(&mut env, language) else {
        return JNI_FALSE;
    };
    let Some(spelling) = from_java_string(&mut env, spelling) else {
        return JNI_FALSE;
    };
    let Some(text) = from_java_string(&mut env, text) else {
        return JNI_FALSE;
    };
    as_jboolean(session().commit_candidate(&code, &spelling, page, index, &text))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeCommitSelected(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    force: jboolean,
) -> jboolean {
    as_jboolean(session().commit_selected(force != JNI_FALSE))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeCandidateCount(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jint {
    session().input().page().candidates.len() as jint
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeSelectedIndex(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jint {
    session().input().page().selected.unwrap_or_default() as jint
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeCandidateLabel(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
    index: jint,
) -> jstring {
    into_java_string(
        &mut env,
        session()
            .input()
            .page()
            .text(index as usize)
            .unwrap_or_default(),
    )
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeDisplayText(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jstring {
    into_java_string(&mut env, session().input().spelling())
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeRenderSnapshot(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jobjectArray {
    let payload = session().render_payload();
    into_java_string_array(&mut env, payload).unwrap_or(std::ptr::null_mut())
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeRenderPage(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jobjectArray {
    let payload = session().render_page();
    into_java_string_array(&mut env, payload).unwrap_or(std::ptr::null_mut())
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeRenderCandidates(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jobjectArray {
    let payload = session().render_candidates();
    into_java_string_array(&mut env, payload).unwrap_or(std::ptr::null_mut())
}

// Pure lookup for a displayed local or model conversion. Do not select,
// replace or page the active editor to find the word boundaries.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativePinyinSegments(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
    reading: JString<'_>,
    conversion: JString<'_>,
) -> jobjectArray {
    let Some(reading) = from_java_string(&mut env, reading) else {
        return std::ptr::null_mut();
    };
    let converted;
    let parts = if conversion.is_null() {
        crate::languages::chinese::pinyin_word_starts(&reading)
    } else {
        let Some(text) = from_java_string(&mut env, conversion) else {
            return std::ptr::null_mut();
        };
        converted = text;
        crate::languages::chinese::pinyin_segments(&reading, &converted)
    };
    let payload = parts
        .into_iter()
        .flat_map(|part| [part.prefix.to_owned(), part.remaining.to_owned()])
        .collect();
    into_java_string_array(&mut env, payload).unwrap_or(std::ptr::null_mut())
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_suzaku_android_ime_SuzakuNativeBridge_nativeTakeLastCommittedText(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jstring {
    into_java_string(&mut env, session().take_last_commit().unwrap_or_default())
}

/// Releases a string allocated by the Android bridge.
///
/// # Safety
/// `ptr` must be null or an unfreed pointer returned by `CString::into_raw`
/// using this library's allocator. The string's length must be unchanged, and
/// the caller must transfer exclusive ownership of the allocation.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn suzaku_android_string_free(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }

    // SAFETY: The caller transfers a live, unchanged CString allocation to us.
    unsafe {
        let _ = CString::from_raw(ptr);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn warming_offline_candidates_preserves_the_live_page_and_pending_commit() {
        let page = {
            let mut live = super::session();
            live.activate();
            assert!(live.replace("hel"));
            assert!(live.page_candidates(1));
            live.select(0);
            live.render_page()
        };
        assert!(!super::warm_input_language("unknown"));
        for code in ["zh", "ja", "en"] {
            assert!(super::warm_input_language(code), "{code}");
            assert_eq!(super::session().render_page(), page);
        }
        assert!(super::session().commit_selected(true));
        assert!(super::warm_input_language("zh"));
        let mut live = super::session();
        assert_eq!(live.take_last_commit().as_deref(), Some(page[4].as_str()));
        live.deactivate();
    }

    #[test]
    fn jni_round_trip_preserves_supplementary_characters_and_nul() {
        let text = "abc 🍵 𠮷 こんにちは\0";
        let value = jni::strings::JNIString::from(text);
        assert_eq!(super::decode_spelling(&value), text);
    }

    #[test]
    fn string_free_accepts_null_and_owned_cstring() {
        let raw = std::ffi::CString::new("android-bridge").unwrap().into_raw();
        // SAFETY: Null is accepted, and this test owns the unchanged allocation.
        unsafe {
            super::suzaku_android_string_free(std::ptr::null_mut());
            super::suzaku_android_string_free(raw);
        }
    }
}
