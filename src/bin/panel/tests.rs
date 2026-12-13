use super::*;

#[test]
fn auxiliary_fonts_follow_ui_locale_while_main_follows_current_input() {
    use suzaku_map::ui::UiLanguage;
    for ui in UiLanguage::ALL {
        for input in ["ja", "zh-Hans", "en"] {
            assert_eq!(PanelWindowKind::Main.font_language(ui, input), input);
            assert_eq!(
                PanelWindowKind::Settings.font_language(ui, input),
                ui.resolved().id()
            );
        }
    }
}

#[test]
fn panel_chrome_defaults_to_llm_disabled() {
    let chrome = PanelChromeState::default();

    assert!(!chrome.llm_enabled);
}

#[test]
fn settings_mirroring_keeps_recording_local_without_missing_saved_controls() {
    use suzaku_map::ime::shortcuts::{ShortcutAction, ShortcutBindings, ShortcutChord};
    let mut main = PanelChromeState::default();
    let mut settings = main.clone();
    settings.shortcut_recording = Some(ShortcutAction::Next);
    settings.shortcut_recording_error = "conflict".into();
    assert!(!mirror_settings_chrome(&mut settings, &main));
    main.shortcut_bindings = ShortcutBindings::default().with_binding(
        ShortcutAction::Previous,
        Some(ShortcutChord::parse("Ctrl+K").unwrap()),
    );
    main.shortcut_edit_generation += 1;
    assert!(mirror_settings_chrome(&mut settings, &main));
    assert_eq!(settings.shortcut_bindings, main.shortcut_bindings);
    assert_eq!(
        settings.shortcut_edit_generation,
        main.shortcut_edit_generation
    );
    assert_eq!(settings.shortcut_recording, Some(ShortcutAction::Next));
    assert_eq!(settings.shortcut_recording_error, "conflict");
    assert_eq!(main.shortcut_recording, None);
    assert!(main.shortcut_recording_error.is_empty());
    assert!(!mirror_settings_chrome(&mut settings, &main));
}

#[test]
fn voice_fallback_only_runs_when_bridge_is_unavailable() {
    assert!(!PanelState::voice_fallback_allowed(
        VoicePermissionState::Pending,
        true
    ));
    assert!(!PanelState::voice_fallback_allowed(
        VoicePermissionState::Denied,
        true
    ));
    assert!(PanelState::voice_fallback_allowed(
        VoicePermissionState::Unavailable,
        true
    ));
    assert!(PanelState::voice_fallback_allowed(
        VoicePermissionState::Unknown,
        false
    ));
}

#[test]
fn voice_fallback_allowed_with_unavailable_bridge_always_true() {
    assert!(PanelState::voice_fallback_allowed(
        VoicePermissionState::Pending,
        false
    ));
    assert!(PanelState::voice_fallback_allowed(
        VoicePermissionState::Denied,
        false
    ));
    assert!(PanelState::voice_fallback_allowed(
        VoicePermissionState::Error,
        false
    ));
    assert!(PanelState::voice_fallback_allowed(
        VoicePermissionState::Ready,
        false
    ));
    assert!(PanelState::voice_fallback_allowed(
        VoicePermissionState::Unavailable,
        false
    ));
}

#[test]
fn suzaku_bird_svg_asset_exists() {
    let icon_path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets/icons/suzaku-bird.svg");
    assert!(icon_path.exists(), "missing {}", icon_path.display());
}

#[test]
fn voice_transcript_normalization_collapses_whitespace() {
    assert_eq!(
        PanelState::normalize_voice_transcript("  hello   xr \n panel  "),
        "hello xr panel"
    );
}

#[test]
fn normalize_voice_transcript_preserves_emoji_and_kaomoji_tokens() {
    assert_eq!(
        PanelState::normalize_voice_transcript("  ٩(◕‿◕｡)۶  😀  (^_^)  "),
        "٩(◕‿◕｡)۶ 😀 (^_^)"
    );
}

