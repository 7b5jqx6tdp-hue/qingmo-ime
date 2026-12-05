//! 中文模式的短缩写位置：不被历史学习抬回首位，布局与提交保持一致。

use super::super::CountingLearner;
use crate::{CandidateKind, CandidateLayout, CustomPhrase, Engine, ShuangpinScheme};
use qingjian_dictionary::{Dictionary, WordList};
use std::collections::HashMap;

fn fixture() -> Engine {
    let dictionary = Dictionary::parse("是\tshi\t9000\n时\tshi\t8000\n事\tshi\t7000\n实\tshi\t6000\n使\tshi\t5000\n都\tdou\t9000\n斗\tdou\t8000\n抖\tdou\t7000\n豆\tdou\t6000\n逗\tdou\t5000\n").unwrap();
    let mut engine = Engine::new(dictionary)
        .with_english(WordList::parse("UI\tui\t3600\ndB\tdb\t3700\n").unwrap())
        .with_learner(Box::new(CountingLearner(HashMap::from([
            ("UI".into(), 10),
            ("dB".into(), 2),
        ]))));
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine
}

#[test]
fn learned_all_caps_and_mixed_case_short_forms_stay_fifth() {
    let mut engine = fixture();
    for (keys, english, chinese) in [("ui", "UI", "是"), ("db", "dB", "都")] {
        for _ in 0..2 {
            engine.set_input(keys);
            let items = engine.query().unwrap().candidates.items;
            assert_eq!(items[0].text, chinese);
            assert_eq!(items[4].text, english);
            let layout = CandidateLayout::new(items, 9, 0);
            let selected = layout.candidate(4).unwrap();
            assert_eq!(selected.kind, CandidateKind::English);
            assert_eq!(engine.commit(selected), english);
            assert!(engine.composition().is_empty());
        }
    }
}

#[test]
fn missing_chinese_slots_do_not_create_blank_candidates() {
    for (dictionary, expected) in [
        ("是\tshi\t9000\n", vec!["是", "UI"]),
        ("开发\tkai fa\t9000\n", vec!["UI"]),
    ] {
        let mut engine = Engine::new(Dictionary::parse(dictionary).unwrap())
            .with_english(WordList::parse("UI\tui\t3600\n").unwrap());
        engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
        engine.set_input("ui");
        let items = engine.query().unwrap().candidates.items;
        assert_eq!(
            items.iter().map(|c| c.text.as_str()).collect::<Vec<_>>(),
            expected
        );
        let layout = CandidateLayout::new(items, 9, 0);
        assert_eq!(layout.len(), expected.len());
    }
}

#[test]
fn explicit_pinning_english_mode_and_raw_enter_keep_their_meaning() {
    let mut engine = fixture();
    engine
        .set_custom_phrases(vec![CustomPhrase {
            code: "ui".into(),
            text: "UI".into(),
            position: 1,
            enabled: true,
        }])
        .unwrap();
    engine.set_input("ui");
    let items = engine.query().unwrap().candidates.items;
    assert_eq!(items[0].text, "UI");
    assert_eq!(items[0].kind, CandidateKind::Custom(1));
    engine.set_input("db");
    assert_eq!(engine.take_raw(), "db");
    engine.set_english_mode(true);
    engine.set_input("ui");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "UI");
}

#[test]
fn ordinary_short_words_continue_using_the_normal_english_priority() {
    let mut engine = Engine::new(Dictionary::parse("托\ttuo\t9000\n").unwrap())
        .with_english(WordList::parse("to\tto\t7000\nin\tin\t7000\ngo\tgo\t6000\n").unwrap());
    for text in ["to", "in", "go"] {
        engine.set_input(text);
        assert_eq!(engine.query().unwrap().candidates.items[0].text, text);
    }
}

#[test]
fn emoji_at_page_end_does_not_pull_the_acronym_forward() {
    let mut engine = fixture();
    engine.set_input("ui");
    let mut items = engine.query().unwrap().candidates.items;
    let mut emoji = items[0].clone();
    emoji.kind = CandidateKind::Emoji;
    emoji.text = "🙂".into();
    items.insert(1, emoji);
    engine.defer_short_english(&mut items);
    let layout = CandidateLayout::new(items, 9, 0);
    assert_eq!(layout.candidate(4).unwrap().text, "UI");
    assert_eq!(
        layout.candidate(layout.len() - 1).unwrap().kind,
        CandidateKind::Emoji
    );
}

#[test]
fn short_acronym_completions_follow_the_acronym_after_chinese_candidates() {
    let dictionary = Dictionary::parse("满坡\tman po\t9000\n慢坡\tman po\t8000\n磨破\tmo po\t7000\n摸破\tmo po\t6000\n媒婆\tmei po\t5000\n").unwrap();
    let mut engine = Engine::new(dictionary).with_english(
        WordList::parse("MPO\tmpo\t4000\nMPOs\tmpos\t3800\nmpoly\tmpoly\t3700\n").unwrap(),
    );
    engine.set_input("mpo");
    let items = engine.query().unwrap().candidates.items;
    assert_eq!(items[4].text, "MPO");
    assert!(items.iter().any(|c| c.text == "MPOs"));
    assert!(items[..4].iter().all(|c| c.kind != CandidateKind::English));
}
