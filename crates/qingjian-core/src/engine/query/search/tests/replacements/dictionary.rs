//! 纯词库补充的开关、当前词库约束与可见候选确认生命周期。

use super::{engine, scorer};
use crate::{AuxMatchMode, CandidateKind};
use qingjian_dictionary::{AuxCodeTable, Dictionary};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[test]
fn dictionary_only_recovers_a_word_without_an_auxiliary_model() {
    let mut engine = engine(true);
    engine.set_dictionary_sentence_search(true);
    assert!(!engine.has_search_model());
    engine.set_input("woxiangzaibijiao");
    let selected = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(selected.text, "我想再比较");
    assert_eq!(selected.kind, CandidateKind::Sentence);
    assert_eq!(
        engine.sentence_search_evidence(&selected).unwrap().source,
        "同音词替换补充"
    );
}

#[test]
fn disabling_restores_the_baseline_without_invalidating_a_displayed_receipt() {
    let mut engine = engine(true);
    engine.set_input("woxiangzaibijiao");
    let baseline: Vec<_> = engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .map(|c| c.text)
        .collect();
    engine.set_dictionary_sentence_search(true);
    let selected = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(selected.text, "我想再比较");
    let evidence = engine.sentence_evidence(&selected).unwrap();
    engine.set_dictionary_sentence_search(false);
    assert_eq!(engine.sentence_evidence(&selected), Some(evidence));
    assert_eq!(engine.commit(&selected), "我想再比较");
    engine.set_input("woxiangzaibijiao");
    let restored: Vec<_> = engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .map(|c| c.text)
        .collect();
    assert_eq!(restored, baseline);
}

#[test]
fn a_zero_weight_or_missing_scores_preserves_the_original_first() {
    for zero in [false, true] {
        let mut engine = engine(zero);
        if zero {
            engine.configure_neural(0.0, false, Duration::from_millis(500));
        }
        engine.set_dictionary_sentence_search(true);
        engine.set_input("woxiangzaibijiao");
        assert_eq!(
            engine.query().unwrap().candidates.items[0].text,
            "我想在比较"
        );
    }
}

#[test]
fn proposals_follow_the_current_dictionary_and_auxiliary_filter() {
    let codes = Arc::new(AuxCodeTable::from_pairs([("再".into(), "aa".into())]).unwrap());
    let mut engine = engine(true).with_aux_codes(vec![codes]);
    engine.set_dictionary_sentence_search(true);
    engine.set_aux_enabled(true);
    engine.set_aux_match_mode(AuxMatchMode::AnyChar);
    engine.set_input("woxiangzaibijiao");
    engine.query().unwrap();
    engine.enter_aux();
    engine.push_aux_code('a');
    engine.push_aux_code('a');
    assert_eq!(
        engine.query().unwrap().candidates.items[0].text,
        "我想再比较"
    );
    engine.set_input("woxiangzaibijiao");
    engine.set_dictionary(
        Dictionary::parse("我\two\t1000000\n想\txiang\t1000000\n在比较\tzai bi jiao\t16000\n")
            .unwrap(),
    );
    assert!(
        !engine
            .query()
            .unwrap()
            .candidates
            .items
            .iter()
            .any(|c| c.text == "我想再比较")
    );
}

#[test]
fn asynchronous_dictionary_proposals_keep_commit_evidence_when_turned_off() {
    let mut engine = engine(true).with_async_sentence_scorer(
        Box::new(scorer::Scorer(true, "我想再比较")),
        Some(0.75),
        None,
        None,
    );
    engine.configure_neural(0.75, false, Duration::from_secs(2));
    engine.set_dictionary_sentence_search(true);
    engine.set_input("woxiangzaibijiao");
    assert_eq!(
        engine.query().unwrap().candidates.items[0].text,
        "我想在比较"
    );
    assert!(engine.request_rescoring());
    let start = Instant::now();
    while !engine.poll_rescoring() {
        assert!(start.elapsed() < Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(1));
    }
    let selected = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(selected.text, "我想再比较");
    engine.set_dictionary_sentence_search(false);
    assert_eq!(engine.commit(&selected), "我想再比较");
    assert!(engine.composition().is_empty());
}
