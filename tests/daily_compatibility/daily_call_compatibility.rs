//! Actual dirty-route before-data vectors: full metadata, score bits and order.
use super::checks::{old_adoption, unchanged};

#[test]
fn call_preserves_eight_actual_english_pools_and_prior_contact_adoption() {
    unchanged(
        "en",
        &[
            ("can you hear me", 0x85aafa97934fbef6),
            ("your voice keeps", 0x7e9d8a534e367b7f),
            ("the call got", 0x5ebc9de6a6273062),
            ("can we switch to", 0xa1375b3753d0856e),
            ("i'm at the other entrance", 0xa3fcafa885d92e23),
            ("i'm taking a different", 0xeff8e5d793a5a005),
            ("i still have the receipt", 0x7e264bf831bb6733),
            ("please stay where you", 0xd6c82bb16103bea0),
        ],
    );
    old_adoption(
        "en",
        "your voice keeps",
        "your voice keeps breaking",
        "your voice keeps breaking up.",
    );
}

#[test]
fn call_preserves_eight_actual_chinese_pools_and_prior_contact_adoption() {
    unchanged(
        "zh-Hans",
        &[
            ("ni neng ting qing ma", 0x62fa5fc8c5543355),
            ("ni na bian you hui sheng", 0xe284f23a68a9f404),
            ("wo men chong xin bo yi xia", 0x48967debe65b4cc9),
            ("mai ke feng", 0x806680cb79e977b0),
            ("sheng yin you dian xiao", 0xeb7df29123965fb3),
            ("wo zai ling yi ge chu kou", 0x26fdd828be09d8a1),
            ("wo gang shang che", 0xcf339971e1d8c64d),
            ("qian mian feng lu le", 0xd9288cae6d982ecc),
        ],
    );
    old_adoption(
        "zh-Hans",
        "ni neng ting qing ma",
        "你能听清吗",
        "你能听清吗？我把声音调大一点。",
    );
}

#[test]
fn call_preserves_eight_actual_japanese_pools_and_prior_contact_adoption() {
    unchanged(
        "ja",
        &[
            ("tsuuwa", 0x7e4c4f226ca681f7),
            ("denpa", 0xdfb39a804a224b15),
            ("gamenkyouyuu", 0x4b3e69d33fb8dacb),
            ("onsei", 0x5e827bdfe6713b1a),
            ("onryou", 0xdb7046bc85013dd4),
            ("machiawasebasho", 0x6947bed44c37ed45),
            ("betsuru-to", 0xfa40d374942c1b2b),
            ("genzaichi", 0x705d6f07553449db),
        ],
    );
    old_adoption("ja", "tsuuwa", "通話", "通話は今できますか。");
}
