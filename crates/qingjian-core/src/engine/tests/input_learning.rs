//! 默认确认与主动选词分别学习；覆盖整句、分段和暂存生命周期。

use super::{CandidateKind, CountingLearner, WordLearner, engine};
use crate::{CommitIntent, Engine};
use std::collections::HashMap;

fn pick(engine: &mut Engine, text: &str) -> crate::Candidate {
    engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == text)
        .unwrap()
}

#[test]
fn default_confirmation_does_not_reinforce_a_word_or_a_sentence() {
    let mut engine = engine().with_learner(Box::new(CountingLearner(HashMap::new())));
    engine.set_input("kaifa");
    let word = pick(&mut engine, "开发");
    assert_eq!(engine.commit_default(&word), "开发");
    assert_eq!(engine.learner().weight("开发"), 0);
    assert!(engine.learner().dynamic_weight("开发", "kai fa").is_none());
    engine.set_input("xiangkaifa");
    let sentence = pick(&mut engine, "想开发");
    assert_eq!(sentence.kind, CandidateKind::Sentence);
    assert_eq!(engine.commit_default(&sentence), "想开发");
    assert!(
        engine
            .learner()
            .dynamic_weight("想开发", "xiang kai fa")
            .is_none()
    );
    engine.set_input("xiangkaifa");
    let sentence = pick(&mut engine, "想开发");
    engine.commit_with_intent(&sentence, CommitIntent::Explicit);
    assert!(
        engine
            .learner()
            .dynamic_weight("想开发", "xiang kai fa")
            .is_some()
    );
}

#[test]
fn split_input_only_forms_a_word_after_an_explicit_choice() {
    for explicit in [false, true] {
        let learner = WordLearner::default();
        let shared = learner.shared.clone();
        let mut engine = engine().with_learner(Box::new(learner));
        engine.set_input("kaifaxian");
        let first = pick(&mut engine, "开发");
        if explicit {
            engine.commit(&first);
        } else {
            engine.commit_default(&first);
        }
        let last = pick(&mut engine, "先");
        engine.commit_default(&last);
        assert_eq!(
            shared.lock().unwrap().0.iter().any(|word| word == "开发先"),
            explicit
        );
    }
}

#[test]
fn held_selection_keeps_the_original_confirmation_intent() {
    let mut engine = engine().with_learner(Box::new(CountingLearner(HashMap::new())));
    engine.set_hold_selections(true);
    engine.set_input("kaifaxian");
    let first = pick(&mut engine, "开发");
    assert_eq!(engine.commit_default(&first), "");
    let last = pick(&mut engine, "先");
    assert_eq!(engine.commit_default(&last), "开发先");
    assert_eq!(engine.learner().weight("开发"), 0);
    assert!(
        engine
            .learner()
            .dynamic_weight("开发先", "kai fa xian")
            .is_none()
    );
}

#[test]
fn correcting_an_implicit_commit_does_not_retract_unrecorded_counts() {
    let mut engine = engine().with_learner(Box::new(CountingLearner(HashMap::new())));
    engine.set_input("kaifa");
    let wrong = pick(&mut engine, "开放");
    engine.commit_default(&wrong);
    engine.note_backspace();
    engine.note_backspace();
    engine.set_input("kaifa");
    let right = pick(&mut engine, "开发");
    engine.commit(&right);
    assert_eq!(engine.learner().weight("开放"), 0);
    assert_eq!(engine.learner().weight("开发"), 1);
}

#[test]
fn logs_keep_the_confirmation_intent_instead_of_guessing_from_index_zero() {
    let entries = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut engine = engine().with_input_logger(Box::new(super::MemoryLogger(entries.clone())));
    engine.set_input("kaifa");
    let candidate = pick(&mut engine, "开发");
    engine.commit_default(&candidate);
    engine.set_input("kaifa");
    let candidate = pick(&mut engine, "开发");
    engine.commit(&candidate);
    let entries = entries.lock().unwrap();
    let intents: Vec<_> = entries
        .iter()
        .filter_map(|e| match e {
            crate::InputLogEntry::Commit(c) => Some(c.intent),
            _ => None,
        })
        .collect();
    assert_eq!(
        intents,
        [Some(CommitIntent::Implicit), Some(CommitIntent::Explicit)]
    );
}
