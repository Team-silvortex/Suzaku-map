use super::*;

fn with_clean_bridge(test: impl FnOnce()) {
    let _guard = test_session_lock();
    reset_host_bridge_session();
    test();
    reset_host_bridge_session();
}

fn leave_unclaimed_commit() {
    assert!(suzaku_host_ime_replace_marked_text_utf8(c"first".as_ptr()));
    assert!(suzaku_host_ime_commit_selected(true));
}

#[test]
fn preactivation_seed_survives_activation_but_detached_edits_are_rejected() {
    with_clean_bridge(|| {
        assert!(suzaku_host_ime_replace_marked_text_utf8(c"hel".as_ptr()));
        assert!(!host_bridge_snapshot().active);
        assert!(suzaku_host_ime_activate());
        assert!(suzaku_host_ime_candidate_count() > 1);
        suzaku_host_ime_select_candidate(1);
        let active = host_bridge_snapshot();
        assert_eq!(active.marked_text, "hel");
        assert_eq!(active.selected_index, 1);
        assert!(suzaku_host_ime_activate());
        assert_eq!(host_bridge_snapshot(), active);

        suzaku_host_ime_deactivate();
        let detached = host_bridge_snapshot();
        assert!(!detached.active);
        assert!(detached.marked_text.is_empty());
        assert_eq!(detached.candidate_count, 0);
        assert!(!suzaku_host_ime_replace_marked_text_utf8(c"late".as_ptr()));
        suzaku_host_ime_move_selection(1);
        suzaku_host_ime_select_candidate(0);
        assert!(!suzaku_host_ime_commit_selected(true));
        assert_eq!(host_bridge_snapshot(), detached);
        assert!(suzaku_host_ime_activate());
        assert!(host_bridge_snapshot().marked_text.is_empty());
        assert!(suzaku_host_ime_replace_marked_text_utf8(c"new".as_ptr()));
    });
}

#[test]
fn unclaimed_commit_cannot_follow_focus_to_another_editor() {
    with_clean_bridge(|| {
        assert!(host_bridge_activate());
        leave_unclaimed_commit();
        host_bridge_deactivate();
        assert!(host_bridge_activate());
        assert_eq!(host_bridge_take_last_committed_text(), None);
        assert!(host_bridge_snapshot().committed_text.is_empty());
    });
}

#[test]
fn clearing_or_replacing_the_draft_retires_unclaimed_output() {
    with_clean_bridge(|| {
        assert!(host_bridge_activate());
        leave_unclaimed_commit();
        host_bridge_clear_marked_text();
        assert_eq!(host_bridge_take_last_committed_text(), None);

        leave_unclaimed_commit();
        assert!(host_bridge_replace_marked_text(
            "new",
            InputSource::HardwareKeyboard
        ));
        assert_eq!(host_bridge_take_last_committed_text(), None);
        assert_eq!(host_bridge_snapshot().marked_text, "new");
    });
}

#[test]
fn privacy_boundaries_discard_output_but_private_delivery_still_works_once() {
    with_clean_bridge(|| {
        assert!(host_bridge_activate());
        leave_unclaimed_commit();
        suzaku_host_ime_set_private(true);
        assert_eq!(host_bridge_take_last_committed_text(), None);
        leave_unclaimed_commit();
        assert!(host_bridge_snapshot().committed_text.is_empty());
        assert_eq!(
            host_bridge_take_last_committed_text().as_deref(),
            Some("first")
        );
        assert_eq!(host_bridge_take_last_committed_text(), None);

        leave_unclaimed_commit();
        suzaku_host_ime_set_private(false);
        assert_eq!(host_bridge_take_last_committed_text(), None);
    });
}

#[test]
fn language_change_discards_unclaimed_output() {
    with_clean_bridge(|| {
        assert!(host_bridge_activate());
        leave_unclaimed_commit();
        with_shared_host_ime_session(|session| {
            session.apply_settings(ImeSettings {
                language: BuiltinLanguage::Japanese,
                ..ImeSettings::default()
            });
        });
        assert_eq!(host_bridge_take_last_committed_text(), None);
        assert!(host_bridge_snapshot().committed_text.is_empty());
    });
}
