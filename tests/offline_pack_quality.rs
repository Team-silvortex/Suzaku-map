//! Authored pack examples, not an independent corpus or live-model benchmark.
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[path = "support/offline_pack_sets.rs"]
mod offline_pack_sets;
use suzaku_map::{
    ime::candidate_mix::{CandidateKind, CandidateSource, PAGE_SIZE},
    ime::{CommitOptions, EngineConfig, PredictionStatus, XRTabletImeEngine},
    languages::llm::{
        LlmCompletion, LlmCompletionProvider, LlmCompletionRequest, LlmProviderError,
    },
    lexicon::packs::{self, PackStore},
};

const ENGLISH: &[(&str, &str, &str)] = &[
    (
        "please annotate this para",
        "please annotate this paragraph",
        "please annotate this paragraph before our discussion.",
    ),
    (
        "could you proofread my dra",
        "could you proofread my draft",
        "could you proofread my draft before i submit it?",
    ),
    (
        "please check each cit",
        "please check each citation",
        "please check each citation against the original source.",
    ),
    (
        "can you paraphrase this sen",
        "can you paraphrase this sentence",
        "can you paraphrase this sentence in simpler language?",
    ),
    (
        "let's make some flash",
        "let's make some flashcards",
        "let's make some flashcards for the new vocabulary.",
    ),
    (
        "please follow the rub",
        "please follow the rubric",
        "please follow the rubric when revising your draft.",
    ),
    (
        "please number the foot",
        "please number the footnotes",
        "please number the footnotes in order.",
    ),
    (
        "please upload the completed work",
        "please upload the completed worksheet",
        "please upload the completed worksheet before class.",
    ),
    (
        "please pass me the col",
        "please pass me the colander",
        "please pass me the colander from the cupboard.",
    ),
    (
        "could you chop the oni",
        "could you chop the onions",
        "could you chop the onions while i get the bowl?",
    ),
    (
        "please whisk the eg",
        "please whisk the eggs",
        "please whisk the eggs in a separate bowl.",
    ),
    (
        "we need a larger sauce",
        "we need a larger saucepan",
        "we need a larger saucepan for this recipe.",
    ),
    (
        "let's prepare the mari",
        "let's prepare the marinade",
        "let's prepare the marinade in a separate bowl.",
    ),
    (
        "please knead the dou",
        "please knead the dough",
        "please knead the dough on the floured surface.",
    ),
    (
        "could you grate some che",
        "could you grate some cheese",
        "could you grate some cheese into this bowl?",
    ),
    (
        "could you bring the measuring spo",
        "could you bring the measuring spoons",
        "could you bring the measuring spoons from the drawer?",
    ),
    (
        "could you store our lugg",
        "could you store our luggage",
        "could you store our luggage until this afternoon?",
    ),
    (
        "is there a quieter ro",
        "is there a quieter room",
        "is there a quieter room away from the lift?",
    ),
    (
        "could you replace my keyc",
        "could you replace my keycard",
        "could you replace my keycard at the front desk?",
    ),
    (
        "does the room have a kit",
        "does the room have a kitchenette",
        "does the room have a kitchenette with a fridge?",
    ),
    (
        "where does the airport shutt",
        "where does the airport shuttle",
        "where does the airport shuttle pick up passengers?",
    ),
    (
        "could you send our updated itin",
        "could you send our updated itinerary",
        "could you send our updated itinerary by email?",
    ),
    (
        "can we extend our st",
        "can we extend our stay",
        "can we extend our stay by one night?",
    ),
    (
        "could you check the accessible ent",
        "could you check the accessible entrance",
        "could you check the accessible entrance before we arrive?",
    ),
    (
        "please update the project road",
        "please update the project roadmap",
        "please update the project roadmap before our next meeting.",
    ),
    (
        "could you confirm the task ow",
        "could you confirm the task owner",
        "could you confirm the task owner before we begin?",
    ),
    (
        "let's document the remaining block",
        "let's document the remaining blockers",
        "let's document the remaining blockers in the handover notes.",
    ),
    (
        "please share the meeting min",
        "please share the meeting minutes",
        "please share the meeting minutes with everyone.",
    ),
    (
        "could you review the acceptance crit",
        "could you review the acceptance criteria",
        "could you review the acceptance criteria with the team?",
    ),
    (
        "let's agree on the next mile",
        "let's agree on the next milestone",
        "let's agree on the next milestone before we finish.",
    ),
    (
        "please prepare the handover no",
        "please prepare the handover notes",
        "please prepare the handover notes before you go on leave.",
    ),
    (
        "could you check the latest deliv",
        "could you check the latest deliverable",
        "could you check the latest deliverable against the checklist?",
    ),
];

