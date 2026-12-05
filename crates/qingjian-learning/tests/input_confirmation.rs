//! 使用真实持久化学习器验证衰减与默认确认，避免 mock 掩盖反馈回路。

use qingjian_core::{CandidateKind, Engine, EntryUpdate, Learner};
use qingjian_dictionary::{AuxCodeTable, Dictionary};
use qingjian_learning::FrequencyLearner;
use std::sync::Arc;

fn dictionary() -> Dictionary {
    Dictionary::parse("角色\tjue se\t500000\n控制\tkong zhi\t501216\n空置\tkong zhi\t23785\n")
        .unwrap()
}

#[test]
fn decayed_history_cannot_remove_the_system_path() {
    let mut learner = FrequencyLearner::default();
    learner.record_phonetic(&[EntryUpdate {
        text: "控制".into(),
        pinyin: "kong zhi".into(),
        commits: 1,
        new_word: false,
    }]);
    for _ in 0..1000 {
        learner.record_phonetic(&[EntryUpdate {
            text: "其他".into(),
            pinyin: "qi ta".into(),
            commits: 1,
            new_word: false,
        }]);
    }
    assert!(learner.dynamic_weight("控制", "kong zhi").unwrap() < -8.35);
    let mut engine = Engine::new(dictionary()).with_learner(Box::new(learner));
    engine.set_input("juesekongzhi");
    let query = engine.query().unwrap();
    assert_eq!(query.candidates.items[0].text, "角色控制");
}

#[test]
fn repeated_default_sentences_stay_sentences_without_creating_user_words() {
    let mut engine = Engine::new(dictionary()).with_learner(Box::new(FrequencyLearner::default()));
    for _ in 0..5 {
        engine.set_input("juesekongzhi");
        let query = engine.query().unwrap();
        let candidate = query.candidates.items[0].clone();
        assert_eq!(candidate.kind, CandidateKind::Sentence);
        assert_eq!(engine.commit_default(&candidate), "角色控制");
    }
    assert!(engine.learner().user_words().is_none());
    assert_eq!(engine.learner().weight("控制"), 0);
    assert!(engine.learner().user_ngram().is_none());
}

#[test]
fn aux_selection_is_explicit_even_when_confirmed_with_space() {
    let codes = Arc::new(
        AuxCodeTable::from_pairs([("控制".into(), "fk".into()), ("空置".into(), "gb".into())])
            .unwrap(),
    );
    let mut engine = Engine::new(dictionary())
        .with_learner(Box::new(FrequencyLearner::default()))
        .with_aux_codes(vec![codes]);
    engine.set_aux_enabled(true);
    engine.set_input("kongzhi");
    engine.enter_aux();
    engine.push_aux_code('g');
    let candidate = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(candidate.text, "空置");
    engine.commit_default(&candidate);
    assert!(
        engine
            .learner()
            .dynamic_weight("空置", "kong zhi")
            .is_some()
    );
}

#[test]
fn deleting_and_reselecting_in_parts_retracts_an_explicit_wrong_sentence() {
    let mut engine = Engine::new(dictionary()).with_learner(Box::new(FrequencyLearner::default()));
    engine.set_input("juesekongzhi");
    let wrong = engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "角色空置")
        .unwrap();
    engine.commit(&wrong);
    for _ in 0..4 {
        engine.note_backspace();
    }
    engine.set_input("juesekongzhi");
    let role = engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "角色")
        .unwrap();
    engine.commit(&role);
    let control = engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "控制")
        .unwrap();
    engine.commit_default(&control);
    assert!(
        engine
            .learner()
            .dynamic_weight("角色空置", "jue se kong zhi")
            .is_none()
    );
    assert!(
        engine
            .learner()
            .dynamic_weight("角色控制", "jue se kong zhi")
            .is_some()
    );
}
