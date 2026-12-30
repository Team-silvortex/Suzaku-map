use super::*;
use crate::ime::candidate_mix::PAGE_SIZE;

#[test]
fn expanded_candidates_are_read_only_and_keep_original_page_slots() {
    let mut host = AndroidSession::default();
    host.activate();
    assert!(host.set_language("zh"));
    assert!(host.replace("ni"));
    let first = host.render_page();
    let all = host.render_candidates();
    assert_eq!(&all[..2], &["ni", "0"]);
    assert_eq!(&all[2..2 + PAGE_SIZE], &first[4..]);
    assert_eq!(host.render_page(), first);
    assert!(host.page_candidates(1));
    let second = host.render_page();
    let reopened = host.render_candidates();
    assert_eq!(&reopened[..2], &["ni", "1"]);
    assert_eq!(&reopened[2..], &all[2..]);
    assert_eq!(&all[2 + PAGE_SIZE..], &second[4..]);
    assert_eq!(host.render_page(), second);
    assert_eq!(host.take_last_commit(), None);
    assert!(host.commit_candidate("zh", "ni", 1, 0, &all[2 + PAGE_SIZE]));
    assert_eq!(host.take_last_commit(), Some(all[2 + PAGE_SIZE].clone()));
}

#[test]
fn pinyin_transposition_is_a_second_choice_bound_to_the_original_draft() {
    let mut host = AndroidSession::default();
    host.activate();
    assert!(host.set_language("zh"));
    for (spelling, expected) in [
        ("nihoa", "你好"),
        ("mingtianxiauw", "明天下午"),
        ("xieixe", "谢谢"),
    ] {
        for end in 1..=spelling.len() {
            assert!(host.replace(&spelling[..end]));
        }
        assert_eq!(
            host.render_page(),
            [spelling, "0", "0", "1", spelling, expected]
        );
        assert_eq!(host.input().explicit_selection(), None);
        assert!(host.commit_selected(true));
        assert_eq!(host.take_last_commit().as_deref(), Some(spelling));
        assert!(host.replace(spelling));
        assert!(host.replace(&spelling[..spelling.len() - 1]));
        assert!(!host.commit_candidate("zh", spelling, 0, 1, expected));
        assert_eq!(host.take_last_commit(), None);
        assert!(host.replace(spelling));
        assert!(host.commit_candidate("zh", spelling, 0, 1, expected));
        assert_eq!(host.take_last_commit().as_deref(), Some(expected));
        assert_eq!(host.take_last_commit(), None);
    }
    host.activate_conversion_only();
    assert!(host.replace("nihoa"));
    assert_eq!(&host.render_page()[4..], &["nihoa"]);
    assert!(!host.commit_candidate("zh", "nihoa", 0, 1, "你好"));
}

#[test]
fn conversion_only_uses_complete_readings_and_never_follows_a_choice() {
    let mut host = AndroidSession::default();
    host.activate_conversion_only();
    assert!(host.set_language("zh"));
    assert!(host.replace("ni"));
    let rows = host.render_page();
    assert!(rows[4..].iter().any(|text| text == "你"), "{rows:?}");
    assert!(
        !rows[4..]
            .iter()
            .any(|text| text == "你好" || text == "你们"),
        "{rows:?}"
    );
    assert!(!host.commit_candidate("zh", "ni", 0, 0, "你好"));
    assert!(host.replace("nihao"));
    let rows = host.render_page();
    assert_eq!(rows[4], "你好");
    assert!(rows[4..].iter().any(|text| text == "nihao"));
    assert!(host.commit_candidate("zh", "nihao", 0, 0, "你好"));
    assert_eq!(host.take_last_commit().as_deref(), Some("你好"));
    assert_eq!(host.take_last_commit(), None);
    assert!(host.input().candidates().is_empty());
    assert!(host.set_language("ja"));
    assert!(host.replace("nihongo"));
    let rows = host.render_page();
    for expected in ["日本語", "にほんご", "ニホンゴ", "nihongo"] {
        assert!(rows[4..].iter().any(|text| text == expected), "{rows:?}");
    }
    assert!(host.set_language("en"));
    assert_eq!(&host.render_page()[4..], &["nihongo"]);
    assert!(host.replace("teh"));
    assert_eq!(&host.render_page()[4..], &["teh"]);
    assert!(host.replace("  hello  "));
    assert!(host.commit_selected(true));
    assert_eq!(host.take_last_commit().as_deref(), Some("  hello  "));
}