const CHINESE: &[(&str, &str, &str)] = &[
    ("yue'du'pi'zhu", "阅读批注", "阅读批注请写在页边空白处。"),
    ("xie'zuo'ti'gang", "写作提纲", "写作提纲先列出主要观点。"),
    ("can'kao'wen'xian", "参考文献", "参考文献请放在文章末尾。"),
    ("yin'yong'ge'shi", "引用格式", "引用格式请按课程要求统一。"),
    ("duan'luo'da'yi", "段落大意", "段落大意可以用一句话概括。"),
    (
        "jiao'dui'biao'dian",
        "校对标点",
        "校对标点后再检查引用格式。",
    ),
    ("fu'xi'ka'pian", "复习卡片", "复习卡片可以按主题分类。"),
    (
        "wen'xian'jian'suo",
        "文献检索",
        "文献检索可以先确定关键词。",
    ),
    ("shi'cai'qing'dan", "食材清单", "食材清单先按菜谱整理一下。"),
    ("bei'cai'fen'gong", "备菜分工", "备菜分工我们先商量一下。"),
    ("liang'shao", "量勺", "量勺放在左边的抽屉里。"),
    ("da'dan'qi", "打蛋器", "打蛋器放在第二层抽屉里。"),
    ("rou'mian", "揉面", "揉面之前先准备好操作台。"),
    ("can'he'biao'qian", "餐盒标签", "餐盒标签上写好菜品名称。"),
    ("mei'zhou'cai'dan", "每周菜单", "每周菜单我们一起拟一下。"),
    ("pei'liao'fen'liang", "配料分量", "配料分量请按菜谱核对。"),
    ("xing'li'ji'cun", "行李寄存", "行李寄存可以到下午吗？"),
    (
        "an'jing'fang'jian",
        "安静房间",
        "安静房间可以安排在远离电梯的位置吗？",
    ),
    ("bu'ban'fang'ka", "补办房卡", "补办房卡需要到前台办理吗？"),
    ("ke'fang'she'shi", "客房设施", "客房设施里有小冰箱吗？"),
    ("jie'bo'che", "接驳车", "接驳车在哪里等候？"),
    ("xing'cheng'que'ren", "行程确认", "行程确认后请发我一份。"),
    ("xu'zhu'shen'qing", "续住申请", "续住申请可以延长一晚吗？"),
    (
        "wu'zhang'ai'tong'dao",
        "无障碍通道",
        "无障碍通道的入口在哪里？",
    ),
    (
        "xiang'mu'lu'xian'tu",
        "项目路线图",
        "项目路线图请在下次会议前更新。",
    ),
    (
        "ren'wu'fu'ze'ren",
        "任务负责人",
        "任务负责人能再确认一下吗？",
    ),
    (
        "dai'jie'shi'xiang",
        "待解事项",
        "待解事项先记录到交接文档里。",
    ),
    ("ji'yao'fu'he", "纪要复核", "纪要复核请在发送前完成。"),
    ("yan'shou'qing'dan", "验收清单", "验收清单请在开始前确认。"),
    ("jie'duan'mu'biao", "阶段目标", "阶段目标我们一起核对一下。"),
    (
        "jiao'jie'ji'lu",
        "交接记录",
        "交接记录请注明尚未完成的事项。",
    ),
    (
        "jiao'fu'cheng'guo",
        "交付成果",
        "交付成果请按清单逐项检查。",
    ),
];

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn engine(language: &str) -> XRTabletImeEngine {
    let mut engine = XRTabletImeEngine::new(EngineConfig {
        default_language: language.into(),
        ..Default::default()
    });
    engine.enable_ibus_candidate_mix();
    engine
}

fn has(ime: &XRTabletImeEngine, text: &str, kind: CandidateKind) {
    assert!(
        ime.candidates().iter().take(PAGE_SIZE).any(|candidate| {
            candidate.text == text
                && candidate.kind == kind
                && candidate.source == CandidateSource::Local
        }),
        "missing {text:?} ({kind:?}) on page one: {:?}",
        ime.candidates()
    );
}

fn check(ime: &XRTabletImeEngine, seed: &str, word: &str, sentence: &str) {
    assert!(ime.candidates().len() <= 12);
    assert!(
        ime.candidates()
            .iter()
            .any(|candidate| candidate.text == seed)
    );
    assert!(
        ime.candidates()
            .iter()
            .all(|candidate| candidate.source == CandidateSource::Local)
    );
    assert!(ime.snapshot().committed_text.is_empty());
    has(ime, word, CandidateKind::Word);
    has(ime, sentence, CandidateKind::Sentence);
}

fn commit(ime: &mut XRTabletImeEngine, expected: &str) {
    let index = ime
        .candidates()
        .iter()
        .position(|c| c.text == expected)
        .unwrap();
    ime.select_candidate(index);
    let result = ime.commit(CommitOptions { force: true });
    assert!(result.ok);
    assert_eq!(result.text.as_deref(), Some(expected));
}

#[derive(Clone, Debug, Default)]
struct FailureObservation {
    calls: usize,
    returned_at: Option<Instant>,
}

fn returned_once_by(observation: &FailureObservation, deadline: Instant) -> bool {
    observation.calls == 1 && observation.returned_at.is_some_and(|time| time <= deadline)
}

// Keep the original waiting budget and polling cadence. The last nonblocking
// drain observes a result that can become ready during the final pause; it does
// not establish when the worker published that result to its mailbox.
fn wait_for_prediction_until<T>(
    prediction: &mut T,
    deadline: Instant,
    pending: impl Fn(&T) -> bool,
    mut poll: impl FnMut(&mut T),
    mut now: impl FnMut() -> Instant,
    mut pause: impl FnMut(Duration),
) {
    while pending(prediction) && now() < deadline {
        poll(prediction);
        pause(Duration::from_millis(2));
    }
    poll(prediction);
}

struct UnavailableProvider {
    error: LlmProviderError,
    observation: Arc<Mutex<FailureObservation>>,
}
impl LlmCompletionProvider for UnavailableProvider {
    fn provider_id(&self) -> &str {
        "pack-quality-synthetic-error"
    }
    fn generate(&self, _: &LlmCompletionRequest) -> Vec<LlmCompletion> {
        Vec::new()
    }
    fn generate_checked(
        &self,
        _: &LlmCompletionRequest,
    ) -> Result<Vec<LlmCompletion>, LlmProviderError> {
        let error = self.error.clone();
        let mut observation = self.observation.lock().unwrap();
        observation.calls += 1;
        // This is a provider-return observation, not a mailbox-publication time.
        observation.returned_at = Some(Instant::now());
        Err(error)
    }
}

#[cfg(test)]
mod prediction_wait_tests {
    use super::{FailureObservation, returned_once_by, wait_for_prediction_until};
    use std::{
        cell::Cell,
        time::{Duration, Instant},
    };

    struct FakePrediction {
        pending: bool,
        polls: usize,
        unavailable: bool,
    }

