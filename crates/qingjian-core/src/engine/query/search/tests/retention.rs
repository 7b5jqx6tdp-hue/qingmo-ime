//! 补充候选可以改进首选，但不能把原先可见的正确备选全部挤掉。

use super::boundary::engine;
use crate::CandidateKind;
use crate::sentence::NoLanguageModel;

#[test]
fn original_visible_sentences_survive_added_candidates() {
    let mut baseline = engine();
    baseline.set_input("baohanzhegeci");
    let old = baseline
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .filter(|candidate| candidate.kind == CandidateKind::Sentence)
        .take(3)
        .map(|candidate| candidate.text)
        .collect::<Vec<_>>();
    assert_eq!(old.len(), 3);
    let mut expanded = engine().with_search_model(Box::new(NoLanguageModel), "test");
    expanded.set_input("baohanzhegeci");
    let query = expanded.query().unwrap();
    assert_eq!(query.candidates.items[0].text, "包含这个词");
    for text in &old {
        assert!(
            query
                .candidates
                .items
                .iter()
                .any(|candidate| candidate.text == *text),
            "lost {text}"
        );
    }
    assert!(
        query
            .candidates
            .items
            .iter()
            .filter(|candidate| candidate.kind == CandidateKind::Sentence)
            .count()
            <= 5
    );
    let original = query
        .candidates
        .items
        .iter()
        .find(|candidate| candidate.text == old[2])
        .unwrap()
        .clone();
    assert_eq!(expanded.commit(&original), old[2]);
    assert!(expanded.composition().is_empty());
}
