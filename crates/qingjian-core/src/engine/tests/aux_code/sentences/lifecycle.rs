//! 整句筛选后的删除恢复、当前页选择及真实路径学习。

use super::{KEYS, candidates, filter, fixture};
use crate::{AuxMatchMode, CandidateKind, CandidateLayout, Learner};

#[test]
fn deleting_an_aux_code_restores_the_same_sentences_and_input() {
    let mut engine = fixture(AuxMatchMode::Difference);
    let before = candidates(&engine);
    assert!(filter(&mut engine, "bsx").is_empty());
    assert!(engine.backspace());
    assert_eq!(candidates(&engine)[0].text, "我想去公园");
    assert!(engine.backspace());
    assert!(engine.backspace());
    assert!(engine.in_aux());
    assert_eq!(candidates(&engine), before);
    assert!(engine.backspace());
    assert!(!engine.in_aux());
    assert_eq!(engine.composition().text(), KEYS);
    assert_eq!(candidates(&engine), before);
}

#[test]
fn filtered_sentence_commit_uses_its_original_path_once() {
    let mut engine = fixture(AuxMatchMode::AnyChar);
    let items = filter(&mut engine, "bk");
    let layout = CandidateLayout::new(items, 9, 0);
    let selected = layout.candidate(0).unwrap();
    assert_eq!(selected.kind, CandidateKind::Sentence);
    let path = engine.sentence_evidence(selected).unwrap();
    assert_eq!(
        path.words
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>(),
        ["我", "想", "去", "公园"]
    );
    assert_eq!(engine.commit(selected), "我想去公园");
    assert!(engine.composition().is_empty());
    assert!(!engine.in_aux());
    let last = engine.recent_commits.last().unwrap();
    assert_eq!(last.input, "woxiangqugongyuan");
    assert_eq!(engine.learner.weight("我想去公园"), 0);
    assert_eq!(
        engine
            .learner
            .dynamic_weight("我想去公园", "wo xiang qu gong yuan"),
        Some(-6.0)
    );
    assert_eq!(engine.learner.dynamic_weight("工原", "gong yuan"), None);
}

#[test]
fn clearing_before_a_new_composition_does_not_leave_a_sentence_filter_behind() {
    let mut engine = fixture(AuxMatchMode::AnyChar);
    filter(&mut engine, "bs");
    engine.clear();
    engine.set_input("gsyr");
    assert!(!engine.in_aux());
    assert!(candidates(&engine).iter().any(|c| c.text == "公园"));
    engine.clear();
    assert!(engine.composition().is_empty());
    assert!(!engine.in_aux());
}