    fn at_deadline(complete: bool, late: bool) -> (FakePrediction, FailureObservation, Instant) {
        let start = Instant::now();
        let deadline = start + Duration::from_secs(2);
        let clock = Cell::new(start);
        let ready = Cell::new(false);
        let pauses = Cell::new(0);
        let mut observation = FailureObservation::default();
        let mut prediction = FakePrediction {
            pending: true,
            polls: 0,
            unavailable: false,
        };
        wait_for_prediction_until(
            &mut prediction,
            deadline,
            |state| state.pending,
            |state| {
                state.polls += 1;
                if ready.get() {
                    state.pending = false;
                    state.unavailable = true;
                }
            },
            || clock.get(),
            |duration| {
                assert_eq!(duration, Duration::from_millis(2));
                pauses.set(pauses.get() + 1);
                assert_eq!(
                    pauses.get(),
                    1,
                    "the helper must not wait again after the deadline"
                );
                // Model scheduler delay with a fake clock, without sleeping.
                let return_time = deadline
                    + if late {
                        Duration::from_nanos(1)
                    } else {
                        Duration::ZERO
                    };
                clock.set(return_time);
                if complete {
                    observation.calls = 1;
                    observation.returned_at = Some(return_time);
                    ready.set(true);
                }
            },
        );
        assert_eq!(
            clock.get(),
            deadline
                + if late {
                    Duration::from_nanos(1)
                } else {
                    Duration::ZERO
                }
        );
        assert_eq!(pauses.get(), 1);
        (prediction, observation, deadline)
    }

    #[test]
    fn final_pause_ready_result_is_drained_without_another_wait() {
        let (prediction, observation, deadline) = at_deadline(true, false);
        assert!(!prediction.pending);
        assert!(prediction.unavailable);
        assert_eq!(prediction.polls, 2);
        assert!(returned_once_by(&observation, deadline));
    }

    #[test]
    fn an_unready_provider_still_fails_the_completion_boundary() {
        let (prediction, observation, deadline) = at_deadline(false, false);
        assert!(prediction.pending);
        assert!(!prediction.unavailable);
        assert!(!returned_once_by(&observation, deadline));
    }

    #[test]
    fn a_late_provider_return_is_rejected_even_if_the_final_drain_observes_it() {
        let (prediction, observation, deadline) = at_deadline(true, true);
        assert!(!prediction.pending);
        assert!(prediction.unavailable);
        assert_eq!(prediction.polls, 2);
        assert_eq!(observation.calls, 1);
        assert!(!returned_once_by(&observation, deadline));
        assert!(!(prediction.unavailable && returned_once_by(&observation, deadline)));
    }
}

fn touch_corrections_follow_the_merged_catalog() {
    use suzaku_map::{ime::offline::OfflineSession, languages::BuiltinLanguage};

    let mut input = OfflineSession::for_touch_keyboard(BuiltinLanguage::ChineseSimplified);
    for (spelling, second) in [
        ("xingkongguanec", Some("星空观测")), // Added by the outdoors pack.
        ("acnkaowenxian", Some("参考文献")),  // Shared with the study pack.
        ("yuecuh", None),                     // Outdoors adds 月出 alongside the built-in 月初.
    ] {
        input.clear();
        input.replace(spelling);
        assert_eq!(input.page().text(0), Some(spelling));
        assert_eq!(input.page().text(1), second, "{spelling}");
        assert_eq!(input.explicit_selection(), None);
    }
}

