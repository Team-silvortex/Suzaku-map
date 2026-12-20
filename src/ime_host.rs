#[cfg(target_os = "linux")]
use crate::ime::companion::latency;
use crate::ime::editor::{EditorEvent, EditorLifecycle};
use crate::ime::settings::ImeSettings;
use crate::ime::{
    CommitOptions, CommitResult, EngineConfig, InputSource, SignalState, Snapshot, SpellingEdit,
    XRTabletImeEngine,
};
use crate::languages::BuiltinLanguage;
use crate::model::HttpModelProvider;
use std::ffi::{CStr, CString};
use std::sync::{Arc, Mutex, OnceLock};

mod control;
#[cfg(test)]
mod lifecycle_tests;
#[cfg(target_os = "linux")]
pub mod persistence;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostImeUpdate {
    pub active: bool,
    pub marked_text: String,
    pub draft_text: String,
    pub selected_index: usize,
    pub candidates: Vec<String>,
    pub committed_text: String,
}

pub struct HostImeSession {
    engine: XRTabletImeEngine,
    editor: EditorLifecycle,
    settings: ImeSettings,
    private: bool,
    #[cfg(target_os = "linux")]
    preferences: persistence::HostPreferences,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostImeBridgeSnapshot {
    pub active: bool,
    pub marked_text: String,
    pub draft_text: String,
    pub committed_text: String,
    pub candidate_count: usize,
    pub candidate_labels: Vec<String>,
    pub primary_candidate: Option<String>,
    pub selected_index: usize,
}

impl HostImeSession {
    pub fn new(config: EngineConfig) -> Self {
        let settings = ImeSettings {
            language: BuiltinLanguage::resolve(&config.default_language)
                .unwrap_or(BuiltinLanguage::English),
            ..Default::default()
        };
        Self {
            engine: XRTabletImeEngine::new(config),
            editor: EditorLifecycle::staging(),
            settings,
            private: false,
            #[cfg(target_os = "linux")]
            preferences: Default::default(),
        }
    }

    /// Process a native editor event without allocating a full update. A
    /// desktop host supplies absolute candidate indices and owns paging.
    /// Successful commit events prepare one chunk for [`Self::take_commit`].
    pub fn dispatch(&mut self, event: EditorEvent<'_>) -> bool {
        let committing = matches!(event, EditorEvent::Commit(_));
        let accepted = self.editor.dispatch(&mut self.engine, event);
        if committing {
            self.clear_private_context_after_attempt();
        }
        accepted
    }

    /// Take the pending native chunk exactly once, before the next edit.
    pub fn take_commit(&mut self) -> Option<String> {
        self.editor.take_commit()
    }

    pub fn activate(&mut self) -> HostImeUpdate {
        self.dispatch(EditorEvent::Activate);
        self.current_update()
    }

    pub fn deactivate(&mut self) -> HostImeUpdate {
        self.dispatch(EditorEvent::Deactivate);
        self.current_update()
    }

    pub fn is_active(&self) -> bool {
        self.editor.is_active()
    }

    pub fn update_signal(&mut self, signal: SignalState) -> HostImeUpdate {
        self.engine.update_signal_if_changed(signal);
        self.current_update()
    }

    pub fn replace_marked_text(&mut self, text: &str, source: InputSource) -> HostImeUpdate {
        self.dispatch(EditorEvent::Replace(text, source));
        self.current_update()
    }

    fn mirror_panel_spelling(&mut self, text: &str) {
        self.dispatch(EditorEvent::Activate);
        self.editor.discard_commit();
        self.engine.mirror_panel_spelling(text);
    }

    pub fn clear_marked_text(&mut self) -> HostImeUpdate {
        self.replace_marked_text("", InputSource::OnScreenPanel)
    }

    pub fn move_selection(&mut self, delta: isize) -> HostImeUpdate {
        self.dispatch(EditorEvent::Move(delta));
        self.current_update()
    }

    pub fn select_candidate(&mut self, index: usize) -> HostImeUpdate {
        self.dispatch(EditorEvent::Select(index));
        self.current_update()
    }

    pub fn commit_selected(&mut self, options: CommitOptions) -> (CommitResult, HostImeUpdate) {
        // Direct Rust callers receive the full result now, never a second
        // copy through the native take API.
        self.editor.discard_commit();
        let result = self.engine.commit_verbatim(options);
        self.clear_private_context_after_attempt();
        let update = self.current_update();
        (result, update)
    }

    fn clear_private_context_after_attempt(&mut self) {
        if self.private {
            self.engine.clear_session_context();
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        self.engine.snapshot()
    }

    pub fn apply_settings(&mut self, settings: ImeSettings) {
        let language_changed = self.settings.language != settings.language;
        if language_changed {
            self.editor.discard_commit();
        }
        // Only a task switch can reuse the current binding. A provider change
        // or disabling suggestions must retire even explicitly selected rows.
        if !language_changed
            && self.settings.provider == settings.provider
            && self.settings.llm_enabled == settings.llm_enabled
            && self.settings.completion_mode != settings.completion_mode
        {
            self.engine.set_prediction_output(settings.completion_mode);
            self.settings = settings;
            return;
        }
        if language_changed || !self.settings.provider.same_identity(&settings.provider) {
            self.engine.clear_prediction_context();
        }
        let provider = (settings.llm_enabled && !self.private).then(|| {
            Arc::new(HttpModelProvider::new(settings.provider.clone()))
                as Arc<dyn crate::prediction::PredictionProvider>
        });
        // Native language boundaries start an empty composition. A provider
        // change in the same field must preserve the spelling.
        self.engine.configure_input_prediction_with_wait(
            language_changed.then_some(settings.language),
            language_changed.then_some(""),
            provider,
            settings.completion_mode,
            settings.provider.prediction_wait(),
        );
        self.settings = settings;
    }

    pub fn set_private(&mut self, private: bool) {
        if self.private != private {
            self.editor.discard_commit();
            self.private = private;
            #[cfg(target_os = "linux")]
            if let Some(writer) = &self.preferences.writer {
                writer.set_private(private);
                // A canceled public save may be queued again on leaving privacy;
                // the worker's clear fence still rejects pre-clear revisions.
                if !private && self.engine.preference_revision() != 0 {
                    self.preferences.queued_revision = None;
                }
            }
            self.engine.clear_session_context();
            self.engine.set_preferences_enabled(!private);
            self.apply_settings(self.settings.clone());
        }
    }

    #[cfg(target_os = "linux")]
    fn schedule_preferences(&mut self) {
        if self.private || self.preferences.writer.is_none() {
            return;
        }
        let revision = self.engine.preference_revision();
        if self.preferences.queued_revision == Some(revision) {
            return;
        }
        match self.engine.preference_snapshot() {
            Ok(snapshot) => {
                self.preferences.writer.as_ref().unwrap().schedule(snapshot);
                self.preferences.queued_revision = Some(revision);
            }
            Err(error) => self.preferences.error = Some(error),
        }
    }

    fn clear_preferences_control(&mut self) -> serde_json::Value {
        #[cfg(target_os = "linux")]
        if self.preferences.enabled {
            let snapshot = self.engine.clear_preference_snapshot();
            let result = snapshot.and_then(|snapshot| {
                self.preferences.queued_revision = Some(snapshot.revision());
                self.preferences
                    .writer
                    .as_ref()
                    .ok_or(
                        self.preferences
                            .error
                            .unwrap_or(crate::preferences::persistence::PreferenceError::Busy),
                    )?
                    .clear(snapshot, std::time::Duration::from_millis(500))
            });
            return match result {
                Ok(id) => {
                    let mut response = control::response(
                        self,
                        Err("偏好文件清除请求已接受，完成前不能确认已清除".into()),
                    );
                    response["preference_clear_accepted"] = id.into();
                    response
                }
                Err(error) => control::response(self, Err(error.to_string())),
            };
        }
        self.engine.clear_preferences();
        control::response(self, Ok(()))
    }

    pub fn current_update(&self) -> HostImeUpdate {
        let snapshot = self.engine.snapshot();
        HostImeUpdate {
            active: self.is_active(),
            marked_text: snapshot.seed_text,
            draft_text: snapshot.draft_text,
            selected_index: snapshot.selected_index,
            candidates: snapshot.candidate_labels,
            committed_text: snapshot.committed_text,
        }
    }
}

static HOST_IME_BRIDGE_SESSION: OnceLock<Mutex<HostImeSession>> = OnceLock::new();

#[cfg(test)]
pub(crate) fn test_session_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|error| error.into_inner())
}

