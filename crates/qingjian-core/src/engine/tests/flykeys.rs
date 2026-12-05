//! 飞键复用同一输入缓冲与规范读音，覆盖候选、辅码、编辑、部分提交、学习和并击。

use std::collections::HashMap;
use std::sync::Arc;

use super::CountingLearner;
use crate::dictionary::{AuxCodeTable, Dictionary, WordList};
use crate::shuangpin::MOQI_ZIRANMA_FLYKEYS;
use crate::{Candidate, CandidateKind, Engine, ShuangpinScheme, chord::Stroke};

fn engine() -> Engine {
    let mut e = Engine::new(
        Dictionary::parse(
            "烟\tyan\t9000\n严\tyan\t1000\n汉\than\t8000\n严寒\tyan han\t12000\n青\tqing\t1000\n威严\twei yan\t9000\n高见\tgao jian\t9000\n高\tgao\t1000\n见\tjian\t1000\n",
        )
        .unwrap(),
    );
    let layout = ShuangpinScheme::Ziranma
        .layout()
        .clone()
        .with_flykeys(MOQI_ZIRANMA_FLYKEYS)
        .unwrap();
    e.set_shuangpin_layout(Some(Arc::new(layout)));
    e.set_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("烟\thy\n严\tap\n汉\tdy\n严寒\tad\n").unwrap(),
    )]);
    e.set_aux_enabled(true);
    e.set_aux_show(true);
    e
}

fn pick(e: &Engine, text: &str) -> Candidate {
    e.query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == text)
        .unwrap()
}

#[test]
fn canonical_and_alternative_spellings_have_identical_candidates_including_auxiliary_codes() {
    let mut e = engine();
    for (original, alias) in [
        ("yj", "yq"),
        ("hj", "hq"),
        ("yjhj", "yqhq"),
        ("yjhj", "yjhq"),
        ("yjhjyj", "yqhqyq"),
        ("wzyj", "wiyf"),
        ("gkjm", "gnjz"),
    ] {
        e.set_input(original);
        let expected = e.query().unwrap().candidates.items;
        e.set_input(alias);
        assert_eq!(e.query().unwrap().candidates.items, expected, "{alias}");
    }
    e.set_input("yq");
    assert!(e.aux_trigger(';'));
    e.enter_aux();
    e.push_aux_code('h');
    let q = e.query().unwrap();
    assert_eq!(q.candidates.items.len(), 1);
    assert_eq!(q.candidates.items[0].text, "烟");
    assert_eq!(q.candidates.items[0].aux_code.as_deref(), Some("hy"));
    e.backspace();
    e.backspace();
    assert!(!e.in_aux());
    assert_eq!(e.composition().text(), "yq");
}

#[test]
fn editing_and_raw_commit_use_the_original_keys() {
    let mut e = engine();
    e.set_shuangpin_raw_preedit(true);
    e.set_input("yqhq");
    e.backspace();
    assert_eq!(e.composition().text(), "yqh");
    assert_eq!(e.query().unwrap().marked_text(), "yq'h");
    e.push('q');
    e.move_cursor_left();
    e.backspace();
    assert_eq!(e.composition().text(), "yqq");
    e.set_input("yqhq");
    assert_eq!(e.take_raw(), "yqhq");
    assert!(e.composition().is_empty());
    e.set_input("yqhq");
    e.delete_syllable_backward();
    assert_eq!(e.composition().text(), "yq");
}

#[test]
fn partial_and_whole_word_commits_share_canonical_learning_keys() {
    let mut e = engine().with_learner(Box::new(CountingLearner(HashMap::new())));
    e.set_input("yqhq");
    assert_eq!(e.commit(&pick(&e, "烟")), "烟");
    assert_eq!(e.composition().text(), "hq");
    assert!(e.learner().dynamic_weight("烟", "yan").is_some());
    assert!(e.learner().dynamic_weight("烟", "yq").is_none());
    assert_eq!(e.commit(&pick(&e, "汉")), "汉");
    e.set_input("yj");
    assert!(
        e.query()
            .unwrap()
            .candidates
            .items
            .iter()
            .any(|c| c.text == "烟")
    );
    e.set_input("yqhq");
    assert_eq!(e.commit(&pick(&e, "严寒")), "严寒");
    assert!(e.composition().is_empty());
    assert!(e.learner().dynamic_weight("严寒", "yan han").is_some());
}

#[test]
fn chords_decode_flykeys_after_mirroring_without_changing_physical_group_order() {
    let mut e = engine();
    for (raw, keys, text) in [("atjp", "yq", "烟"), ("agjp", "hq", "汉")] {
        e.clear();
        assert!(e.push_chord(&Stroke { raw: raw.into() }));
        assert_eq!(e.composition().text(), keys);
        assert_eq!(e.commit(&pick(&e, text)), text);
    }
    e.clear();
    assert!(!e.push_chord(&Stroke { raw: "yq".into() }));
    assert!(e.composition().is_empty());
    for key in "yq".chars() {
        e.push(key);
    }
    assert_eq!(e.composition().text(), "yq");
    assert_eq!(e.commit(&pick(&e, "烟")), "烟");
}

#[test]
fn chinese_candidates_share_readings_but_english_lookup_keeps_the_raw_spelling() {
    let mut e = engine().with_english(WordList::parse("HQ\thq\t100\n").unwrap());
    e.set_english_in_chinese(true);
    e.set_input("hj");
    let original: Vec<_> = e
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .filter(|c| c.kind == CandidateKind::Chinese)
        .collect();
    e.set_input("hq");
    let alias = e.query().unwrap().candidates.items;
    assert!(
        alias
            .iter()
            .any(|c| c.kind == CandidateKind::English && c.text == "HQ")
    );
    assert_eq!(
        alias
            .into_iter()
            .filter(|c| c.kind == CandidateKind::Chinese)
            .collect::<Vec<_>>(),
        original
    );
    e.set_english_mode(true);
    e.set_input("hq");
    assert_eq!(e.take_raw(), "hq");
}
