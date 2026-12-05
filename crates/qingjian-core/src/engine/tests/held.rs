//! 分段选择的确认边界、撤回、原样提交与会话隔离。
use super::{CountingLearner, engine};
use crate::{Candidate, CandidateKind, Engine, EngineSession};
use std::collections::HashMap;

fn pick(engine: &Engine, text: &str) -> Candidate {
    engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == text && c.kind == CandidateKind::Chinese)
        .unwrap()
}

fn held_engine() -> Engine {
    let mut engine = engine().with_learner(Box::new(CountingLearner(HashMap::new())));
    engine.set_hold_selections(true);
    engine.set_input("kaifaxian");
    engine
}

#[test]
fn held_selection_learns_only_after_the_whole_buffer_is_confirmed() {
    let mut engine = held_engine();
    let first = pick(&engine, "开发");
    assert_eq!(engine.commit(&first), "");
    assert_eq!(engine.composition().text(), "xian");
    assert_eq!(engine.learner().weight("开发"), 0);
    let query = engine.query().unwrap();
    assert_eq!(query.marked_text(), "开发xian");
    assert_eq!(query.marked_cursor(), 6);
    let last = pick(&engine, "先");
    assert_eq!(engine.commit(&last), "开发先");
    assert!(engine.composition().is_empty());
    assert_eq!(engine.learner().weight("开发"), 1);
    assert_eq!(engine.learner().weight("先"), 1);
    assert!(engine.learner().dynamic_weight("开发", "kai fa").is_some());
}

#[test]
fn backspace_restores_keys_and_cancel_does_not_learn() {
    let mut engine = held_engine();
    engine.commit(&pick(&engine, "开发"));
    engine.push('g');
    assert!(engine.backspace());
    assert_eq!(engine.composition().text(), "kaifaxiang");
    assert_eq!(engine.held_text(), "");
    engine.commit(&pick(&engine, "开发"));
    engine.clear();
    assert!(engine.composition().is_empty());
    assert_eq!(engine.learner().weight("开发"), 0);
}

#[test]
fn raw_commit_preserves_selected_text_and_remaining_keys() {
    let mut engine = held_engine();
    engine.commit(&pick(&engine, "开发"));
    assert_eq!(engine.raw_preedit().text, "开发xian");
    assert_eq!(engine.take_raw(), "开发xian");
    assert_eq!(engine.take_raw(), "");
    assert_eq!(engine.learner().weight("开发"), 1);
}

#[test]
fn held_selection_is_scoped_to_its_input_session() {
    let mut engine = held_engine();
    engine.commit(&pick(&engine, "开发"));
    let mut session = EngineSession::default();
    engine.swap_session(&mut session);
    assert_eq!(engine.held_text(), "");
    engine.swap_session(&mut session);
    assert_eq!(engine.held_text(), "开发");
    engine.discard_input();
    assert_eq!(engine.held_text(), "");
    assert_eq!(engine.learner().weight("开发"), 0);
}

#[test]
fn legacy_default_remains_immediate_and_disabling_does_not_drop_text() {
    let mut old = engine();
    old.set_input("kaifaxian");
    assert_eq!(old.commit(&pick(&old, "开发")), "开发");
    let mut engine = held_engine();
    engine.commit(&pick(&engine, "开发"));
    engine.set_hold_selections(false);
    assert_eq!(engine.commit(&pick(&engine, "先")), "开发先");
}

#[test]
fn selected_prefix_survives_raw_preedit_and_candidate_navigation() {
    let mut engine = held_engine();
    engine.commit(&pick(&engine, "开发"));
    let candidate = pick(&engine, "先");
    let (segments, cursor) = engine.candidate_preedit(&candidate).unwrap();
    assert_eq!(
        segments.iter().map(|s| s.text.as_str()).collect::<String>(),
        "开发xian"
    );
    assert_eq!(cursor, 6);
    engine.clear();
    engine.set_input("v1998-3-8");
    assert_eq!(
        engine.query().unwrap().candidates.items[0].text,
        "一九九八年三月八日"
    );
    engine.set_input("v1-2-3");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "-4");
}

#[test]
fn deleting_the_remaining_keys_keeps_held_text_editable_and_cancellable() {
    let mut engine = held_engine();
    engine.commit(&pick(&engine, "开发"));
    engine.delete_to_start();
    assert!(engine.composition().is_empty());
    assert!(engine.is_composing());
    assert_eq!(engine.query().unwrap().marked_text(), "开发");
    assert!(engine.backspace());
    assert_eq!(engine.composition().text(), "kaifa");
    assert_eq!(engine.held_text(), "");
    assert_eq!(engine.learner().weight("开发"), 0);
    engine.clear();
    assert!(!engine.is_composing());
}