#[test]
fn recommended_collections_keep_word_sentence_and_fallback_workflows() {
    const CHILD: &str = "SUZAKU_PACK_QUALITY_COHORT";
    let mode = match std::env::var(CHILD) {
        Ok(mode) => mode,
        Err(_) => {
            // Each batch executes the entire original assertion body in a fresh
            // process: immutable catalog initialization cannot leak across batches.
            for cohort in [
                "historical-sixteen",
                "with-internet",
                "with-japanese-internet",
                "with-japanese-shopping",
                "with-japanese-travel",
                "with-japanese-work",
                "with-japanese-study",
                "with-japanese-cooking",
                "with-japanese-outdoors",
            ] {
                let output = Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "recommended_collections_keep_word_sentence_and_fallback_workflows",
                        "--nocapture",
                        "--test-threads=1",
                    ])
                    .env(CHILD, cohort)
                    .env_remove("SUZAKU_LEXICON_DIR")
                    .env_remove("DISPLAY")
                    .env_remove("WAYLAND_DISPLAY")
                    .env_remove("DBUS_SESSION_BUS_ADDRESS")
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{cohort}:\n{}\n{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            return;
        }
    };
    // One test/process owns the immutable catalog. Never initialize it from the
    // user's registry or set process-wide environment variables in a test.
    let path = std::env::temp_dir().join(format!("suzaku-pack-quality-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    // Only claim cleanup ownership after exclusive directory creation succeeds.
    let fixture = Fixture(path);
    let store = PackStore::new(fixture.0.join("packs")).unwrap();
    let collections = match mode.as_str() {
        "historical-sixteen" => offline_pack_sets::historical_sixteen(),
        "with-internet" => offline_pack_sets::with_internet(),
        "with-japanese-internet" => offline_pack_sets::with_japanese_internet(),
        "with-japanese-shopping" => {
            offline_pack_sets::with_japanese_theme("org.suzaku.ja.shopping")
        }
        "with-japanese-travel" => offline_pack_sets::with_japanese_theme("org.suzaku.ja.travel"),
        "with-japanese-work" => offline_pack_sets::with_japanese_theme("org.suzaku.ja.work"),
        "with-japanese-study" => offline_pack_sets::with_japanese_theme("org.suzaku.ja.study"),
        "with-japanese-cooking" => offline_pack_sets::with_japanese_theme("org.suzaku.ja.cooking"),
        "with-japanese-outdoors" => {
            offline_pack_sets::with_japanese_theme("org.suzaku.ja.outdoors")
        }
        _ => panic!("unknown compatibility cohort {mode}"),
    };
    for collection in &collections {
        store.install(collection.clone(), false).unwrap();
    }
    let report = packs::initialize(&store).unwrap();
    assert_eq!(report.loaded.len(), 16);
    assert!(report.errors.is_empty(), "{report:?}");
    if mode == "historical-sixteen" {
        touch_corrections_follow_the_merged_catalog();
    }

    // Two reference/classifier readings, unchanged cohorts, limits and old cases.
    for (reading, word, seed, sentence) in [
        ("zhe", "这", "wo yong zhe", "我用这"),
        ("ben", "本", "zhe ben shu gei ni", "这本书给你"),
    ] {
        let mut ime = engine("zh-Hans");
        ime.seed(reading);
        has(&ime, word, CandidateKind::Word);
        assert_eq!(ime.candidates()[0].text, word);
        assert!(ime.candidates().iter().any(|c| c.text == reading));
        commit(&mut ime, word);
        let mut ime = engine("zh-Hans");
        ime.seed(seed);
        has(&ime, sentence, CandidateKind::Sentence);
        assert!(ime.candidates().len() <= 12);
        assert!(ime.candidates().iter().any(|c| c.text == seed));
        assert!(
            ime.candidates()
                .iter()
                .all(|c| c.source == CandidateSource::Local)
        );
        commit(&mut ime, sentence);
    }

    // Two independent arrival/home readings, within the unchanged cohorts and
    // quotas. These combined spans are decoded, not authored sentence entries.
    for (reading, word, seed, sentence) in [
        ("dao", "到", "wo zhao dao shu le", "我找到书了"),
        ("jia", "家", "wo de jia", "我的家"),
    ] {
        let mut ime = engine("zh-Hans");
        ime.seed(reading);
        has(&ime, word, CandidateKind::Word);
        assert_eq!(ime.candidates()[0].text, word);
        assert!(ime.candidates().iter().any(|c| c.text == reading));
        commit(&mut ime, word);
        let mut ime = engine("zh-Hans");
        ime.seed(seed);
        has(&ime, sentence, CandidateKind::Sentence);
        assert!(ime.candidates().len() <= 12);
        assert!(ime.candidates().iter().any(|c| c.text == seed));
        assert!(
            ime.candidates()
                .iter()
                .all(|c| c.source == CandidateSource::Local)
        );
        commit(&mut ime, sentence);
    }

    // Result/return/find mappings reuse the same cohorts and quotas. 过 is an
    // additional homophone, never a semantic replacement of the original 国.
    for (reading, word, seed, sentence) in [
        ("guo", "过", "wo yong guo", "我用过"),
        ("wan", "完", "wo yong wan", "我用完"),
        ("hui", "回", "wo hui qu", "我回去"),
        ("zhao", "找", "wo zhao shu", "我找书"),
    ] {
        let mut ime = engine("zh-Hans");
        ime.seed(reading);
        has(&ime, word, CandidateKind::Word);
        assert_eq!(
            ime.candidates()[0].text,
            if reading == "guo" { "国" } else { word }
        );
        assert!(ime.candidates().iter().any(|c| c.text == reading));
        commit(&mut ime, word);
        let mut ime = engine("zh-Hans");
        ime.seed(seed);
        assert!(
            ime.candidates()
                .iter()
                .any(|c| c.text == sentence && c.kind == CandidateKind::Sentence)
        );
        assert!(ime.candidates().len() <= 12);
        assert!(ime.candidates().iter().any(|c| c.text == seed));
        assert!(
            ime.candidates()
                .iter()
                .all(|c| c.source == CandidateSource::Local)
        );
        commit(&mut ime, sentence);
    }

    // New action characters share the original cohorts and quotas. Combined
    // spans are Sentence conversions, not additional authored phrase records.
    for (reading, word, seed, sentence) in [
        ("na", "拿", "wo na shu", "我拿书"),
        ("fang", "放", "wo fang shu", "我放书"),
        ("dai", "带", "wo dai shu", "我带书"),
        ("yong", "用", "wo yong shu", "我用书"),
    ] {
        let mut ime = engine("zh-Hans");
        ime.seed(reading);
        has(&ime, word, CandidateKind::Word);
        assert_eq!(ime.candidates()[0].text, word);
        assert!(ime.candidates().iter().any(|c| c.text == reading));
        commit(&mut ime, word);
        let mut ime = engine("zh-Hans");
        ime.seed(seed);
        has(&ime, sentence, CandidateKind::Sentence);
        assert!(ime.candidates().len() <= 12);
        assert!(ime.candidates().iter().any(|c| c.text == seed));
        assert!(
            ime.candidates()
                .iter()
                .all(|c| c.source == CandidateSource::Local)
        );
        commit(&mut ime, sentence);
    }

    // Giving/book words extend the same nine 16-pack cohorts. These complete
    // spans are decoded, not new authored sentence records or larger quotas.
    for (reading, character, combined, converted) in [
        ("gei", "给", "gei ni", "给你"),
        ("shu", "书", "wo gei ni shu", "我给你书"),
    ] {
        let mut ime = engine("zh-Hans");
        ime.seed(reading);
        has(&ime, character, CandidateKind::Word);
        assert_eq!(ime.candidates()[0].text, character);
        assert!(ime.candidates().iter().any(|c| c.text == reading));
        commit(&mut ime, character);
        let mut ime = engine("zh-Hans");
        ime.seed(combined);
        has(&ime, converted, CandidateKind::Sentence);
        assert!(ime.candidates().len() <= 12);
        assert!(ime.candidates().iter().any(|c| c.text == combined));
        assert!(
            ime.candidates()
                .iter()
                .all(|c| c.source == CandidateSource::Local)
        );
        commit(&mut ime, converted);
    }

    // Two exact character readings and freely decoded spans, not new authored
    // sentences. Keep all original compatibility cases and quotas below intact.
    for (reading, character, combined, converted) in [
        ("jie", "借", "jie huan", "借还"),
        ("huan", "还", "wo huan ni", "我还你"),
    ] {
        let mut ime = engine("zh-Hans");
        ime.seed(reading);
        has(&ime, character, CandidateKind::Word);
        assert_eq!(ime.candidates()[0].text, character);
        assert!(ime.candidates().iter().any(|c| c.text == reading));
        commit(&mut ime, character);
        let mut ime = engine("zh-Hans");
        ime.seed(combined);
        has(&ime, converted, CandidateKind::Sentence);
        assert!(ime.candidates().len() <= 12);
        assert!(ime.candidates().iter().any(|c| c.text == combined));
        assert!(
            ime.candidates()
                .iter()
                .all(|c| c.source == CandidateSource::Local)
        );
        commit(&mut ime, converted);
    }

    // New built-in daily expressions must coexist with the old cooking pack,
    // including its longer context. Do not change a shipped pack to make a new
    // built-in key collision disappear; these expectations are independent.
    for (language, seed, word, sentence) in [
        (
            "en",
            "may i use your noteb",
            "may i use your notebook",
            "may i use your notebook to take a few notes?",
        ),
        (
            "en",
            "can you keep this saf",
            "can you keep this safe",
            "can you keep this safe while i'm away?",
        ),
        (
            "zh-Hans",
            "zhe ge neng jie wo liang tian m",
            "这个能借我两天吗",
            "这个能借我两天吗？周末我就还给你。",
        ),
        (
            "zh-Hans",
            "wo ming tian dai lai huan n",
            "我明天带来还你",
            "我明天带来还你，谢谢你借给我用。",
        ),
        (
            "ja",
            "henkyakukigen",
            "返却期限",
            "返却期限を教えてもらえますか。",
        ),
        (
            "ja",
            "azukesaki",
            "預け先",
            "預け先を決めてから出かけます。",
        ),
        (
            "en",
            "i found your wall",
            "i found your wallet",
            "i found your wallet under the chair.",
        ),
        (
            "en",
            "could you bring back my umbr",
            "could you bring back my umbrella",
            "could you bring back my umbrella when you visit?",
        ),
        (
            "zh-Hans",
            "yao shi wang zai jia li l",
            "钥匙忘在家里了",
            "钥匙忘在家里了，我得回去拿一趟。",
        ),
        (
            "zh-Hans",
            "wo wan dian guo qu n",
            "我晚点过去拿",
            "我晚点过去拿，你先替我收好。",
        ),
        ("ja", "mochinushi", "持ち主", "持ち主を探しています。"),
        ("ja", "hokanbasho", "保管場所", "保管場所を確認してきます。"),
        (
            "en",
            "please check the file nam",
            "please check the file name",
            "please check the file name before sending it.",
        ),
        (
            "en",
            "could you add your not",
            "could you add your notes",
            "could you add your notes to the shared document?",
        ),
        (
            "zh-Hans",
            "zhao pian fa yuan tu b",
            "照片发原图吧",
            "照片发原图吧，我想看清楚细节。",
        ),
        (
            "zh-Hans",
            "fu jian wo chong xin fa l",
            "附件我重新发了",
            "附件我重新发了，你看看能不能打开。",
        ),
        (
            "ja",
            "kakuchoushi",
            "拡張子",
            "拡張子を含めたファイル名を教えてください。",
        ),
        (
            "ja",
            "akusesuken",
            "アクセス権",
            "アクセス権を確認してもらえますか。",
        ),
        ("ja", "soujiki", "掃除機", "掃除機をかけてから出かけます。"),
        ("ja", "bunbetsu", "分別", "分別の方法を確認します。"),
        ("ja", "kanki", "換気", "換気のために窓を開けます。"),
        (
            "ja",
            "tenkiyohou",
            "天気予報",
            "天気予報を見てから出かけます。",
        ),
        ("ja", "kion", "気温", "気温を確認して上着を選びます。"),
        (
            "ja",
            "oritatamigasa",
            "折り畳み傘",
            "折り畳み傘を鞄に入れました。",
        ),
        (
            "ja",
            "raikyaku",
            "来客",
            "来客の予定があるので、少し早く帰ります。",
        ),
        ("ja", "madoguchi", "窓口", "窓口はどこにありますか。"),
        ("ja", "saihaitatsu", "再配達", "再配達をお願いしたいです。"),
        (
            "en",
            "my phone battery is lo",
            "my phone battery is low",
            "my phone battery is low, so i need to charge it.",
        ),
        (
            "en",
            "can i borrow a charg",
            "can i borrow a charger",
            "can i borrow a charger for my phone?",
        ),
        (
            "zh-Hans",
            "shou ji kuai mei dian l",
            "手机快没电了",
            "手机快没电了，我晚点再回复你。",
        ),
        (
            "zh-Hans",
            "er ji lian shang l",
            "耳机连上了",
            "耳机连上了手机，现在听得很清楚。",
        ),
        (
            "ja",
            "juudenki",
            "充電器",
            "充電器を少し借りてもいいですか。",
        ),
        ("ja", "zanryou", "残量", "残量を確認してから出かけます。"),
        (
            "ja",
            "sentakumono",
            "洗濯物",
            "洗濯物を取り込んでおきます。",
        ),
        ("ja", "heyaboshi", "部屋干し", "部屋干しにしておきます。"),
        (
            "zh-Hans",
            "yi fu hai mei ga",
            "衣服还没干",
            "衣服还没干，今天先穿别的吧。",
        ),
        (
            "zh-Hans",
            "bang wo liang yi xi",
            "帮我晾一下",
            "帮我晾一下衬衫，我去收袜子。",
        ),
        (
            "en",
            "are these towels cle",
            "are these towels clean",
            "are these towels clean enough to use?",
        ),
        (
            "en",
            "i'll bring the laundry ins",
            "i'll bring the laundry inside",
            "i'll bring the laundry inside before the rain starts.",
        ),
        ("ja", "mizumore", "水漏れ", "水漏れを見てもらえますか。"),
        ("ja", "tenken", "点検", "点検に来てもらえますか。"),
        (
            "en",
            "the window won't op",
            "the window won't open",
            "the window won't open properly.",
        ),
        (
            "en",
            "can we arrange a vis",
            "can we arrange a visit",
            "can we arrange a visit for tomorrow morning?",
        ),
        (
            "zh-Hans",
            "chuang hu guan bu shan",
            "窗户关不上",
            "窗户关不上，想约师傅过来看看。",
        ),
        (
            "zh-Hans",
            "ma fan jian cha yi xi",
            "麻烦检查一下",
            "麻烦检查一下门锁，最近不太好开。",
        ),
        (
            "zh-Hans",
            "kuai di dao l",
            "快递到了",
            "快递到了，方便帮我拿一下吗？",
        ),
        (
            "zh-Hans",
            "wo xia lou q",
            "我下楼取",
            "我下楼取快递，马上就回来。",
        ),
        (
            "en",
            "please leave the package ins",
            "please leave the package inside",
            "please leave the package inside by the door.",
        ),
        (
            "en",
            "i'll collect the parcel tod",
            "i'll collect the parcel today",
            "i'll collect the parcel today after work.",
        ),
        (
            "en",
            "could you open the doo",
            "could you open the door",
            "could you open the door, please?",
        ),
        (
            "en",
            "i'll bring you a dri",
            "i'll bring you a drink",
            "i'll bring you a drink in a moment.",
        ),
        (
            "zh-Hans",
            "jin lai zuo b",
            "进来坐吧",
            "进来坐吧，外面有点冷。",
        ),
        (
            "zh-Hans",
            "wo gei ni dao shui",
            "我给你倒水",
            "我给你倒水，你先坐一会儿。",
        ),
        ("ja", "torizara", "取り皿", "取り皿をもう一枚お願いします。"),
        ("ja", "misoshiru", "味噌汁", "味噌汁を先にいただきます。"),
        (
            "en",
            "could you pass the ri",
            "could you pass the rice",
            "could you pass the rice, please?",
        ),
        (
            "en",
            "i'll set the ta",
            "i'll set the table",
            "i'll set the table while you finish cooking.",
        ),
        ("zh-Hans", "fan hao le", "饭好了", "饭好了，过来一起吃吧。"),
        (
            "zh-Hans",
            "sheng xia de da ba",
            "剩下的打包",
            "剩下的打包带走，麻烦给我一个袋子。",
        ),
        (
            "en",
            "i can wash the di",
            "i can wash the dishes",
            "i can wash the dishes after dinner.",
        ),
        (
            "en",
            "please wipe the ta",
            "please wipe the table",
            "please wipe the table before we eat.",
        ),
        (
            "zh-Hans",
            "wo lai xi wan",
            "我来洗碗",
            "我来洗碗，你把桌子擦一下。",
        ),
        (
            "zh-Hans",
            "la ji dai man l",
            "垃圾袋满了",
            "垃圾袋满了，换一个新的吧。",
        ),
        (
            "en",
            "can you hear me cl",
            "can you hear me clearly",
            "can you hear me clearly?",
        ),
        (
            "en",
            "please send me your nu",
            "please send me your number",
            "please send me your number.",
        ),
        (
            "zh-Hans",
            "ni neng ting qing ma",
            "你能听清吗",
            "你能听清吗？我把声音调大一点。",
        ),
        (
            "zh-Hans",
            "huan ge wang luo shi shi",
            "换个网络试试",
            "换个网络试试，看看能不能连上。",
        ),
        ("ja", "tsuuwa", "通話", "通話は今できますか。"),
        ("ja", "setsuzoku", "接続", "接続を確認してから送ります。"),
        (
            "en",
            "which platform should we us",
            "which platform should we use",
            "which platform should we use?",
        ),
        (
            "en",
            "can i buy my ticket on",
            "can i buy my ticket online",
            "can i buy my ticket online?",
        ),
        (
            "zh-Hans",
            "yao huan cheng ma",
            "要换乘吗",
            "要换乘吗？我想先确认路线。",
        ),
        (
            "zh-Hans",
            "che piao zen me mai",
            "车票怎么买",
            "车票怎么买比较方便？能在手机上买吗？",
        ),
        ("ja", "densha", "電車", "電車は何時に出発しますか。"),
        ("ja", "joushaken", "乗車券", "乗車券はどこで買えますか。"),
        (
            "en",
            "does this price include ta",
            "does this price include tax",
            "does this price include tax?",
        ),
        (
            "en",
            "can i pay with my ca",
            "can i pay with my card",
            "can i pay with my card?",
        ),
        (
            "zh-Hans",
            "hai neng pian yi yi dian ma",
            "还能便宜一点吗",
            "还能便宜一点吗？可以的话我就买这一件。",
        ),
        (
            "zh-Hans",
            "ke yi sao ma ma",
            "可以扫码吗",
            "可以扫码吗？我现在付款。",
        ),
        ("ja", "nedan", "値段", "値段を教えてください。"),
        ("ja", "shiharai", "支払い", "支払いはカードでできますか。"),
        (
            "en",
            "can we move this to to",
            "can we move this to tomorrow",
            "can we move this to tomorrow morning?",
        ),
        (
            "en",
            "please give me another mi",
            "please give me another minute",
            "please give me another minute to get ready.",
        ),
        (
            "zh-Hans",
            "nenggaidaomingtianma",
            "能改到明天吗",
            "能改到明天吗？今天有点赶。",
        ),
        (
            "zh-Hans",
            "daoshihoutixingwo",
            "到时候提醒我",
            "到时候提醒我带伞，免得又忘了。",
        ),
        ("ja", "gozen", "午前", "午前の予定を確認しましょう。"),
        ("ja", "kon'ya", "今夜", "今夜の待ち合わせは何時ですか。"),
        (
            "en",
            "can we walk across the st",
            "can we walk across the street",
            "can we walk across the street here?",
        ),
        (
            "en",
            "i'll wait on the corne",
            "i'll wait on the corner",
            "i'll wait on the corner by the cafe.",
        ),
        (
            "zh-Hans",
            "wo zai lou xia",
            "我在楼下",
            "我在楼下入口等你。",
        ),
        (
            "zh-Hans",
            "zou guo tou le",
            "走过头了",
            "走过头了，我们回刚才的路口看看。",
        ),
        ("ja", "chizu", "地図", "地図を見ながら一緒に行きましょう。"),
        (
            "ja",
            "menomae",
            "目の前",
            "目の前にある入口で待っています。",
        ),
        (
            "en",
            "I’d rather st",
            "I’d rather stay",
            "I’d rather stay here.",
        ),
        (
            "en",
            "  i  prefer  the  se",
            "  i  prefer  the  second",
            "  i  prefer  the  second one.",
        ),
        (
            "zh-Hans",
            "WO GENG XI HUAN",
            "我更喜欢",
            "我更喜欢这个，简单又方便。",
        ),
        (
            "zh-Hans",
            "ru guo bu fang bia",
            "如果不方便",
            "如果不方便，我们就换个时间。",
        ),
        (
            "zh-Hans",
            "我更喜欢zhe ge",
            // Preserve the old longer Word alongside the new Sentence route.
            "我更喜欢这个词",
            "我更喜欢这个，简单又方便。",
        ),
        ("ja", "KONOMI", "好み", "好みに合わせて選んでください。"),
        ("ja", "jouke", "条件", "条件が合えば、こちらを選びます。"),
        ("ja", "ひかく", "比較", "比較してから決めたいです。"),
        ("ja", "yo  san", "予算", "予算に合わせて選びましょう。"),
        ("ja", "nihong ", "日本語", "日本語を勉強しています。"),
        ("ja", "JYUNB\t", "準備", "準備ができたら連絡します。"),
        (
            "ja",
            "jouk\u{a0}",
            "条件",
            "条件が合えば、こちらを選びます。",
        ),
        ("ja", "同じkanji", "同じ感じ", "同じ漢字"),
        (
            "en",
            "could you bring the cu",
            "could you bring the cups",
            "could you bring the cups?",
        ),
        (
            "en",
            "could you bring the measuring spo",
            "could you bring the measuring spoons",
            "could you bring the measuring spoons from the drawer?",
        ),
        (
            "en",
            "could you pass me the sa",
            "could you pass me the salt",
            "could you pass me the salt?",
        ),
        (
            "en",
            "please pass me the col",
            "please pass me the colander",
            "please pass me the colander from the cupboard.",
        ),
        (
            "zh-Hans",
            "fang hui yuan chu",
            "放回原处",
            "放回原处之前，记得擦干净。",
        ),
        (
            "zh-Hans",
            "gou'bu'gou",
            "够不够",
            "够不够，不够我再拿一点。",
        ),
        ("ja", "yotei", "予定", "予定が決まったら連絡します。"),
        ("ja", "JYUNBI", "準備", "準備ができたら連絡します。"),
        ("ja", "kaisatsu", "改札", "改札はどこですか。"),
    ] {
        for chosen in [word, sentence] {
            let mut ime = engine(language);
            ime.seed(seed);
            check(&ime, seed, word, sentence);
            commit(&mut ime, chosen);
            assert_eq!(ime.snapshot().committed_text, chosen);
            assert!(ime.undo().unwrap().committed_text.is_empty());
        }
    }

    // Sentence progress uses the active data catalog, not a built-in-only
    // trigger table. These rail/daily expectations stay fixed while all 16 packs
    // are enabled; a word followed by a particle is not mislabeled as a word here.
    for (seed, sentence) in [
        ("好みni", "好みに合わせて選んでください。"),
        ("条件ga", "条件が合えば、こちらを選びます。"),
        ("準備gadeki", "準備ができたら連絡します。"),
        ("JYUNBI GADEKI", "準備ができたら連絡します。"),
        ("kaisatsuha", "改札はどこですか。"),
        ("改札は", "改札はどこですか。"),
        ("かいさつは", "改札はどこですか。"),
        ("kippuwo", "切符を買いたいです。"),
        ("切符を", "切符を買いたいです。"),
        ("きっぷを", "切符を買いたいです。"),
        ("shuudennha", "終電は何時ですか。"),
        ("shuudenha", "終電は何時ですか。"),
        ("終電は", "終電は何時ですか。"),
        ("しゅうでんは", "終電は何時ですか。"),
    ] {
        for chosen in [sentence, seed] {
            let mut ime = engine("ja");
            ime.seed(seed);
            assert_eq!(ime.prediction_status(), PredictionStatus::Disabled);
            assert_eq!(ime.snapshot().seed_text, seed);
            assert!(ime.snapshot().committed_text.is_empty());
            assert!(ime.candidates().len() <= 12);
            assert!(
                ime.candidates()
                    .iter()
                    .all(|candidate| candidate.source == CandidateSource::Local)
            );
            assert_eq!(
                ime.candidates().len(),
                ime.candidates()
                    .iter()
                    .map(|candidate| &candidate.text)
                    .collect::<std::collections::HashSet<_>>()
                    .len()
            );
            assert!(ime.candidates().iter().any(|candidate| {
                candidate.text == seed && candidate.kind == CandidateKind::Literal
            }));
            has(&ime, sentence, CandidateKind::Sentence);
            commit(&mut ime, chosen);
            assert_eq!(ime.snapshot().committed_text, chosen);
            assert!(ime.candidates().is_empty());
            let repeated = ime.commit(CommitOptions { force: true });
            assert!(!repeated.ok);
            assert!(repeated.text.is_none());
            assert_eq!(ime.snapshot().committed_text, chosen);
            assert!(ime.undo().unwrap().committed_text.is_empty());
            assert!(ime.undo().is_none());
        }
    }

    // Every authored form is usable, not just the examples advertised below.
    for collection in collections.iter().filter(|pack| {
        pack.manifest.topics.iter().any(|topic| {
            matches!(
                topic.as_str(),
                "study" | "cooking" | "lodging" | "collaboration"
            )
        })
    }) {
        for layer in collection.lexicon.word_layers() {
            for word in &layer.words {
                assert!(
                    suzaku_map::languages::english::is_known_english_word(word),
                    "{word}"
                );
            }
        }
        for entry in collection.lexicon.readings() {
            // Themes span languages: kana must not be tested as Chinese Pinyin.
            let mut ime = engine(&collection.manifest.language);
            ime.seed(entry.reading.replace('\'', " "));
            assert!(
                ime.candidates()
                    .iter()
                    .any(|c| c.text == entry.text && c.kind == CandidateKind::Word),
                "{} -> {}: {:?}",
                entry.reading,
                entry.text,
                ime.candidates()
            );
        }
    }

    for (language, cases) in [("en", ENGLISH), ("zh-Hans", CHINESE)] {
        for &(reading, word, sentence) in cases {
            let spellings = if language == "zh-Hans" {
                vec![
                    reading.into(),
                    reading.replace('\'', " "),
                    reading.replace('\'', ""),
                    reading.to_uppercase(),
                ]
            } else {
                vec![reading.into()]
            };
            for seed in spellings {
                let mut ime = engine(language);
                ime.seed(&seed);
                assert_eq!(ime.prediction_status(), PredictionStatus::Disabled);
                check(&ime, &seed, word, sentence);
                commit(&mut ime, sentence);
            }
            // Editable adopted drafts, with preserved literal padding and long
            // prefixes. Actual numeric adoption/undo is tested in native IBus.
            for prefix in [String::new(), "前文 café 😀。  ".repeat(40)] {
                for padding in [" ", "  ", "\u{3000}"] {
                    let mut ime = engine(language);
                    let seed = format!("{prefix}{word}{padding}");
                    ime.seed(&seed);
                    let suffix = &sentence[word.len()..];
                    let suffix = if language == "en" {
                        suffix.trim_start()
                    } else {
                        suffix
                    };
                    let expected = format!("{seed}{suffix}");
                    assert!(ime.snapshot().committed_text.is_empty());
                    assert!(ime.candidates().iter().any(|c| c.text == seed));
                    has(&ime, &expected, CandidateKind::Sentence);
                    commit(&mut ime, &expected);
                }
            }
        }
        // Errors are typed, synthetic provider failures, not network evidence.
        for error in [
            LlmProviderError::NoLocalModel,
            LlmProviderError::Unavailable,
            LlmProviderError::Timeout,
            LlmProviderError::HttpStatus(503),
        ] {
            // Each group of eight covers one independently selectable theme.
            for &(seed, word, sentence) in cases.iter().step_by(8) {
                let mut ime = engine(language);
                let observation = Arc::new(Mutex::new(FailureObservation::default()));
                ime.configure_prediction(Some(Arc::new(UnavailableProvider {
                    error: error.clone(),
                    observation: observation.clone(),
                })));
                ime.seed(seed);
                check(&ime, seed, word, sentence);
                let local = ime.candidates().to_vec();
                let wait_started = Instant::now();
                let deadline = wait_started + Duration::from_secs(2);
                wait_for_prediction_until(
                    &mut ime,
                    deadline,
                    XRTabletImeEngine::prediction_pending,
                    |ime| {
                        ime.poll_prediction();
                    },
                    Instant::now,
                    std::thread::sleep,
                );
                let observation = observation.lock().unwrap().clone();
                let diagnostic = format!(
                    "language={language}, seed={seed:?}, expected={error:?}, elapsed={:?}, observation={observation:?}; provider return does not establish mailbox publication time",
                    wait_started.elapsed(),
                );
                assert_eq!(observation.calls, 1, "{diagnostic}");
                assert!(returned_once_by(&observation, deadline), "{diagnostic}");
                assert_eq!(
                    ime.prediction_status(),
                    PredictionStatus::Unavailable,
                    "{diagnostic}"
                );
                assert_eq!(ime.prediction_error(), Some(&error), "{diagnostic}");
                assert_eq!(ime.candidates(), local);
                commit(&mut ime, sentence);
            }
        }
    }

    for (language, seed, word, sentence) in [
        (
            "en",
            "  Could  you  store  our  lugg",
            "  Could  you  store  our  luggage",
            "  Could  you  store  our  luggage until this afternoon?",
        ),
        (
            "en",
            "Let’s agree on the next mile",
            "Let’s agree on the next milestone",
            "Let’s agree on the next milestone before we finish.",
        ),
        (
            "en",
            "could you store our luggage  until this after",
            "could you store our luggage  until this afternoon",
            "could you store our luggage  until this afternoon?",
        ),
        (
            "en",
            "please update the project roadmap  before our next mee",
            "please update the project roadmap  before our next meeting",
            "please update the project roadmap  before our next meeting.",
        ),
        (
            "zh-Hans",
            "xing li ji c",
            "行李寄存",
            "行李寄存可以到下午吗？",
        ),
        (
            "zh-Hans",
            "XING LI JI C \t",
            "行李寄存",
            "行李寄存可以到下午吗？",
        ),
        ("zh-Hans", "zhong w\u{a0}", "中文", "中文输入很方便。"),
        (
            "zh-Hans",
            "发音 ke y\u{3000}",
            "发音 可以",
            "发音 可以再示范一下吗？",
        ),
        (
            "zh-Hans",
            "xiang mu lu xian t",
            "项目路线图",
            "项目路线图请在下次会议前更新。",
        ),
        // Coexistence must keep established built-in and 0.8.0 pack examples.
        (
            "zh-Hans",
            "hui yi ji yao",
            "会议纪要",
            "会议纪要已经发到群里了。",
        ),
        (
            "zh-Hans",
            "yan shou biao zhun",
            "验收标准",
            "验收标准已经补充到文档里了。",
        ),
        (
            "en",
            "please save a co",
            "please save a copy",
            "please save a copy before closing.",
        ),
        (
            "en",
            "please print it on bo",
            "please print it on both",
            "please print it on both sides.",
        ),
        (
            "zh-Hans",
            "ping mu jie tu",
            "屏幕截图",
            "屏幕截图稍后发给你。",
        ),
        (
            "zh-Hans",
            "xu jie tu shu",
            "续借图书",
            "续借图书可以在网上办理吗？",
        ),
        (
            "en",
            "please bring your bino",
            "please bring your binoculars",
            "please bring your binoculars.",
        ),
        (
            "zh-Hans",
            "xing kong guan ce",
            "星空观测",
            "星空观测安排在周末晚上。",
        ),
        ("ja", "kaisatsu", "改札", "改札はどこですか。"),
        (
            "en",
            "  Please  annotate  this  para",
            "  Please  annotate  this  paragraph",
            "  Please  annotate  this  paragraph before our discussion.",
        ),
        (
            "en",
            "Let’s prepare the mari",
            "Let’s prepare the marinade",
            "Let’s prepare the marinade in a separate bowl.",
        ),
        (
            "en",
            "please annotate this paragraph  before our disc",
            "please annotate this paragraph  before our discussion",
            "please annotate this paragraph  before our discussion.",
        ),
        (
            "en",
            "please pass me the colander  from the cup",
            "please pass me the colander  from the cupboard",
            "please pass me the colander  from the cupboard.",
        ),
        (
            "zh-Hans",
            "yue du pi zh",
            "阅读批注",
            "阅读批注请写在页边空白处。",
        ),
        (
            "zh-Hans",
            "shi cai qing d",
            "食材清单",
            "食材清单先按菜谱整理一下。",
        ),
    ] {
        let mut ime = engine(language);
        ime.seed(seed);
        check(&ime, seed, word, sentence);
        commit(&mut ime, sentence);
    }
}