#[test]
fn restricted_choices_do_not_seed_the_next_reading_or_expand_a_long_draft() {
    for (language, reading, converted, next, predicted) in [
        ("zh", "qingwen", "请问", "xianzai", "现在方便吗？"),
        ("ja", "nihongo", "日本語", "wo", "を勉強しています。"),
    ] {
        let mut host = AndroidSession::default();
        host.activate_conversion_only();
        assert!(host.set_language(language));
        assert!(host.replace(next));
        let fresh = host.render_page();
        assert!(!fresh[4..].iter().any(|text| text == predicted));
        assert!(host.replace(reading));
        host.activate_conversion_only();
        choose(&mut host, converted);
        assert!(host.replace(next));
        assert_eq!(host.render_page(), fresh);

        let long = format!(
            "{} {reading}",
            "あ".repeat(crate::languages::draft::LOCAL_TAIL_CHARS)
        );
        assert!(host.replace(&long));
        assert_eq!(&host.render_page()[4..], &[long.as_str()]);
        assert!(host.commit_selected(true));
        assert_eq!(host.take_last_commit(), Some(long));
    }
}

#[test]
fn conversion_mode_changes_discard_old_pages_spelling_and_unclaimed_output() {
    let mut host = AndroidSession::default();
    host.activate();
    assert!(host.set_language("zh"));
    assert!(host.replace("ni"));
    assert!(host.page_candidates(1));
    host.activate_conversion_only();
    assert!(host.input().spelling().is_empty());
    assert!(!host.commit_candidate("zh", "ni", 1, 0, "你们"));
    assert!(host.replace("ni"));
    assert!(!host.page_candidates(1));
    assert!(host.commit_selected(true));
    host.activate();
    assert_eq!(host.take_last_commit(), None);
    assert!(host.replace("ni"));
    assert!(host.page_candidates(1));
    host.deactivate();
    assert!(!host.replace("nihao"));
}

#[test]
fn only_the_exact_visible_choice_can_prepare_a_commit() {
    let mut host = AndroidSession::default();
    host.activate();
    assert!(host.set_language("zh"));
    assert!(host.replace("ni"));
    assert!(host.page_candidates(1));
    let rendered = host.render_page();
    assert_eq!(host.input().page().text(0), Some("你们"));
    for (language, spelling, page, slot, text) in [
        ("zh-Hans", "ni", 1, 0, "你们"),
        ("en", "ni", 1, 0, "你们"),
        ("zh", "n", 1, 0, "你们"),
        ("zh", "ni", 0, 0, "你们"),
        ("zh", "ni", -1, 0, "你们"),
        ("zh", "ni", 1, -1, "你们"),
        ("zh", "ni", 1, 999, "你们"),
        ("zh", "ni", 1, 0, "1  你们"),
    ] {
        assert!(!host.commit_candidate(language, spelling, page, slot, text));
        assert_eq!(host.render_page(), rendered);
        assert_eq!(host.input().explicit_selection(), None);
        assert_eq!(host.take_last_commit(), None);
    }
    assert!(host.commit_candidate("zh", "ni", 1, 0, "你们"));
    assert!(!host.commit_candidate("zh", "ni", 1, 0, "你们"));
    assert_eq!(host.take_last_commit().as_deref(), Some("你们"));
    assert_eq!(host.take_last_commit(), None);
}

#[test]
fn a_surviving_suggestion_does_not_authorize_an_old_tap() {
    let mut host = AndroidSession::default();
    host.activate();
    assert!(host.replace("hel"));
    let slot = host
        .input()
        .page()
        .candidates
        .iter()
        .position(|row| row.text == "hello")
        .unwrap();
    assert!(host.replace("hell"));
    assert_eq!(host.input().page().text(slot), Some("hello"));
    assert!(!host.commit_candidate("en", "hel", 0, slot as i32, "hello"));
    assert_eq!(host.input().spelling(), "hell");
    assert_eq!(host.take_last_commit(), None);
    assert!(host.commit_candidate("en", "hell", 0, slot as i32, "hello"));
    assert_eq!(host.take_last_commit().as_deref(), Some("hello"));
}

