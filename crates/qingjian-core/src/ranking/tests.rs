//! 候选结构排序与去重回归。

use super::*;
use qingjian_dictionary::Match;

fn hit<'a>(text: &'a str, pinyin: &'a str, frequency: u32, exact: bool) -> Match<'a> {
    Match {
        text,
        pinyin,
        frequency,
        exact,
    }
}

#[test]
fn exact_beats_frequency_and_weight_beats_static_frequency() {
    let mut items = vec![
        Scored {
            source: 0,
            corrected: false,
            user_weight: None,
            score: 0.0,
            hit: hit("开发者", "kai fa zhe", 99999, false),
            full_last: true,
            coverage: 5,
            abbreviated: 0,
            weight: 0,
            penalty: 0.0,
        },
        Scored {
            source: 0,
            corrected: false,
            user_weight: None,
            score: 0.0,
            hit: hit("开放", "kai fang", 20000, true),
            full_last: false,
            coverage: 5,
            abbreviated: 0,
            weight: 5,
            penalty: 0.0,
        },
        Scored {
            source: 0,
            corrected: false,
            user_weight: None,
            score: 0.0,
            hit: hit("开发", "kai fa", 9000, true),
            full_last: true,
            coverage: 5,
            abbreviated: 0,
            weight: 0,
            penalty: 0.0,
        },
    ];
    rank(&mut items, usize::MAX, |_| (0, 0.0));
    let texts: Vec<&str> = items.iter().map(|s| s.hit.text).collect();
    assert_eq!(texts, ["开发", "开放", "开发者"]);
}

#[test]
fn context_score_orders_within_the_same_structure() {
    let mut items = vec![
        Scored {
            source: 0,
            corrected: false,
            user_weight: None,
            score: 0.0,
            hit: hit("把", "ba", 3_000_000, true),
            full_last: true,
            coverage: 2,
            abbreviated: 0,
            weight: 0,
            penalty: 0.0,
        },
        Scored {
            source: 0,
            corrected: false,
            user_weight: None,
            score: 0.0,
            hit: hit("吧", "ba", 2_000_000, true),
            full_last: true,
            coverage: 2,
            abbreviated: 0,
            weight: 0,
            penalty: 0.0,
        },
    ];
    // 上下文说 吧 更像：词频高的 把 让位
    let by_context = |s: &Scored<'_>| (0, if s.hit.text == "吧" { -1.0 } else { -6.0 });
    rank(&mut items, usize::MAX, by_context);
    let texts: Vec<&str> = items.iter().map(|s| s.hit.text).collect();
    assert_eq!(texts, ["吧", "把"]);
    // 一次误选不能压过明显更好的上下文
    rank(&mut items, usize::MAX, |s| {
        (
            u32::from(s.hit.text == "把"),
            if s.hit.text == "吧" { -1.0 } else { -6.0 },
        )
    });
    assert_eq!(items[0].hit.text, "吧");
    rank(&mut items, usize::MAX, |s| {
        (u32::from(s.hit.text == "把"), -2.0)
    });
    assert_eq!(items[0].hit.text, "把");
    // 同分时用户选过的、非模糊音的靠前
    for item in &mut items {
        item.weight = u32::from(item.hit.text == "把") * 3;
    }
    rank(&mut items, usize::MAX, |_| (0, -2.0));
    assert_eq!(items[0].hit.text, "把");
    for item in &mut items {
        item.weight = 3;
        item.penalty = if item.hit.text == "把" {
            FUZZY_PENALTY
        } else {
            0.0
        };
    }
    rank(&mut items, usize::MAX, |_| (0, -2.0));
    assert_eq!(items[0].hit.text, "吧");
}

#[test]
fn fewer_abbreviated_syllables_win_at_equal_coverage() {
    let mut items = vec![
        Scored {
            source: 0,
            corrected: false,
            user_weight: None,
            score: 0.0,
            hit: hit("开放啊", "kai fang a", 132, true),
            full_last: true,
            coverage: 5,
            abbreviated: 1,
            weight: 0,
            penalty: 0.0,
        },
        Scored {
            source: 0,
            corrected: false,
            user_weight: None,
            score: 0.0,
            hit: hit("开放", "kai fang", 500_000, true),
            full_last: false,
            coverage: 5,
            abbreviated: 0,
            weight: 0,
            penalty: 0.0,
        },
    ];
    rank(&mut items, usize::MAX, |_| (0, 0.0));
    assert_eq!(items[0].hit.text, "开放");
}

#[test]
fn weight_bonus_is_logarithmic_and_capped() {
    assert_eq!(choice_bonus(8), choice_bonus(u32::MAX));
    assert_eq!(weight_bonus(0), 0.0);
    assert!(weight_bonus(1) < weight_bonus(10));
    assert_eq!(weight_bonus(WEIGHT_CAP), weight_bonus(WEIGHT_CAP * 50));
    assert!(weight_bonus(u32::MAX) < 1.6);
}

#[test]
fn deduplicates_by_text_keeping_best() {
    let mut items = vec![
        Scored {
            source: 0,
            corrected: false,
            user_weight: None,
            score: 0.0,
            hit: hit("西安", "xi an", 4000, false),
            full_last: true,
            coverage: 4,
            abbreviated: 0,
            weight: 0,
            penalty: 0.0,
        },
        Scored {
            source: 0,
            corrected: false,
            user_weight: None,
            score: 0.0,
            hit: hit("西安", "xi an", 4000, true),
            full_last: true,
            coverage: 4,
            abbreviated: 0,
            weight: 0,
            penalty: 0.0,
        },
    ];
    rank(&mut items, usize::MAX, |_| (0, 0.0));
    assert_eq!(items.len(), 1);
    assert!(items[0].hit.exact);
}

#[test]
fn preselection_keeps_low_frequency_confirmed_words() {
    let texts: Vec<String> = (0..3000)
        .map(|n| char::from_u32(0x4e00 + n).unwrap().to_string())
        .collect();
    let mut items: Vec<_> = texts
        .iter()
        .enumerate()
        .map(|(n, text)| Scored {
            hit: hit(text, "shi", if n == 2999 { 0 } else { 100000 }, true),
            source: 0,
            corrected: false,
            user_weight: (n == 2999).then_some(-8.0),
            score: 0.0,
            full_last: true,
            coverage: 3,
            abbreviated: 0,
            weight: 0,
            penalty: 0.0,
        })
        .collect();
    rank_phonetic(&mut items, 10, |_| 0.0);
    assert_eq!(items[0].hit.text, texts[2999]);
}

#[test]
fn corrected_user_word_competes_by_weight_instead_of_user_priority() {
    let mut items = vec![
        Scored {
            hit: hit("实事", "shi shi", 1, true),
            source: 0,
            corrected: true,
            user_weight: Some(-30.0),
            score: 0.0,
            full_last: true,
            coverage: 6,
            abbreviated: 0,
            weight: 0,
            penalty: 0.0,
        },
        Scored {
            hit: hit("事实", "shi shi", 510349, true),
            source: 0,
            corrected: true,
            user_weight: None,
            score: 0.0,
            full_last: true,
            coverage: 6,
            abbreviated: 0,
            weight: 0,
            penalty: 0.0,
        },
    ];
    rank_phonetic(&mut items, 10, |_| 0.0);
    assert_eq!(items[0].hit.text, "事实");
    assert!(!items[0].reliable_for(6));
}