#[test]
fn voice_auto_insert_requires_stable_ready_transcript() {
    assert!(!PanelState::should_auto_insert_voice_transcript(
        "hello",
        Duration::from_millis(899),
        VoiceCaptureState::Listening,
        VoicePermissionState::Ready,
    ));
    assert!(PanelState::should_auto_insert_voice_transcript(
        "hello xr",
        Duration::from_millis(900),
        VoiceCaptureState::Listening,
        VoicePermissionState::Ready,
    ));
    assert!(!PanelState::should_auto_insert_voice_transcript(
        "hello xr",
        Duration::from_millis(900),
        VoiceCaptureState::Idle,
        VoicePermissionState::Ready,
    ));
}

#[test]
fn voice_auto_insert_accepts_long_single_token_when_stable() {
    assert!(PanelState::should_auto_insert_voice_transcript(
        "abcdef",
        Duration::from_millis(900),
        VoiceCaptureState::Listening,
        VoicePermissionState::Ready,
    ));
}

#[test]
fn voice_auto_insert_accepts_short_multiple_words_when_stable() {
    assert!(PanelState::should_auto_insert_voice_transcript(
        "a b",
        Duration::from_millis(900),
        VoiceCaptureState::Listening,
        VoicePermissionState::Ready,
    ));
}

#[test]
fn voice_auto_insert_rejects_when_not_listening_or_not_ready() {
    assert!(!PanelState::should_auto_insert_voice_transcript(
        "hello xr",
        Duration::from_secs(10),
        VoiceCaptureState::Idle,
        VoicePermissionState::Ready,
    ));
    assert!(!PanelState::should_auto_insert_voice_transcript(
        "hello xr",
        Duration::from_secs(10),
        VoiceCaptureState::Listening,
        VoicePermissionState::Unavailable,
    ));
}

#[test]
fn normalize_candidate_text_collapses_whitespace_and_removes_terminal_punctuation() {
    assert_eq!(
        PanelState::normalize_candidate_text("  HELLO   WORLD! "),
        "hello world"
    );
    assert_eq!(
        PanelState::normalize_candidate_text("GBoard??   "),
        "gboard"
    );
    assert_eq!(
        PanelState::normalize_candidate_text("  \n\tfoo   \tbar .   "),
        "foo bar"
    );
}

#[test]
fn normalize_candidate_text_handles_empty_and_whitespace_only_input() {
    assert_eq!(PanelState::normalize_candidate_text(""), "");
    assert_eq!(PanelState::normalize_candidate_text("   \n\t.!? "), "");
}

#[test]
fn normalize_voice_transcript_collapses_newlines_and_tabs_to_single_spaces() {
    assert_eq!(
        PanelState::normalize_voice_transcript("  hello \n\t xr   panel  "),
        "hello xr panel"
    );
}

#[test]
fn voice_auto_insert_rejects_empty_or_whitespace_only_transcript() {
    assert!(!PanelState::should_auto_insert_voice_transcript(
        "   \n\t",
        Duration::from_secs(10),
        VoiceCaptureState::Listening,
        VoicePermissionState::Ready,
    ));
}

#[test]
fn voice_auto_insert_accepts_same_transcript_when_stability_reaches_threshold() {
    assert!(PanelState::should_auto_insert_voice_transcript(
        "hello world",
        Duration::from_millis(900),
        VoiceCaptureState::Listening,
        VoicePermissionState::Ready,
    ));
}

#[test]
fn voice_auto_insert_rejects_stability_below_threshold_even_for_long_phrase() {
    assert!(!PanelState::should_auto_insert_voice_transcript(
        "hello world",
        Duration::from_millis(899),
        VoiceCaptureState::Listening,
        VoicePermissionState::Ready,
    ));
}

#[test]
fn voice_auto_insert_rejects_emoji_token_without_stability_or_word_count_signal() {
    assert!(!PanelState::should_auto_insert_voice_transcript(
        "😀",
        Duration::from_millis(900),
        VoiceCaptureState::Listening,
        VoicePermissionState::Ready,
    ));
}

#[test]
fn voice_auto_insert_accepts_two_emoji_words_when_stable() {
    assert!(PanelState::should_auto_insert_voice_transcript(
        "😀 🙂",
        Duration::from_millis(900),
        VoiceCaptureState::Listening,
        VoicePermissionState::Ready,
    ));
}

#[test]
fn commit_feedback_tick_decrements_and_clears_only_when_reaching_zero() {
    let (ticks, clear_feedback) = advance_commit_feedback_state(3);
    assert_eq!(ticks, 2);
    assert!(!clear_feedback);

    let (ticks, clear_feedback) = advance_commit_feedback_state(1);
    assert_eq!(ticks, 0);
    assert!(clear_feedback);

    let (ticks, clear_feedback) = advance_commit_feedback_state(0);
    assert_eq!(ticks, 0);
    assert!(!clear_feedback);
}