#[test]
fn exact_wire_codes_and_commit_handoff_remain_android_specific() {
    let mut host = AndroidSession::default();
    host.activate();
    assert!(host.replace("hel"));
    assert!(host.commit_selected(true));
    for unsupported in ["EN", "en-US", "zh-Hans", "zh-CN", "ja-JP", ""] {
        assert!(!host.set_language(unsupported));
    }
    assert!(host.set_language("en"));
    assert_eq!(host.take_last_commit().as_deref(), Some("hel"));
    assert!(host.replace("ni"));
    assert!(host.commit_selected(true));
    assert!(host.set_language("zh"));
    assert_eq!(host.take_last_commit(), None);
    assert_eq!(host.input().language_id(), "zh-Hans");
}

fn choose(session: &mut AndroidSession, expected: &str) {
    let slot = (0..session.input().page().candidates.len())
        .find(|&slot| session.input().page().text(slot) == Some(expected))
        .unwrap_or_else(|| panic!("missing {expected} in {:?}", session.render_page()));
    session.select(slot);
    assert!(session.commit_selected(true));
    assert_eq!(session.take_last_commit().as_deref(), Some(expected));
}

#[test]
fn next_spelling_offers_only_the_uncommitted_part_of_the_phrase() {
    for (lang, first, chosen, next, continuation) in [
        ("en", "hel", "hello", "w", "world"),
        ("en", "hlelo", "hello", "w", "world"),
        ("en", "please sen", "please send", "m", "me"),
        ("zh", "qingwen", "请问", "xianzai", "现在方便吗？"),
        ("ja", "nihongo", "日本語", "wo", "を勉強しています。"),
    ] {
        let mut session = AndroidSession::default();
        session.activate();
        assert!(session.set_language(lang));
        assert!(session.replace(first));
        choose(&mut session, chosen);
        for ch in next.chars() {
            assert!(session.replace(&format!("{}{ch}", session.input().spelling())));
        }
        assert_eq!(session.input().spelling(), next);
        assert_eq!(
            session.input().page().text(1),
            Some(continuation),
            "{:?}",
            session.render_page()
        );
        choose(&mut session, continuation);
    }
}

#[test]
fn correcting_a_mistouch_needs_an_explicit_tap() {
    let mut session = AndroidSession::default();
    session.activate();
    for (seed, fixed) in [
        ("Hlelo", "Hello"),
        ("please semd", "please send"),
        ("helllo", "hello"),
    ] {
        assert!(session.replace(seed));
        assert_eq!(session.render_page()[4..], [seed, fixed]);
        session.set_language("zh");
        session.set_language("en");
        assert_eq!(session.render_page()[4..], [seed, fixed]);
        assert!(session.commit_selected(true));
        assert_eq!(session.take_last_commit().as_deref(), Some(seed));
        assert!(session.replace(seed));
        choose(&mut session, fixed);
        session.clear();
    }
}

#[test]
fn adjacent_edits_keep_visible_alternatives_at_the_same_tap_index() {
    let mut session = AndroidSession::default();
    session.activate();
    for seed in ["wo", "wor", "wo", "wor"] {
        assert!(session.replace(seed));
        assert_eq!(session.input().page().text(0), Some(seed));
        assert_eq!(
            session.input().page().text(1),
            Some(if seed == "wo" { "would" } else { "work" })
        );
        assert_eq!(session.input().page().text(3), Some("world"));
        assert_eq!(session.render_page()[7], "world");
    }
    choose(&mut session, "world");
    session.clear();
    assert!(session.replace("wor"));
    assert_eq!(session.input().page().text(2), Some("world"));
}

#[test]
fn continuation_dies_with_the_editor_language_or_abandoned_draft() {
    for (lang, first, chosen, next) in [
        ("en", "hel", "hello", "w"),
        ("zh", "qingwen", "请问", "xianzai"),
        ("ja", "nihongo", "日本語", "wo"),
    ] {
        let mut session = AndroidSession::default();
        session.activate();
        session.set_language(lang);
        session.replace(next);
        let clean = session.render_page();
        for boundary in 0..5 {
            session.clear();
            session.replace(first);
            choose(&mut session, chosen);
            match boundary {
                0 => session.clear(),
                1 => {
                    session.deactivate();
                    session.activate();
                }
                2 => {
                    session.set_language(if lang == "en" { "ja" } else { "en" });
                    session.set_language(lang);
                }
                3 => {
                    session.replace("a");
                    session.replace("");
                }
                _ => {
                    session.replace("z");
                    assert!(session.commit_selected(true));
                    assert_eq!(session.take_last_commit().as_deref(), Some("z"));
                }
            }
            session.replace(next);
            assert_eq!(session.render_page(), clean, "{lang} boundary {boundary}");
        }
    }
}

