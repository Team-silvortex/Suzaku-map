//! Black-box contract shared by a desktop host and a portable offline keyboard.
use suzaku_map::{
    ime::{
        CommitOptions, EngineConfig, InputSource,
        editor::{EditorEvent, OfflineEditor},
        offline::CorrectionMode,
    },
    ime_host::HostImeSession,
    languages::BuiltinLanguage,
};

fn spelling(text: &str) -> EditorEvent<'_> {
    EditorEvent::Replace(text, InputSource::HardwareKeyboard)
}

fn commit() -> EditorEvent<'static> {
    EditorEvent::Commit(CommitOptions { force: true })
}

#[test]
fn one_event_stream_keeps_delivery_and_editor_boundaries_in_sync() {
    use EditorEvent::*;
    let mut desktop = HostImeSession::new(EngineConfig::default());
    let mut keyboard = OfflineEditor::new(BuiltinLanguage::English, CorrectionMode::Disabled);
    assert!(!keyboard.dispatch(spelling("late")));
    assert!(!keyboard.is_active());

    // Each target still ranks its own list. An explicit spelling choice gives
    // both editors the same expected bytes, including whitespace.
    for event in [Activate, spelling("hello  "), Select(0), Activate, commit()] {
        assert!(desktop.dispatch(event.clone()));
        assert!(keyboard.dispatch(event));
    }
    assert_eq!(desktop.take_commit().as_deref(), Some("hello  "));
    assert_eq!(keyboard.take_commit().as_deref(), Some("hello  "));
    assert_eq!(desktop.take_commit(), None);
    assert_eq!(keyboard.take_commit(), None);

    for event in [spelling("second"), commit(), Deactivate, Deactivate] {
        assert!(desktop.dispatch(event.clone()));
        assert!(keyboard.dispatch(event));
    }
    for event in [
        spelling("late"),
        Clear,
        Move(1),
        Select(0),
        Page(1),
        commit(),
    ] {
        assert!(!desktop.dispatch(event.clone()));
        assert!(!keyboard.dispatch(event));
    }
    assert!(desktop.dispatch(Activate));
    assert!(keyboard.dispatch(Activate));
    assert_eq!(desktop.take_commit(), None);
    assert_eq!(keyboard.take_commit(), None);
    assert!(desktop.current_update().marked_text.is_empty());
    assert!(keyboard.input().spelling().is_empty());
}

#[test]
fn keyboard_indices_are_page_local_and_desktop_paging_stays_external() {
    use EditorEvent::*;
    let mut desktop = HostImeSession::new(EngineConfig::default());
    let mut keyboard =
        OfflineEditor::new(BuiltinLanguage::ChineseSimplified, CorrectionMode::Disabled);
    for event in [Activate, spelling("ni")] {
        assert!(desktop.dispatch(event.clone()));
        assert!(keyboard.dispatch(event));
    }
    let before = desktop.current_update();
    assert!(!desktop.dispatch(Page(1)));
    assert!(!desktop.dispatch(Select(usize::MAX)));
    assert_eq!(desktop.current_update(), before);

    assert!(keyboard.dispatch(Page(1)));
    assert!(keyboard.dispatch(Activate));
    assert_eq!(keyboard.input().page().index, 1);
    assert!(!keyboard.dispatch(Select(usize::MAX)));
    assert_eq!(keyboard.input().explicit_selection(), None);
    assert!(keyboard.dispatch(Select(0)));
    assert!(keyboard.dispatch(commit()));
    assert_eq!(keyboard.take_commit().as_deref(), Some("你们"));
}

#[test]
fn closing_one_editor_does_not_steal_another_editors_pending_chunk() {
    use EditorEvent::*;
    let keyboard = || OfflineEditor::new(BuiltinLanguage::English, CorrectionMode::EnglishQwerty);
    let (mut first, mut second) = (keyboard(), keyboard());
    for input in [&mut first, &mut second] {
        assert!(input.dispatch(Activate));
        assert!(input.dispatch(spelling("hlelo")));
        assert!(input.dispatch(Select(1)));
        assert!(input.dispatch(commit()));
    }
    assert!(first.dispatch(Deactivate));
    assert!(first.dispatch(Activate));
    assert_eq!(first.take_commit(), None);
    assert_eq!(second.take_commit().as_deref(), Some("hello"));
    assert!(second.dispatch(spelling("draft")));
    assert!(second.dispatch(commit()));
    assert!(!second.dispatch(commit()));
    assert_eq!(second.take_commit(), None);
}