#[test]
fn commit_feedback_tick_works_for_large_values_without_overflow() {
    let (ticks, clear_feedback) = advance_commit_feedback_state(u8::MAX);

    assert_eq!(ticks, u8::MAX - 1);
    assert!(!clear_feedback);
}

#[test]
fn commit_feedback_tick_follows_expected_countdown_until_clear() {
    let mut ticks = 3u8;
    let mut clear_count = 0u8;

    for _ in 0..4 {
        let (next_ticks, clear_feedback) = advance_commit_feedback_state(ticks);
        if clear_feedback {
            clear_count += 1;
        }
        ticks = next_ticks;
    }

    assert_eq!(ticks, 0);
    assert_eq!(clear_count, 1);
}

#[test]
fn commit_feedback_tick_stays_cleared_after_zero() {
    let (ticks, clear_feedback) = advance_commit_feedback_state(1);
    assert_eq!(ticks, 0);
    assert!(clear_feedback);

    let (ticks, clear_feedback) = advance_commit_feedback_state(ticks);
    assert_eq!(ticks, 0);
    assert!(!clear_feedback);
}

#[test]
fn periodic_frame_schedule_starts_immediately_then_waits_for_deadline() {
    let now = Instant::now();
    let (should_advance, next) = periodic_frame_schedule(now, None);
    assert!(should_advance);
    assert_eq!(next, now + UI_FRAME_INTERVAL);

    let before_deadline = now + Duration::from_millis(5);
    let (should_advance, scheduled) = periodic_frame_schedule(before_deadline, Some(next));
    assert!(!should_advance);
    assert_eq!(scheduled, next);
}

#[test]
fn scrolling_labels_only_request_a_frame_when_the_visible_character_changes() {
    let start = Instant::now();
    let mut interaction = PanelInteractionState {
        sentence_candidate_scroll_started_at: Some(start),
        ..Default::default()
    };
    let time = |ms| start + Duration::from_millis(ms);
    // Include the initial frame and all wakeups in ten 220 ms intervals.
    let mut requested = Vec::new();
    for ms in 0..2200 {
        let (changed, deadline) = interaction.poll_text_scroll(time(ms));
        if changed {
            requested.push(ms);
        }
        assert_eq!(deadline, Some(time((ms / 220 + 1) * 220)));
    }
    assert_eq!(requested, (0..2200).step_by(220).collect::<Vec<_>>());

    // A delayed wake skips missed characters without drifting or bursting.
    assert_eq!(
        interaction.poll_text_scroll(time(3100)),
        (true, Some(time(3300)))
    );
    assert_eq!(
        interaction.poll_text_scroll(time(3100)),
        (false, Some(time(3300)))
    );
    interaction.sentence_candidate_scroll_started_at = None;
    assert_eq!(interaction.poll_text_scroll(time(3110)), (false, None));
    interaction.handwriting_candidate_scroll_started_at = Some(time(3115));
    assert_eq!(
        interaction.poll_text_scroll(time(3115)),
        (true, Some(time(3335)))
    );
}

#[test]
fn preview_deadlines_preserve_each_window_and_the_earliest_pending_work() {
    let start = Instant::now();
    let time = |ms| start + Duration::from_millis(ms);
    let mut main = PanelInteractionState {
        next_token_candidate_scroll_started_at: Some(start),
        ..Default::default()
    };
    let mut settings = PanelInteractionState {
        settings_option_text_scroll_started_at: Some(time(17)),
        ..Default::default()
    };
    let polls = [
        main.poll_text_scroll(time(17)),
        settings.poll_text_scroll(time(17)),
    ]
    .map(|(_, scroll_deadline)| PanelPollState {
        scroll_deadline,
        ..Default::default()
    });
    assert_eq!(
        panel_wake_deadline(time(17), false, false, &polls),
        Some(time(220))
    );
    assert_eq!(
        panel_wake_deadline(time(17), true, false, &polls),
        Some(time(37))
    );
    assert_eq!(
        panel_wake_deadline(time(210), true, true, &polls),
        Some(time(220))
    );
    assert_eq!(main.poll_text_scroll(time(220)), (true, Some(time(440))));
    assert_eq!(
        settings.poll_text_scroll(time(220)),
        (false, Some(time(237)))
    );
    assert_eq!(
        settings.poll_text_scroll(time(237)),
        (true, Some(time(457)))
    );
}