#[test]
fn offline_words_and_sentences_commit_verbatim_from_the_visible_page() {
    let mut session = AndroidSession::default();
    session.activate();
    assert_eq!(session.input().language_id(), "en");
    for (language, seed, word, sentence) in [
        ("en", "hel", "hello", "hello, how are you?"),
        ("zh", "nihao", "你好", "你好，很高兴认识你。"),
        (
            "ja",
            "sumimasen",
            "すみません",
            "すみません、もう一度お願いします。",
        ),
    ] {
        assert!(session.set_language(language));
        for expected in [word, sentence] {
            for ch in seed.chars() {
                let edited = format!("{}{ch}", session.input().spelling());
                assert!(session.replace(&edited));
                assert_eq!(session.render_payload()[0], edited);
            }
            let rows = session.render_payload();
            assert!(rows.len() <= PAGE_SIZE + 2);
            assert_eq!(rows[0], seed);
            let index = rows[2..]
                .iter()
                .position(|row| row == expected)
                .unwrap_or_else(|| panic!("missing {expected} in {rows:?}"));
            assert_eq!(session.input().page().text(index), Some(expected));
            session.select(index);
            assert_eq!(session.render_payload()[1], index.to_string());
            assert_eq!(session.input().spelling(), seed);
            assert!(session.commit_selected(true));
            assert_eq!(session.take_last_commit().as_deref(), Some(expected));
            assert_eq!(session.take_last_commit(), None);
            assert_eq!(session.render_payload(), ["", "0"]);
        }
    }
}

#[test]
fn implicit_commit_keeps_original_text_and_repeated_backspace_keeps_the_seed() {
    let mut session = AndroidSession::default();
    session.activate();
    for seed in ["hel", "please ", "a  b  ", "🍵"] {
        assert!(session.replace(seed));
        assert!(session.commit_selected(true));
        assert_eq!(session.take_last_commit().as_deref(), Some(seed));
    }
    assert!(session.set_language("zh"));
    for seed in ["nihao", "niha", "nih", "ni", "n", ""] {
        assert!(session.replace(seed));
        assert_eq!(session.input().spelling(), seed);
    }
    assert!(!session.commit_selected(true));
    assert_eq!(session.render_payload(), ["", "0"]);
    assert!(session.replace("nihao"));
    assert_eq!(session.input().page().text(0), Some("你好"));
    assert!(session.commit_selected(true));
    assert_eq!(session.take_last_commit().as_deref(), Some("nihao"));
}

#[test]
fn language_switch_recomputes_the_spelling_and_bounds_selection() {
    let mut session = AndroidSession::default();
    assert!(session.set_language("en"));
    session.activate();
    assert!(session.replace("nihao"));
    let before = session.render_payload();
    assert!(!session.set_language("invalid"));
    assert_eq!(session.render_payload(), before);
    assert!(session.set_language("zh"));
    assert_eq!(session.input().spelling(), "nihao");
    assert_eq!(session.input().page().text(0), Some("你好"));
    assert_eq!(session.input().page().text(PAGE_SIZE), None);
    session.move_selection(isize::MAX);
    assert_eq!(
        session.input().page().selected,
        Some(session.input().page().candidates.len() - 1)
    );
    session.move_selection(isize::MIN);
    assert_eq!(session.input().page().selected, Some(0));
    assert!(session.set_language("en"));
    assert_eq!(session.render_payload(), before);
    assert!(session.commit_selected(true));
    assert_eq!(session.take_last_commit().as_deref(), Some("nihao"));
}

#[test]
fn second_page_chips_commit_their_own_word_or_sentence_in_all_languages() {
    let mut session = AndroidSession::default();
    session.activate();
    for (language, seed, word, sentence) in [
        ("en", "hel", "helping", "help me with this, please."),
        ("zh", "ni", "你们", "你好吗"),
        (
            "ja",
            "su",
            "すみません",
            "すみません、もう一度お願いします。",
        ),
    ] {
        assert!(session.set_language(language));
        for expected in [word, sentence] {
            assert!(session.replace(seed));
            let first = session.render_page();
            assert_eq!(first[..4], [seed, "0", "0", "2"]);
            assert_eq!(first.len(), 4 + PAGE_SIZE);
            assert!(session.page_candidates(1));
            let second = session.render_page();
            assert_eq!(second[..4], [seed, "-1", "1", "2"]);
            assert_eq!(session.render_payload()[2..], second[4..]);
            assert!(
                first[4..].iter().chain(&second[4..]).eq(session
                    .input()
                    .candidates()
                    .iter()
                    .map(|row| &row.text))
            );
            let index = second[4..].iter().position(|row| row == expected).unwrap();
            assert_eq!(session.input().page().text(index), Some(expected));
            session.select(index);
            assert_eq!(session.render_page()[1], index.to_string());
            assert!(session.commit_selected(true));
            assert_eq!(session.take_last_commit().as_deref(), Some(expected));
            assert_eq!(session.render_page(), ["", "-1", "0", "0"]);
        }
    }
}