fn shared_host_ime_session() -> &'static Mutex<HostImeSession> {
    HOST_IME_BRIDGE_SESSION.get_or_init(|| {
        let mut session = HostImeSession::new(EngineConfig::default());
        let settings = ImeSettings::load().unwrap_or_else(|error| {
            eprintln!("Suzaku: {error}; using safe local defaults");
            ImeSettings::default()
        });
        session.apply_settings(settings);
        Mutex::new(session)
    })
}

fn with_shared_host_ime_session<T>(f: impl FnOnce(&mut HostImeSession) -> T) -> T {
    let mutex = shared_host_ime_session();
    let mut guard = mutex.lock().expect("shared host ime session lock poisoned");
    let result = f(&mut guard);
    #[cfg(target_os = "linux")]
    guard.schedule_preferences();
    result
}

pub fn host_bridge_snapshot() -> HostImeBridgeSnapshot {
    with_shared_host_ime_session(|session| {
        let update = session.current_update();
        HostImeBridgeSnapshot {
            active: update.active,
            marked_text: update.marked_text,
            draft_text: update.draft_text,
            committed_text: update.committed_text,
            candidate_count: update.candidates.len(),
            primary_candidate: update.candidates.first().cloned(),
            candidate_labels: update.candidates,
            selected_index: update.selected_index,
        }
    })
}

pub fn reset_host_bridge_session() {
    with_shared_host_ime_session(|session| {
        *session = HostImeSession::new(EngineConfig::default());
    });
}

fn dispatch_host_event(event: EditorEvent<'_>) -> bool {
    with_shared_host_ime_session(|session| session.dispatch(event))
}

pub fn host_bridge_activate() -> bool {
    dispatch_host_event(EditorEvent::Activate)
}

pub fn host_bridge_deactivate() {
    dispatch_host_event(EditorEvent::Deactivate);
}

pub fn host_bridge_replace_marked_text(text: &str, source: InputSource) -> bool {
    dispatch_host_event(EditorEvent::Replace(text, source))
}

pub(crate) fn host_bridge_mirror_panel_spelling(text: &str) {
    with_shared_host_ime_session(|session| session.mirror_panel_spelling(text));
}

pub fn host_bridge_clear_marked_text() {
    dispatch_host_event(EditorEvent::Clear);
}

pub fn host_bridge_move_selection(delta: isize) {
    dispatch_host_event(EditorEvent::Move(delta));
}

pub fn host_bridge_select_candidate(index: usize) {
    dispatch_host_event(EditorEvent::Select(index));
}

pub fn host_bridge_commit_selected(force: bool) -> bool {
    dispatch_host_event(EditorEvent::Commit(CommitOptions { force }))
}

pub fn host_bridge_take_last_committed_text() -> Option<String> {
    with_shared_host_ime_session(HostImeSession::take_commit)
}

fn read_optional_utf8(raw: *const std::os::raw::c_char) -> Option<String> {
    if raw.is_null() {
        return None;
    }

    let value = unsafe { CStr::from_ptr(raw) }.to_string_lossy().to_string();
    if value.is_empty() { None } else { Some(value) }
}

fn bridge_display_text(session: &HostImeSession) -> String {
    let draft = session.engine.draft_text();
    if !draft.is_empty() {
        draft.to_owned()
    } else {
        session.engine.marked_text().to_owned()
    }
}

