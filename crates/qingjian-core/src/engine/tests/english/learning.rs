//! 英文优先级读与中文提交相同的拼音学习键，且不拿前缀词的记录压制完整英文。

use super::super::CountingLearner;
use crate::{CandidateKind, Engine, Learner, ShuangpinScheme};
use qingjian_dictionary::{Dictionary, WordList};
use std::collections::HashMap;

#[test]
fn shuangpin_chinese_choices_can_overcome_learned_complete_english_words() {
    let mut engine = Engine::new(Dictionary::parse("托\ttuo\t9000\n").unwrap())
        .with_english(WordList::parse("to\tto\t7000\n").unwrap())
        .with_learner(Box::new(CountingLearner(HashMap::from([("to".into(), 2)]))));
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine.set_input("to");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "to");
    for _ in 0..3 {
        engine.set_input("to");
        let selected = engine
            .query()
            .unwrap()
            .candidates
            .items
            .into_iter()
            .find(|c| c.text == "托")
            .unwrap();
        engine.commit(&selected);
    }
    assert_eq!(engine.learner.choice_weight("tuo", "托"), 3);
    assert_eq!(engine.learner.choice_weight("to", "托"), 0);
    engine.set_input("to");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "托");
}

#[test]
fn a_popular_chinese_prefix_does_not_block_the_complete_english_word() {
    let mut engine = Engine::new(Dictionary::parse("如\tru\t9000\n").unwrap())
        .with_english(WordList::parse("rust\trust\t5000\n").unwrap())
        .with_learner(Box::new(CountingLearner(HashMap::from([(
            "ru\t如".into(),
            999,
        )]))));
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine.set_input("rust");
    let items = engine.query().unwrap().candidates.items;
    assert_eq!(items[0].text, "rust");
    assert_eq!(items[0].kind, CandidateKind::English);
}