#[test]
fn page_browsing_never_selects_a_chip_or_wraps_at_the_ends() {
    let mut session = AndroidSession::default();
    assert!(!session.page_candidates(1));
    session.activate();
    assert!(session.set_language("zh"));
    assert!(session.replace("nihao"));
    let original = session.render_page();
    assert!(!session.page_candidates(-1));
    assert!(session.page_candidates(1));
    for delta in [isize::MIN, 0, 1, isize::MAX] {
        assert!(!session.page_candidates(delta));
    }
    let last = session.render_page();
    assert_eq!(last[..4], ["nihao", "-1", "1", "2"]);
    assert!(session.input().page().candidates.len() < PAGE_SIZE);
    assert_eq!(
        session
            .input()
            .page()
            .text(session.input().page().candidates.len()),
        None
    );
    session.select(session.input().page().candidates.len());
    session.select(usize::MAX);
    session.move_selection(0);
    assert_eq!(session.render_page(), last);
    assert!(session.page_candidates(-1));
    assert_eq!(session.render_page(), original);
    assert!(session.page_candidates(1));
    assert!(session.commit_selected(true));
    assert_eq!(session.take_last_commit().as_deref(), Some("nihao"));
}

#[test]
fn repeated_draft_keeps_browsing_without_choosing_or_resuming_an_old_page() {
    let mut session = AndroidSession::default();
    session.activate();
    for (language, seed) in [("en", "hel"), ("zh", "ni"), ("ja", "su")] {
        assert!(session.set_language(language));
        assert!(session.replace(seed));
        assert!(session.page_candidates(1));
        let second_page = session.render_page();
        assert!(session.replace(seed));
        assert_eq!(session.render_page(), second_page);
        assert!(session.commit_selected(true));
        assert_eq!(session.take_last_commit().as_deref(), Some(seed));
        assert!(session.replace(seed));
        assert_eq!(session.render_page()[2], "0");
        session.clear();
    }
}

#[test]
fn page_survives_reactivation_but_resets_on_edits_language_and_editor_changes() {
    let mut session = AndroidSession::default();
    session.activate();
    assert!(session.set_language("zh"));
    assert!(session.replace("ni"));
    assert!(session.page_candidates(1));
    session.activate();
    assert!(session.set_language("zh"));
    assert_eq!(session.input().page().text(0), Some("你们"));
    session.move_selection(1);
    assert_eq!(session.input().page().selected, Some(0));
    assert_eq!(session.input().explicit_selection(), Some("你们"));
    assert!(session.replace("n"));
    assert_eq!(session.render_page(), ["n", "0", "0", "1", "n"]);
    assert!(!session.page_candidates(1));
    assert!(session.replace("ni"));
    assert!(session.page_candidates(1));
    assert!(session.set_language("en"));
    assert_eq!(session.render_page()[2], "0");
    assert!(session.replace("hel"));
    assert!(session.page_candidates(1));
    session.deactivate();
    assert_eq!(session.render_page(), ["", "-1", "0", "0"]);
    assert!(!session.page_candidates(-1));
}

#[test]
fn editor_boundaries_drop_unclaimed_commits_and_ignore_late_edits() {
    let mut session = AndroidSession::default();
    assert!(session.set_language("zh"));
    assert!(!session.replace("nihao"));
    session.activate();
    assert!(session.replace("nihao"));
    session.activate();
    assert_eq!(session.input().spelling(), "nihao");
    session.select(0);
    assert!(session.commit_selected(true));
    session.deactivate();
    assert!(!session.replace("late"));
    session.activate();
    assert_eq!(session.take_last_commit(), None);
    assert_eq!(session.render_payload(), ["", "0"]);
    assert!(!session.commit_selected(true));
    assert!(session.replace("nihao"));
    session.clear();
    assert_eq!(session.render_payload(), ["", "0"]);
    assert_eq!(session.input().language_id(), "zh-Hans");
}