fn into_raw_c_string(value: String) -> *mut std::os::raw::c_char {
    CString::new(value)
        .expect("host ime bridge string must not contain interior nulls")
        .into_raw()
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_companion_snapshot_utf8(
    host: *const std::os::raw::c_char,
    context: u64,
    revision: u64,
    focused: bool,
    private: bool,
    cursor_valid: bool,
    cursor_x: i32,
    cursor_y: i32,
    cursor_width: i32,
    cursor_height: i32,
) -> *mut std::os::raw::c_char {
    use crate::ime::companion::{
        MAX_FRAME_BYTES, NativeCandidate, NativeComposition, NativeCursorRect, NativeDisplayFrame,
        NativePrediction,
    };
    let Some(host) = read_optional_utf8(host) else {
        return std::ptr::null_mut();
    };
    let mut display = with_shared_host_ime_session(|session| {
        let engine = &session.engine;
        let public = focused && session.is_active() && !private && !session.private;
        let visible = public && !engine.marked_text().is_empty();
        let composition = NativeComposition {
            host,
            context,
            revision,
            focused,
            private: private || session.private,
            cursor: (public && cursor_valid)
                .then(|| NativeCursorRect::new(cursor_x, cursor_y, cursor_width, cursor_height))
                .flatten(),
            language: engine.active_language().to_owned(),
            seed: if visible {
                engine.marked_text().to_owned()
            } else {
                String::new()
            },
            selected: if visible { engine.selected_index() } else { 0 },
            candidates: if visible {
                engine
                    .candidates()
                    .iter()
                    .map(|c| NativeCandidate {
                        text: c.text.clone(),
                        label: c.label.clone(),
                        kind: c.kind,
                        source: c.source,
                        weight: c.score.clamp(0.0, 100.0).round() as u8,
                    })
                    .collect()
            } else {
                Vec::new()
            },
        };
        NativeDisplayFrame {
            composition,
            prediction: if visible {
                NativePrediction::from_engine(&session.engine)
            } else {
                None
            },
        }
    });
    let mut payload = display.to_json();
    let mut raw = payload.to_string();
    let frame = &mut display.composition;
    // Never evict a previously valid draft to make room for optional metadata.
    if raw.len() >= MAX_FRAME_BYTES
        && let Some(fields) = payload.as_object_mut()
        && fields.remove("prediction").is_some()
    {
        raw = payload.to_string();
    }
    // Keep the serialized byte limit (including the newline) and the receiver's
    // semantic checks without decoding our own serialization on every edit.
    if raw.len() >= MAX_FRAME_BYTES || NativeComposition::from_json(&payload).is_err() {
        frame.private = true;
        frame.cursor = None;
        frame.seed.clear();
        frame.candidates.clear();
        frame.selected = 0;
        raw = frame.to_json().to_string();
    }
    #[cfg(target_os = "linux")]
    latency::frame("published", latency::now(), frame);
    into_raw_c_string(raw + "\n")
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_activate() -> bool {
    host_bridge_activate()
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_deactivate() {
    host_bridge_deactivate();
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_poll_prediction() -> bool {
    with_shared_host_ime_session(|session| {
        session.is_active() && !session.private && session.engine.poll_prediction()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_prediction_pending() -> bool {
    with_shared_host_ime_session(|session| {
        session.is_active() && !session.private && session.engine.prediction_pending()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_set_private(private: bool) {
    with_shared_host_ime_session(|session| session.set_private(private));
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_language_kind() -> u32 {
    with_shared_host_ime_session(|session| match session.settings.language {
        BuiltinLanguage::ChineseSimplified => 1,
        BuiltinLanguage::English => 2,
        BuiltinLanguage::Japanese => 3,
    })
}

/// The native adapter must first check exact modifiers, a public active draft and Compose.
#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_alt_shortcut(key: u32) -> u32 {
    with_shared_host_ime_session(|session| {
        if !session.is_active() || session.private {
            return 0;
        }
        char::from_u32(key)
            .and_then(|key| session.settings.shortcut_profile.alt_action(key))
            .map_or(0, |action| action as u32)
    })
}

/// Native adapters retain focus, draft, privacy and Compose guards and translate
/// their exact modifier mask into Ctrl=1, Alt=2, Shift=4 without dropping extras.
#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_shortcut(key: u32, modifiers: u32) -> u32 {
    with_shared_host_ime_session(|session| {
        if !session.is_active() || session.private {
            return 0;
        }
        session
            .settings
            .shortcut_bindings
            .action(session.settings.shortcut_profile, key, modifiers)
            .map_or(0, |action| action as u32)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_control_utf8(
    raw: *const std::os::raw::c_char,
) -> *mut std::os::raw::c_char {
    let Some(command) = read_optional_utf8(raw) else {
        return std::ptr::null_mut();
    };
    let value = with_shared_host_ime_session(|session| {
        if command == "F" {
            return session.clear_preferences_control();
        }
        let result = control::settings_for_command(&command, &session.settings, ImeSettings::load)
            .and_then(|change| {
                if let Some(settings) = change {
                    // Reload explicitly adopts the file we just read. Narrow controls
                    // must never replace a newer file with the host's stale snapshot.
                    let expected = if command == "R" {
                        &settings
                    } else {
                        &session.settings
                    };
                    settings.save_if_unchanged(expected)?;
                    control::apply_settings(session, settings, command == "R");
                }
                Ok(())
            });
        control::response(session, result)
    });
    into_raw_c_string(value.to_string())
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_replace_marked_text_utf8(
    raw_text: *const std::os::raw::c_char,
) -> bool {
    replace_native_spelling(raw_text, SpellingEdit::Input)
}

#[cfg(target_os = "linux")]
#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_completion_edit_utf8(
    raw_text: *const std::os::raw::c_char,
    undo: bool,
) -> bool {
    replace_native_spelling(
        raw_text,
        if undo {
            SpellingEdit::UndoAdoption
        } else {
            SpellingEdit::Adopt
        },
    )
}

fn replace_native_spelling(raw_text: *const std::os::raw::c_char, edit: SpellingEdit) -> bool {
    let Some(text) = read_optional_utf8(raw_text) else {
        return false;
    };

    #[cfg(target_os = "linux")]
    let start = latency::now();
    let accepted = with_shared_host_ime_session(|session| {
        if edit != SpellingEdit::Input && (session.private || text.is_empty()) {
            return false;
        }
        session.editor.replace(
            &mut session.engine,
            &text,
            InputSource::HardwareKeyboard,
            edit,
        )
    });
    #[cfg(target_os = "linux")]
    if let Some(start) = start
        && let Some(end) = latency::now()
        && accepted
        && !text.is_empty()
        && with_shared_host_ime_session(|session| session.is_active() && !session.private)
    {
        latency::engine(start, end);
    }
    accepted
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_clear_marked_text() {
    host_bridge_clear_marked_text();
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_move_selection(delta: isize) {
    host_bridge_move_selection(delta);
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_select_candidate(index: usize) {
    host_bridge_select_candidate(index);
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_commit_selected(force: bool) -> bool {
    host_bridge_commit_selected(force)
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_candidate_count() -> usize {
    with_shared_host_ime_session(|session| session.engine.candidates().len())
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_selected_index() -> usize {
    with_shared_host_ime_session(|session| session.engine.selected_index())
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_enable_ibus_candidates() {
    with_shared_host_ime_session(|session| session.engine.enable_ibus_candidate_mix());
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_stage_completion_preference() {
    with_shared_host_ime_session(|session| {
        if session.is_active() && !session.private {
            session.engine.stage_selected_preference();
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_completion_text_utf8(
    explicit_only: bool,
) -> *mut std::os::raw::c_char {
    with_shared_host_ime_session(|session| {
        if !session.is_active() {
            return std::ptr::null_mut();
        }
        session
            .engine
            .selected_completion_text(explicit_only)
            .map(|text| into_raw_c_string(text.to_owned()))
            .unwrap_or(std::ptr::null_mut())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_ibus_candidate_label_utf8(
    index: usize,
) -> *mut std::os::raw::c_char {
    with_shared_host_ime_session(|session| {
        session
            .engine
            .ibus_candidate_label(index)
            .map(into_raw_c_string)
            .unwrap_or(std::ptr::null_mut())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_candidate_label_utf8(index: usize) -> *mut std::os::raw::c_char {
    with_shared_host_ime_session(|session| {
        session
            .engine
            .candidates()
            .get(index)
            .filter(|row| !row.label.is_empty())
            .map(|row| into_raw_c_string(row.label.clone()))
            .unwrap_or(std::ptr::null_mut())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_primary_candidate_utf8() -> *mut std::os::raw::c_char {
    suzaku_host_ime_candidate_label_utf8(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_display_text_utf8() -> *mut std::os::raw::c_char {
    let value = with_shared_host_ime_session(|session| bridge_display_text(session));
    if value.is_empty() {
        std::ptr::null_mut()
    } else {
        into_raw_c_string(value)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn suzaku_host_ime_take_last_committed_text_utf8() -> *mut std::os::raw::c_char {
    match host_bridge_take_last_committed_text() {
        Some(text) if !text.is_empty() => into_raw_c_string(text),
        _ => std::ptr::null_mut(),
    }
}

/// Releases a string allocated by the host IME bridge.
///
/// # Safety
/// `raw` must be null or an unfreed pointer returned by `CString::into_raw`
/// using this library's allocator. The string's length must be unchanged, and
/// the caller must transfer exclusive ownership of the allocation.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn suzaku_host_ime_free_utf8(raw: *mut std::os::raw::c_char) {
    if raw.is_null() {
        return;
    }
    // SAFETY: The caller transfers a live, unchanged CString allocation to us.
    unsafe {
        let _ = CString::from_raw(raw);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        HostImeSession, host_bridge_commit_selected, host_bridge_replace_marked_text,
        host_bridge_snapshot, host_bridge_take_last_committed_text, reset_host_bridge_session,
        suzaku_host_ime_activate, suzaku_host_ime_candidate_count,
        suzaku_host_ime_candidate_label_utf8, suzaku_host_ime_clear_marked_text,
        suzaku_host_ime_commit_selected, suzaku_host_ime_deactivate,
        suzaku_host_ime_display_text_utf8, suzaku_host_ime_free_utf8,
        suzaku_host_ime_move_selection, suzaku_host_ime_primary_candidate_utf8,
        suzaku_host_ime_replace_marked_text_utf8, suzaku_host_ime_select_candidate,
        suzaku_host_ime_selected_index, suzaku_host_ime_take_last_committed_text_utf8,
    };
    use crate::ime::{CommitOptions, EngineConfig, InputSource, SignalState};
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;

    fn host_bridge_test_lock() -> std::sync::MutexGuard<'static, ()> {
        super::test_session_lock()
    }

    #[test]
    fn host_session_tracks_marked_text_and_candidates() {
        let _guard = host_bridge_test_lock();
        let mut session = HostImeSession::new(EngineConfig::default());
        session.activate();
        let update = session.replace_marked_text("ni hao", InputSource::HardwareKeyboard);

        assert!(update.active);
        assert_eq!(update.marked_text, "ni hao");
        assert!(!update.candidates.is_empty());
    }

    #[test]
    fn host_private_fields_neither_learn_nor_use_public_preferences() {
        let mut session = HostImeSession::new(EngineConfig {
            default_language: "zh-Hans".into(),
            ..Default::default()
        });
        session.engine.enable_ibus_candidate_mix();
        session.activate();
        for _ in 0..8 {
            session.replace_marked_text("shijian", InputSource::HardwareKeyboard);
            let index = session
                .engine
                .candidates()
                .iter()
                .position(|c| c.text == "实践")
                .unwrap();
            session.select_candidate(index);
            assert!(session.commit_selected(CommitOptions { force: true }).0.ok);
        }
        assert_eq!(session.engine.preference_count(), 1);
        session.set_private(true);
        session.replace_marked_text("shijian", InputSource::HardwareKeyboard);
        assert_eq!(session.engine.candidates()[0].text, "时间");
        let index = session
            .engine
            .candidates()
            .iter()
            .position(|c| c.text == "事件")
            .unwrap();
        session.select_candidate(index);
        assert!(session.commit_selected(CommitOptions { force: true }).0.ok);
        assert_eq!(session.engine.preference_count(), 1);
        session.set_private(false);
        session.replace_marked_text("shijian", InputSource::HardwareKeyboard);
        assert_eq!(session.engine.candidates()[0].text, "实践");
    }

    #[test]
    fn authorized_cloud_provider_stays_disabled_in_private_fields() {
        use crate::model::{ModelProviderConfig, ModelScope};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut session = HostImeSession::new(EngineConfig::default());
        session.set_private(true);
        let started = std::time::Instant::now();
        session.apply_settings(crate::ime::settings::ImeSettings {
            llm_enabled: true,
            provider: ModelProviderConfig {
                scope: ModelScope::Cloud,
                cloud_consent: true,
                endpoint: format!(
                    "https://{}/v1/chat/completions",
                    listener.local_addr().unwrap()
                ),
                model: "arbitrary-family".into(),
                ..Default::default()
            },
            ..Default::default()
        });
        session.activate();
        let update = session.replace_marked_text("hel", InputSource::HardwareKeyboard);
        assert!(!update.candidates.is_empty());
        assert_eq!(
            session.engine.prediction_status(),
            crate::ime::PredictionStatus::Disabled
        );
        assert!(started.elapsed() < std::time::Duration::from_millis(300));
        listener.set_nonblocking(true).unwrap();
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }

    #[test]
    fn private_sessions_disable_predictions_and_never_retain_commit_context() {
        let mut session = HostImeSession::new(EngineConfig::default());
        session.apply_settings(crate::ime::settings::ImeSettings {
            language: crate::languages::BuiltinLanguage::ChineseSimplified,
            llm_enabled: true,
            ..Default::default()
        });
        session.activate();
        session.set_private(true);
        session.replace_marked_text("nihao", InputSource::HardwareKeyboard);
        assert_eq!(
            session.engine.prediction_status(),
            crate::ime::PredictionStatus::Disabled
        );
        let (result, update) = session.commit_selected(CommitOptions { force: true });
        assert_eq!(result.text.as_deref(), Some("你好"));
        assert!(update.committed_text.is_empty());
        session.set_private(false);
        assert_eq!(
            session.engine.prediction_status(),
            crate::ime::PredictionStatus::Idle
        );
    }

    #[test]
    fn completion_mode_switch_preserves_an_explicit_choice_until_the_next_edit() {
        use crate::prediction::PredictionOutput::{
            CompleteDraftReplacement as Standard, SentenceContinuation as Deep,
        };

        for mixed in [false, true] {
            for enabled in [false, true] {
                let mut session = HostImeSession::new(EngineConfig::default());
                if mixed {
                    session.engine.enable_ibus_candidate_mix();
                }
                session.activate();
                let mut settings = session.settings.clone();
                // No cloud consent, so an enabled worker cannot make a request.
                settings.provider.scope = crate::model::ModelScope::Cloud;
                settings.provider.endpoint = "https://example.invalid/v1/chat/completions".into();
                settings.provider.model = "synthetic".into();
                settings.llm_enabled = enabled;
                session.apply_settings(settings.clone());
                for text in ["hello", "hel"] {
                    session.replace_marked_text("hel", InputSource::HardwareKeyboard);
                    let index = session
                        .engine
                        .candidates()
                        .iter()
                        .position(|row| row.text == text)
                        .unwrap();
                    let selected = session.select_candidate(index);
                    for mode in [Deep, Standard] {
                        settings.completion_mode = mode;
                        super::control::apply_settings(&mut session, settings.clone(), false);
                        assert_eq!(session.engine.prediction_output(), enabled.then_some(mode));
                        assert_eq!(session.current_update(), selected);
                        // Space uses the explicit selection, including a literal
                        // chosen by number at the already highlighted index.
                        assert_eq!(session.engine.selected_completion_text(true), Some(text));
                        assert!(!session.engine.prediction_pending());
                    }
                }
                session.replace_marked_text("hell", InputSource::HardwareKeyboard);
                assert_eq!(session.engine.selected_completion_text(true), None);
                assert_eq!(session.engine.prediction_pending(), enabled);

                // A recipient change in the same patch must still retire the choice.
                session.select_candidate(0);
                settings.completion_mode = Deep;
                settings.provider.model = "another-model".into();
                super::control::apply_settings(&mut session, settings, false);
                assert_eq!(session.engine.selected_completion_text(true), None);
                assert_eq!(session.engine.prediction_pending(), enabled);
            }
        }
    }

    #[test]
    fn completion_mode_changes_refresh_prediction_without_changing_the_recipient_or_draft() {
        use crate::ime::PredictionStatus;
        use crate::model::ModelScope;
        use crate::prediction::PredictionOutput;

        let mut session = HostImeSession::new(EngineConfig::default());
        session.engine.enable_ibus_candidate_mix();
        session.activate();
        // A synthetic unconsented endpoint cannot be contacted even if a worker runs.
        let mut settings = session.settings.clone();
        settings.provider.scope = ModelScope::Cloud;
        settings.provider.endpoint = "https://example.invalid/v1/chat/completions".into();
        settings.provider.model = "synthetic".into();
        settings.completion_mode = PredictionOutput::SentenceContinuation;
        session.apply_settings(settings.clone());
        session.replace_marked_text("hello", InputSource::HardwareKeyboard);
        assert_eq!(
            session.engine.prediction_status(),
            PredictionStatus::Disabled
        );
        assert!(session.commit_selected(CommitOptions { force: true }).0.ok);
        let local = session.replace_marked_text("please ", InputSource::HardwareKeyboard);
        assert!(!local.candidates.is_empty());
        assert_eq!(local.committed_text, "hello");

        settings.llm_enabled = true;
        session.apply_settings(settings.clone());
        for mode in [
            PredictionOutput::CompleteDraftReplacement,
            PredictionOutput::SentenceContinuation,
        ] {
            session.engine.cancel_prediction();
            settings.completion_mode = mode;
            super::control::apply_settings(&mut session, settings.clone(), false);
            assert!(session.engine.prediction_pending());
            assert_eq!(session.current_update(), local);
            assert_eq!(session.settings.completion_mode, mode);
        }

        session.set_private(true);
        session.replace_marked_text("private", InputSource::HardwareKeyboard);
        assert_eq!(
            session.engine.prediction_status(),
            PredictionStatus::Disabled
        );
        assert!(session.current_update().committed_text.is_empty());
    }

    #[test]
    fn model_reload_preserves_the_current_draft_but_discards_previous_provider_context() {
        let mut session = HostImeSession::new(EngineConfig::default());
        session.activate();
        session.replace_marked_text("previous context", InputSource::HardwareKeyboard);
        session.commit_selected(CommitOptions { force: true });
        session.replace_marked_text("  current draft", InputSource::HardwareKeyboard);
        let mut settings = session.settings.clone();
        settings.provider.model = "new-model".into();
        // Prediction stays disabled: a settings reload must not perform network work here.
        session.apply_settings(settings.clone());
        let update = session.current_update();
        assert_eq!(
            update.marked_text, "  current draft",
            "reloading a model lost the active draft"
        );
        assert_eq!(update.draft_text, "  current draft");
        assert!(update.committed_text.is_empty());
        assert!(
            session.engine.undo().is_none(),
            "old-provider context must not survive in undo history"
        );
        session.apply_settings(settings.clone());
        assert_eq!(session.current_update().marked_text, "  current draft");
        settings.language = crate::languages::BuiltinLanguage::Japanese;
        session.apply_settings(settings);
        assert!(
            session.current_update().marked_text.is_empty(),
            "language boundaries still reset composition"
        );
    }

    #[test]
    fn custom_shortcut_controls_preserve_live_selection_prediction_and_engine_undo() {
        struct OfflineFixture;
        impl crate::prediction::PredictionProvider for OfflineFixture {
            fn predict(
                &self,
                _: &crate::prediction::PredictionRequest,
                _: &crate::prediction::PredictionCancellation,
            ) -> Result<crate::prediction::PredictionResponse, crate::prediction::PredictionError>
            {
                Err(crate::prediction::PredictionError::Unavailable)
            }
        }
        let mut session = HostImeSession::new(EngineConfig::default());
        session.activate();
        session.replace_marked_text("previous context", InputSource::HardwareKeyboard);
        assert_eq!(
            session
                .commit_selected(CommitOptions { force: true })
                .0
                .text
                .as_deref(),
            Some("previous context")
        );
        // A typed offline provider exercises pending preservation without I/O.
        // Results do not change engine state until explicitly polled.
        session
            .engine
            .configure_prediction_provider(Some(std::sync::Arc::new(OfflineFixture)));
        session.replace_marked_text("hel", InputSource::HardwareKeyboard);
        let hello = session
            .engine
            .candidates()
            .iter()
            .position(|candidate| candidate.text == "hello")
            .unwrap();
        session.select_candidate(hello);
        assert_eq!(
            session.engine.prediction_status(),
            crate::ime::PredictionStatus::Idle,
            "explicit selection must cancel the previous prediction"
        );
        let selected = session.snapshot();
        // Selection owns cancellation. Explicitly arm a fresh typed fixture
        // request after it, retaining the selected row before testing controls.
        session
            .engine
            .configure_prediction_provider(Some(std::sync::Arc::new(OfflineFixture)));
        assert_eq!(session.snapshot(), selected);
        let snapshot = session.snapshot();
        let before = session.settings.clone();
        assert!(session.engine.prediction_pending());
        let command =
            r#"U{"shortcut_bindings":{"adopt":"Ctrl+Shift+A","switch-language":"Ctrl+L"}}"#;
        for _ in 0..2 {
            let settings = super::control::settings_for_command(command, &session.settings, || {
                panic!("narrow control must not reload")
            })
            .unwrap()
            .unwrap();
            super::control::apply_settings(&mut session, settings, false);
            assert_eq!(session.snapshot(), snapshot);
            assert!(
                session.engine.prediction_pending(),
                "binding control rebuilt/cancelled prediction"
            );
            assert_eq!(session.settings.language, before.language);
            assert_eq!(session.settings.provider, before.provider);
            assert_eq!(session.settings.llm_enabled, before.llm_enabled);
        }
        let settings = super::control::settings_for_command(
            r#"U{"shortcut_profile":"home-row"}"#,
            &session.settings,
            || panic!("profile control must not reload"),
        )
        .unwrap()
        .unwrap();
        super::control::apply_settings(&mut session, settings, false);
        assert_eq!(session.snapshot(), snapshot);
        assert!(session.engine.prediction_pending());
        assert_eq!(
            session.settings.shortcut_profile,
            crate::ime::shortcuts::ShortcutProfile::HomeRow
        );
        let before_rejected = session.settings.clone();
        assert!(
            super::control::settings_for_command(
                r#"U{"llm_enabled":true,"shortcut_bindings":{"adopt":"Alt+J"}}"#,
                &session.settings,
                || panic!("invalid control must not reload")
            )
            .is_err()
        );
        assert_eq!(session.settings, before_rejected);
        assert_eq!(session.snapshot(), snapshot);
        let restored = session
            .engine
            .undo()
            .expect("configuration control erased engine history");
        // Engine undo restores committed context only, not the live draft;
        // native adoption/Compose undo is owned by the adapter's separate state.
        assert_eq!(restored.seed_text, "hel");
        assert_eq!(restored.draft_text, snapshot.draft_text);
        assert_eq!(restored.selected_index, snapshot.selected_index);
        assert_eq!(restored.committed_text, "");
        assert!(
            session.engine.undo().is_none(),
            "the one prior commit must be undone exactly once"
        );
    }

    #[test]
    fn deactivation_clears_context_and_pending_composition() {
        let mut session = HostImeSession::new(EngineConfig::default());
        session.activate();
        session.replace_marked_text("hello", InputSource::HardwareKeyboard);
        session.commit_selected(CommitOptions { force: true });
        session.replace_marked_text("world", InputSource::HardwareKeyboard);
        let update = session.deactivate();
        assert!(update.marked_text.is_empty());
        assert!(update.committed_text.is_empty());
        assert!(update.candidates.is_empty());
    }

    #[test]
    fn host_session_commit_moves_text_into_committed_state() {
        let _guard = host_bridge_test_lock();
        let mut session = HostImeSession::new(EngineConfig::default());
        session.activate();
        session.update_signal(SignalState {
            pointer_precision: 0.9,
            gaze_stability: 0.9,
            host_intent_weight: 0.9,
            source_confidence: 0.9,
        });
        session.replace_marked_text("tablet ime", InputSource::HardwareKeyboard);

        let (result, update) = session.commit_selected(CommitOptions { force: true });
        assert!(result.ok);
        assert!(update.marked_text.is_empty());
        assert!(!update.committed_text.is_empty());
    }

    #[test]
    fn host_context_concatenates_exact_native_chunks_in_all_languages() {
        for language in ["en", "zh-Hans", "ja"] {
            let mut session = HostImeSession::new(EngineConfig {
                default_language: language.into(),
                ..Default::default()
            });
            session.engine.enable_ibus_candidate_mix();
            session.activate();
            let mut expected = String::new();
            for chunk in ["foo", "bar", " ", "  café  ", "\u{3000}", "日本😀"] {
                session.replace_marked_text(chunk, InputSource::HardwareKeyboard);
                let index = session
                    .engine
                    .candidates()
                    .iter()
                    .position(|candidate| candidate.text == chunk)
                    .unwrap();
                session.select_candidate(index);
                let (result, update) = session.commit_selected(CommitOptions { force: true });
                expected.push_str(chunk);
                assert!(result.ok);
                assert_eq!(
                    result.text.as_deref(),
                    Some(expected.as_str()),
                    "{language}"
                );
                assert_eq!(result.snapshot.committed_text, expected, "{language}");
                assert_eq!(update.committed_text, expected, "{language}");
                assert!(update.marked_text.is_empty());
                assert!(update.candidates.is_empty());
            }
            let (result, update) = session.commit_selected(CommitOptions { force: true });
            assert!(!result.ok, "empty commit must remain rejected");
            assert_eq!(
                update.committed_text, expected,
                "failed commit altered context"
            );
            assert!(session.deactivate().committed_text.is_empty());
        }
    }

    #[test]
    fn native_context_join_does_not_change_independent_editor_spacing_or_undo() {
        let mut editor = crate::ime::XRTabletImeEngine::new(EngineConfig::default());
        editor.seed("hello");
        assert!(editor.commit(CommitOptions { force: true }).ok);
        editor.seed("world");
        let result = editor.commit(CommitOptions { force: true });
        assert!(result.ok);
        assert_eq!(result.text.as_deref(), Some("hello world"));
        assert_eq!(editor.undo().unwrap().committed_text, "hello");

        let mut host = HostImeSession::new(EngineConfig::default());
        host.activate();
        for chunk in ["hello", "world"] {
            host.replace_marked_text(chunk, InputSource::HardwareKeyboard);
            assert!(host.commit_selected(CommitOptions { force: true }).0.ok);
        }
        assert_eq!(host.current_update().committed_text, "helloworld");
        // This is internal engine history, not undo of already delivered app text.
        assert_eq!(host.engine.undo().unwrap().committed_text, "hello");
    }

    #[test]
    fn host_bridge_snapshot_starts_clean() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        let snapshot = host_bridge_snapshot();
        assert!(!snapshot.active);
        assert!(snapshot.marked_text.is_empty());
        assert_eq!(snapshot.candidate_count, 0);
        assert!(snapshot.candidate_labels.is_empty());
    }

    #[test]
    fn failed_commit_does_not_return_a_previous_output_chunk() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        assert!(suzaku_host_ime_activate());
        assert!(host_bridge_replace_marked_text(
            "previous",
            InputSource::OnScreenPanel
        ));
        assert!(host_bridge_commit_selected(true));
        assert!(!host_bridge_commit_selected(true));
        assert!(host_bridge_take_last_committed_text().is_none());
    }

    #[test]
    fn host_bridge_snapshot_starts_with_no_committed_text() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();

        assert!(host_bridge_take_last_committed_text().is_none());
    }

    #[test]
    fn host_bridge_commit_selected_is_noop_until_candidates_exist() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();

        assert!(!host_bridge_commit_selected(false));
        assert!(host_bridge_take_last_committed_text().is_none());
    }

    #[test]
    fn host_bridge_c_api_rejects_null_marked_text_pointer() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();

        assert!(!suzaku_host_ime_replace_marked_text_utf8(std::ptr::null()));
    }

    #[test]
    fn host_bridge_c_api_replaces_marked_text_and_reads_display_text() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        let text = CString::new("ni hao").expect("seed text");

        assert!(suzaku_host_ime_activate());
        assert!(suzaku_host_ime_replace_marked_text_utf8(text.as_ptr()));

        let snapshot = host_bridge_snapshot();
        assert!(snapshot.active);
        assert!(snapshot.candidate_count > 0);
        assert_eq!(suzaku_host_ime_candidate_count(), snapshot.candidate_count);

        let raw = suzaku_host_ime_display_text_utf8();
        assert!(!raw.is_null());
        let display = c_string_to_owned(raw);
        assert!(display.unwrap().contains("ni"));
    }

    #[test]
    fn host_bridge_c_api_handles_candidate_queries() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        let text = CString::new("ni hao").expect("seed text");

        assert!(suzaku_host_ime_replace_marked_text_utf8(text.as_ptr()));
        let _ = suzaku_host_ime_activate();

        let first = c_string_to_owned(suzaku_host_ime_candidate_label_utf8(0));
        let missing = suzaku_host_ime_candidate_label_utf8(9999);
        let primary = c_string_to_owned(suzaku_host_ime_primary_candidate_utf8());

        assert!(first.is_some());
        assert!(primary.is_some());
        assert!(missing.is_null());
    }

    #[test]
    fn host_bridge_c_api_rejects_empty_marked_text() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        let text = CString::new("").expect("empty text");

        assert!(!suzaku_host_ime_replace_marked_text_utf8(text.as_ptr()));
        let snapshot = host_bridge_snapshot();
        assert!(snapshot.marked_text.is_empty());
        assert_eq!(snapshot.candidate_count, 0);
        assert!(suzaku_host_ime_candidate_label_utf8(0).is_null());
        assert!(suzaku_host_ime_primary_candidate_utf8().is_null());
    }

    #[test]
    fn host_bridge_c_api_primary_candidate_is_null_before_candidates_exist() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();

        assert!(suzaku_host_ime_primary_candidate_utf8().is_null());
    }

    #[test]
    fn host_bridge_c_api_movement_clamps_selection_index() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        assert!(suzaku_host_ime_activate());
        let text = CString::new("ni hao").expect("seed text");
        assert!(suzaku_host_ime_replace_marked_text_utf8(text.as_ptr()));

        let count = host_bridge_snapshot().candidate_count;
        assert!(count > 0);

        suzaku_host_ime_move_selection(99);
        assert_eq!(host_bridge_snapshot().selected_index, count - 1);

        suzaku_host_ime_move_selection(-99);
        assert_eq!(host_bridge_snapshot().selected_index, 0);
    }

    #[test]
    fn host_bridge_c_api_select_candidate_ignores_out_of_range_index() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        let text = CString::new("ni hao").expect("seed text");
        assert!(suzaku_host_ime_replace_marked_text_utf8(text.as_ptr()));

        let start_index = host_bridge_snapshot().selected_index;
        suzaku_host_ime_select_candidate(usize::MAX);
        assert_eq!(host_bridge_snapshot().selected_index, start_index);
    }

    #[test]
    fn host_bridge_c_api_returns_null_display_text_until_seeded() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();

        assert!(suzaku_host_ime_display_text_utf8().is_null());
        let text = CString::new("ni hao").expect("seed text");
        assert!(suzaku_host_ime_replace_marked_text_utf8(text.as_ptr()));

        let display = c_string_to_owned(suzaku_host_ime_display_text_utf8());
        assert!(display.as_deref().is_some_and(|value| !value.is_empty()));
    }

    #[test]
    fn host_bridge_c_api_commits_with_force_and_reports_last_chunk() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        let text = CString::new("ni hao").expect("seed text");

        assert!(suzaku_host_ime_activate());
        assert!(suzaku_host_ime_replace_marked_text_utf8(text.as_ptr()));

        let committed = suzaku_host_ime_commit_selected(true);
        assert!(committed);
        let last_commit = c_string_to_owned(suzaku_host_ime_take_last_committed_text_utf8());
        assert!(!last_commit.as_deref().unwrap_or_default().is_empty());
    }

    #[test]
    fn host_bridge_c_api_take_last_committed_text_utf8_is_one_shot() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        let text = CString::new("ni hao").expect("seed text");

        assert!(suzaku_host_ime_activate());
        assert!(suzaku_host_ime_replace_marked_text_utf8(text.as_ptr()));
        assert!(suzaku_host_ime_commit_selected(true));

        let first = c_string_to_owned(suzaku_host_ime_take_last_committed_text_utf8());
        assert!(first.as_deref().is_some_and(|value| !value.is_empty()));

        let second = suzaku_host_ime_take_last_committed_text_utf8();
        assert!(second.is_null());
    }

    #[test]
    fn bridge_reads_and_delivery_match_the_full_session_after_a_long_commit() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        assert!(suzaku_host_ime_activate());
        let prefix = "前😀 ".repeat(1024);
        assert!(host_bridge_replace_marked_text(
            &prefix,
            InputSource::HardwareKeyboard
        ));
        let before = host_bridge_snapshot();
        assert!(!host_bridge_commit_selected(false));
        assert_eq!(host_bridge_snapshot(), before);
        assert!(host_bridge_take_last_committed_text().is_none());
        assert!(host_bridge_commit_selected(true));
        assert_eq!(host_bridge_take_last_committed_text(), Some(prefix.clone()));
        assert!(host_bridge_replace_marked_text(
            "hel",
            InputSource::HardwareKeyboard
        ));
        suzaku_host_ime_move_selection(1);
        let view = host_bridge_snapshot();
        assert_eq!(view.committed_text, prefix);
        assert!(view.candidate_count > 1);
        assert_eq!(suzaku_host_ime_candidate_count(), view.candidate_count);
        assert_eq!(suzaku_host_ime_selected_index(), view.selected_index);
        assert_eq!(
            c_string_to_owned(suzaku_host_ime_primary_candidate_utf8()),
            view.primary_candidate
        );
        assert_eq!(
            c_string_to_owned(suzaku_host_ime_display_text_utf8()),
            Some(view.draft_text.clone())
        );
        for (index, label) in view.candidate_labels.iter().enumerate() {
            assert_eq!(
                c_string_to_owned(suzaku_host_ime_candidate_label_utf8(index)).as_ref(),
                Some(label)
            );
        }
        assert!(host_bridge_commit_selected(true));
        assert_eq!(
            host_bridge_take_last_committed_text().as_ref(),
            Some(&view.draft_text)
        );
        assert_eq!(
            host_bridge_snapshot().committed_text,
            prefix + &view.draft_text
        );
        reset_host_bridge_session();
    }

    #[test]
    fn bridge_private_attempts_clear_context_even_when_confirmation_is_required() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        assert!(suzaku_host_ime_activate());
        super::suzaku_host_ime_set_private(true);
        for force in [false, true] {
            let text = "a long literal requiring confirmation";
            assert!(host_bridge_replace_marked_text(
                text,
                InputSource::HardwareKeyboard
            ));
            assert_eq!(host_bridge_commit_selected(force), force);
            assert_eq!(
                host_bridge_take_last_committed_text().as_deref(),
                force.then_some(text)
            );
            let snapshot = host_bridge_snapshot();
            assert!(snapshot.committed_text.is_empty());
            assert!(snapshot.marked_text.is_empty());
            assert_eq!(snapshot.candidate_count, 0);
        }
        reset_host_bridge_session();
    }

    #[test]
    fn host_bridge_incremental_commits_preserve_the_exact_candidate() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        assert!(suzaku_host_ime_activate());
        for text in ["first", "  second  ", "\u{3000}third", "first repeated"] {
            assert!(host_bridge_replace_marked_text(
                text,
                InputSource::OnScreenPanel
            ));
            assert!(host_bridge_commit_selected(true));
            assert_eq!(
                host_bridge_take_last_committed_text().as_deref(),
                Some(text)
            );
            assert!(host_bridge_take_last_committed_text().is_none());
        }
    }

    #[test]
    fn host_bridge_c_api_clears_marked_text_and_keeps_snapshot_stable() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        let text = CString::new("ni hao").expect("seed text");

        assert!(suzaku_host_ime_replace_marked_text_utf8(text.as_ptr()));
        assert!(!host_bridge_snapshot().marked_text.is_empty());
        suzaku_host_ime_clear_marked_text();
        assert!(host_bridge_snapshot().marked_text.is_empty());
    }

    #[test]
    fn host_bridge_c_api_tracks_selection_and_free_pointer_api() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();

        let raw_ptr = CString::new("ni hao").expect("seed text").into_raw();
        assert!(suzaku_host_ime_replace_marked_text_utf8(raw_ptr));
        let selected_before = suzaku_host_ime_selected_index();
        assert_eq!(selected_before, 0);
        // SAFETY: This test owns the unchanged allocation created above.
        unsafe { suzaku_host_ime_free_utf8(raw_ptr) };
    }

    #[test]
    fn host_bridge_c_api_free_utf8_accepts_null() {
        // SAFETY: Null is explicitly accepted by the release API.
        unsafe { suzaku_host_ime_free_utf8(std::ptr::null_mut()) };
    }

    #[test]
    fn read_optional_utf8_treats_embedded_nul_and_empty_inputs_as_expected() {
        let bytes = [
            c"ni hao".to_bytes_with_nul(),
            c"ignored".to_bytes_with_nul(),
        ]
        .concat();
        let with_prefix = bytes.as_ptr().cast();
        let blank = c"".as_ptr();

        assert_eq!(
            super::read_optional_utf8(with_prefix),
            Some("ni hao".to_string())
        );
        assert_eq!(super::read_optional_utf8(blank), None);
    }

    #[test]
    fn host_bridge_replace_marked_text_tracks_input_source() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();

        assert!(host_bridge_replace_marked_text(
            "ni hao",
            crate::ime::InputSource::OnScreenPanel
        ));
        assert_eq!(host_bridge_snapshot().marked_text, "ni hao");
    }

    #[test]
    fn host_bridge_c_api_deactivate_clears_active_state() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        let text = CString::new("ni hao").expect("seed text");

        assert!(suzaku_host_ime_activate());
        assert!(suzaku_host_ime_replace_marked_text_utf8(text.as_ptr()));
        assert!(host_bridge_snapshot().active);

        suzaku_host_ime_deactivate();
        assert!(!host_bridge_snapshot().active);
    }

    #[test]
    fn host_bridge_custom_shortcut_ffi_preserves_privacy_activity_and_legacy_aliases() {
        let _guard = host_bridge_test_lock();
        reset_host_bridge_session();
        super::with_shared_host_ime_session(|session| {
            session.settings.shortcut_profile = crate::ime::shortcuts::ShortcutProfile::HomeRow;
            session.settings.shortcut_bindings =
                crate::ime::shortcuts::ShortcutBindings::from_json(
                    &serde_json::json!({"adopt":"Ctrl+Shift+A","switch-language":"Ctrl+L"}),
                )
                .unwrap();
        });
        assert_eq!(super::suzaku_host_ime_shortcut(b'a' as u32, 5), 0);
        assert_eq!(super::suzaku_host_ime_alt_shortcut(b'j' as u32), 0);
        assert!(suzaku_host_ime_activate());
        assert_eq!(super::suzaku_host_ime_shortcut(b'A' as u32, 5), 5);
        assert_eq!(super::suzaku_host_ime_shortcut(b'l' as u32, 1), 6);
        assert_eq!(super::suzaku_host_ime_shortcut(32, 5), 0);
        assert_eq!(super::suzaku_host_ime_shortcut(b'j' as u32, 2), 2);
        assert_eq!(super::suzaku_host_ime_alt_shortcut(b'j' as u32), 2);
        assert_eq!(super::suzaku_host_ime_shortcut(b';' as u32, 2), 5);
        assert_eq!(super::suzaku_host_ime_shortcut(b'A' as u32, 13), 0);
        assert_eq!(super::suzaku_host_ime_shortcut(b'A' as u32, 7), 0);
        super::suzaku_host_ime_set_private(true);
        assert_eq!(super::suzaku_host_ime_shortcut(b'a' as u32, 5), 0);
        assert_eq!(super::suzaku_host_ime_shortcut(b'l' as u32, 1), 0);
        assert_eq!(super::suzaku_host_ime_alt_shortcut(b'j' as u32), 0);
        super::suzaku_host_ime_set_private(false);
        suzaku_host_ime_deactivate();
        assert_eq!(super::suzaku_host_ime_shortcut(b'a' as u32, 5), 0);
        reset_host_bridge_session();
    }

    #[test]
    fn companion_cursor_is_public_bounded_and_does_not_change_composition() {
        use crate::ime::companion::{NativeComposition, NativeCursorRect};

        let _guard = host_bridge_test_lock();
        for (active, focused, private, session_private, valid, width) in [
            (true, true, false, false, true, 0),
            (true, true, false, false, false, 0),
            (true, true, false, false, true, -1),
            (true, true, false, false, true, 65_536),
            (true, false, false, false, true, 0),
            (true, true, true, false, true, 0),
            (true, true, false, true, true, 0),
            (false, true, false, false, true, 0),
        ] {
            reset_host_bridge_session();
            super::with_shared_host_ime_session(|session| {
                if active {
                    session.activate();
                }
                session.private = session_private;
            });
            let before = host_bridge_snapshot();
            let raw = c_string_to_owned(super::suzaku_host_ime_companion_snapshot_utf8(
                c"00000000-0000-0000-0000-000000000001".as_ptr(),
                7,
                42,
                focused,
                private,
                valid,
                -200,
                300,
                width,
                24,
            ))
            .unwrap();
            let frame = NativeComposition::parse(raw.as_bytes()).unwrap();
            let expected =
                if active && focused && !private && !session_private && valid && width == 0 {
                    NativeCursorRect::new(-200, 300, 0, 24)
                } else {
                    None
                };
            assert_eq!(frame.cursor, expected);
            assert_eq!((frame.context, frame.revision), (7, 42));
            assert_eq!(host_bridge_snapshot(), before);
        }
        reset_host_bridge_session();
    }

    #[test]
    fn companion_byte_limits_hide_only_the_view_and_preserve_native_text() {
        use crate::ime::companion::{MAX_FRAME_BYTES, MAX_TEXT_BYTES, NativeComposition};
        use crate::languages::BuiltinLanguage;

        let _guard = host_bridge_test_lock();
        let drafts = [
            "x".repeat(MAX_TEXT_BYTES),
            "\"\\".repeat(MAX_TEXT_BYTES / 2),
            format!("{}é", "界".repeat(MAX_TEXT_BYTES / 3)),
            "😀".repeat(MAX_TEXT_BYTES / 4),
            "\u{a0}".repeat(MAX_TEXT_BYTES / 2),
        ];
        for language in [
            BuiltinLanguage::English,
            BuiltinLanguage::ChineseSimplified,
            BuiltinLanguage::Japanese,
        ] {
            reset_host_bridge_session();
            super::with_shared_host_ime_session(|session| {
                *session = HostImeSession::new(EngineConfig {
                    default_language: language.id().into(),
                    ..EngineConfig::default()
                });
                session.engine.enable_ibus_candidate_mix();
                session.activate();
            });
            for draft in &drafts {
                assert_eq!(draft.len(), MAX_TEXT_BYTES);
                for overflow in [false, true] {
                    let text = format!("{draft}{}", if overflow { "x" } else { "" });
                    assert!(host_bridge_replace_marked_text(
                        &text,
                        InputSource::HardwareKeyboard
                    ));
                    let before = host_bridge_snapshot();
                    let raw = c_string_to_owned(super::suzaku_host_ime_companion_snapshot_utf8(
                        c"00000000-0000-0000-0000-000000000001".as_ptr(),
                        7,
                        42,
                        true,
                        false,
                        true,
                        100,
                        200,
                        0,
                        24,
                    ))
                    .unwrap();
                    assert!(raw.ends_with('\n') && raw.len() <= MAX_FRAME_BYTES);
                    let frame = NativeComposition::parse(raw.as_bytes()).unwrap();
                    assert_eq!((frame.context, frame.revision), (7, 42));
                    assert_eq!(frame.language, language.id());
                    assert!(frame.focused);
                    assert_eq!(frame.private, overflow);
                    if overflow {
                        assert!(frame.cursor.is_none());
                        assert!(frame.seed.is_empty() && frame.candidates.is_empty());
                        assert_eq!(frame.selected, 0);
                    } else {
                        assert_eq!(
                            frame.cursor,
                            crate::ime::companion::NativeCursorRect::new(100, 200, 0, 24)
                        );
                        assert_eq!(frame.seed, text);
                        assert_eq!(frame.candidates.len(), 1);
                        assert_eq!(frame.candidates[0].text, text);
                    }
                    assert_eq!(host_bridge_snapshot(), before);
                    assert_eq!(before.marked_text, text);
                    assert_eq!(before.draft_text, text);
                    // Serialization limits must not turn the actual field
                    // private or change the selected native commit payload.
                    super::with_shared_host_ime_session(|session| assert!(!session.private));
                    assert!(host_bridge_commit_selected(true));
                    assert_eq!(
                        host_bridge_take_last_committed_text().as_deref(),
                        Some(text.as_str())
                    );
                }
            }
        }
        reset_host_bridge_session();
    }

    fn c_string_to_owned(raw: *mut c_char) -> Option<String> {
        if raw.is_null() {
            return None;
        }
        let text = unsafe { CStr::from_ptr(raw).to_string_lossy().into_owned() };
        unsafe {
            let _ = CString::from_raw(raw);
        }
        Some(text)
    }
}
