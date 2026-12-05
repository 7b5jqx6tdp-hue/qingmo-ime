//! 合法拼音不等于可靠中文整词；精确英文词不应被临时拼接的汉字抢先。

use std::collections::HashMap;

use super::super::CountingLearner;
use crate::{
    CandidateKind, Engine, ShuangpinScheme,
    dictionary::{Dictionary, WordList},
};

fn obsidian() -> Engine {
    let mut engine =
        Engine::new(Dictionary::parse("藕丝\tou si\t1130\n堤岸\tdi an\t1000\n").unwrap())
            .with_english(WordList::parse("obsidian\tobsidian\t2950\n").unwrap());
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine.set_input("obsidian");
    engine
}

#[test]
fn exact_english_precedes_a_sentence_assembled_from_valid_shuangpin() {
    let engine = obsidian();
    let query = engine.query().unwrap();
    assert_eq!(query.segmentations[0].to_string(), "ou si di an");
    assert_eq!(query.candidates.items[0].text, "obsidian");
    assert_eq!(query.candidates.items[0].kind, CandidateKind::English);
    assert!(
        query
            .candidates
            .items
            .iter()
            .any(|candidate| candidate.text == "藕丝堤岸")
    );
}

#[test]
fn explicit_chinese_first_and_disabled_english_keep_the_chinese_sentence() {
    let mut engine = obsidian();
    engine.set_chinese_first(true);
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "藕丝堤岸");
    engine.set_chinese_first(false);
    engine.set_english_in_chinese(false);
    let query = engine.query().unwrap();
    assert_eq!(query.candidates.items[0].text, "藕丝堤岸");
    assert!(
        !query
            .candidates
            .items
            .iter()
            .any(|candidate| candidate.kind == CandidateKind::English)
    );
}

#[test]
fn reliable_chinese_word_remains_first_until_english_choices_are_stronger() {
    let dictionary = Dictionary::parse("拼音\tpin yin\t9000\n").unwrap();
    let words = WordList::parse("pinyin\tpinyin\t3000\n").unwrap();
    let mut engine = Engine::new(dictionary)
        .with_english(words)
        .with_learner(Box::new(CountingLearner(HashMap::new())));
    engine.set_input("pinyin");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "拼音");
    for _ in 0..2 {
        engine.set_input("pinyin");
        let english = engine
            .query()
            .unwrap()
            .candidates
            .items
            .into_iter()
            .find(|candidate| candidate.kind == CandidateKind::English)
            .unwrap();
        assert_eq!(engine.commit(&english), "pinyin");
    }
    engine.set_input("pinyin");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "pinyin");
    for _ in 0..3 {
        engine.set_input("pinyin");
        let chinese = engine
            .query()
            .unwrap()
            .candidates
            .items
            .into_iter()
            .find(|candidate| candidate.text == "拼音")
            .unwrap();
        engine.commit(&chinese);
    }
    engine.set_input("pinyin");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "拼音");
}