#[test]
fn periodic_frame_schedule_recovers_from_a_late_wakeup_without_bursting() {
    let now = Instant::now();
    let stale_deadline = now - Duration::from_millis(80);
    let (should_advance, next) = periodic_frame_schedule(now, Some(stale_deadline));

    assert!(should_advance);
    assert_eq!(next, now + UI_FRAME_INTERVAL);
}

#[test]
fn wake_deadline_native_presentation_cannot_delay_an_assistant_receipt() {
    let now = Instant::now();
    assert_eq!(
        panel_wake_deadline(now, true, true, &[]),
        Some(now + Duration::from_millis(20))
    );
}

#[test]
fn wake_deadline_window_polling_cannot_replace_an_earlier_wakeup() {
    let now = Instant::now();
    let translation = PanelPollState {
        translation_pending: true,
        ..Default::default()
    };
    let prediction = PanelPollState {
        prediction_pending: true,
        ..Default::default()
    };
    for states in [
        [translation, PanelPollState::default()],
        [prediction, PanelPollState::default()],
        [translation, prediction],
        [prediction, translation],
    ] {
        assert_eq!(
            panel_wake_deadline(now, true, false, &states),
            Some(now + Duration::from_millis(20))
        );
    }
    assert_eq!(
        panel_wake_deadline(now, false, false, &[prediction, translation]),
        Some(now + Duration::from_millis(30))
    );
    let tooltip = PanelPollState {
        tooltip_deadline: Some(now + Duration::from_millis(5)),
        ..Default::default()
    };
    for state in [translation, prediction] {
        assert_eq!(
            panel_wake_deadline(now, false, false, &[tooltip, state]),
            tooltip.tooltip_deadline
        );
    }
}

#[test]
fn wake_deadline_hidden_panel_keeps_assistant_polling_and_tooltip_precedence() {
    let now = Instant::now();
    // about_to_wait omits a hidden main panel from the state collection. Its
    // assistant worker remains independently pending and still needs polling.
    assert_eq!(
        panel_wake_deadline(now, true, false, &[]),
        Some(now + Duration::from_millis(20))
    );
    for milliseconds in [5, 20, 50] {
        let requested = now + Duration::from_millis(milliseconds);
        assert_eq!(
            panel_wake_deadline(
                now,
                true,
                true,
                &[PanelPollState {
                    tooltip_deadline: Some(requested),
                    ..Default::default()
                }]
            ),
            Some(requested.min(now + Duration::from_millis(20)))
        );
    }
}

#[test]
fn wake_deadline_preserves_individual_poll_intervals_and_idle_wait() {
    let now = Instant::now();
    assert_eq!(panel_wake_deadline(now, false, false, &[]), None);
    let deletion = PanelPollState {
        deletion_deadline: Some(now + Duration::from_millis(3)),
        ..Default::default()
    };
    assert_eq!(
        panel_wake_deadline(now, true, true, &[deletion]),
        deletion.deletion_deadline
    );
    assert_eq!(
        panel_wake_deadline(now, false, true, &[]),
        Some(now + Duration::from_millis(200))
    );
    for (state, milliseconds) in [
        (
            PanelPollState {
                translation_pending: true,
                ..Default::default()
            },
            40,
        ),
        (
            PanelPollState {
                prediction_pending: true,
                ..Default::default()
            },
            30,
        ),
    ] {
        assert_eq!(
            panel_wake_deadline(now, false, false, &[state]),
            Some(now + Duration::from_millis(milliseconds))
        );
    }
}

#[test]
fn streaming_vertex_capacity_only_grows_and_uses_power_of_two_buckets() {
    assert_eq!(next_vertex_buffer_capacity(256, 128), 256);
    assert_eq!(next_vertex_buffer_capacity(256, 256), 256);
    assert_eq!(next_vertex_buffer_capacity(256, 257), 512);
    assert_eq!(next_vertex_buffer_capacity(512, 1_025), 2_048);
}
