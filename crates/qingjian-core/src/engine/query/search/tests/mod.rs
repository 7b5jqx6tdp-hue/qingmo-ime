//! 召回补充、基线保留、分数同尺度和不生效边界。

mod alphabet;
mod boundary;
mod context;
mod lifecycle;
mod replacements;
mod retention;
mod scorer;

use crate::ranking::{EntryScore, dynamics::GRAMMAR_FALLBACK};
use crate::{AuxMatchMode, Engine};
use context::ContextModel;
use qingjian_dictionary::{AuxCodeTable, Dictionary, SyllablePattern};
use scorer::Scorer;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;

fn engine() -> Engine {
    Engine::new(Dictionary::parse("我\two\t1000000\n窝\two\t900000\n卧\two\t800000\n握\two\t700000\n沃\two\t600000\n喔\two\t500000\n想\txiang\t1000000\n向\txiang\t900000\n响\txiang\t800000\n巷\txiang\t700000\n项\txiang\t600000\n翔\txiang\t500000\n去\tqu\t1000000\n吃\tchi\t1000000\n").unwrap())
}

#[test]
fn additional_search_can_recover_a_prefix_not_in_the_base_model_pool() {
    let mut baseline = engine().with_sentence_scorer(Box::new(Scorer(true)), Some(1.0), None, None);
    baseline.set_input("woxiangquchi");
    assert_ne!(
        baseline.query().unwrap().candidates.items[0].text,
        "喔翔去吃"
    );
    let calls = Arc::new(AtomicUsize::new(0));
    let mut expanded = engine()
        .with_sentence_scorer(Box::new(Scorer(true)), Some(1.0), None, None)
        .with_search_model(Box::new(ContextModel(calls.clone())), "test-search");
    expanded.set_input("woxiangquchi");
    let candidate = expanded.query().unwrap().candidates.items[0].clone();
    assert_eq!(candidate.text, "喔翔去吃");
    assert!(calls.load(Ordering::Relaxed) > 0);
    let evidence = expanded.sentence_search_evidence(&candidate).unwrap();
    let expected = EntryScore::new(500000, None).value() * 2.0
        + EntryScore::new(1000000, None).value() * 2.0
        + 4.0 * GRAMMAR_FALLBACK;
    assert!((evidence.baseline_score - expected).abs() < 1e-10);
    assert_eq!(evidence.source, "test-search");
}

#[test]
fn a_search_model_alone_or_zero_influence_cannot_change_the_baseline() {
    for zero in [false, true] {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut base = engine();
        base.set_input("woxiangquchi");
        let expected: Vec<_> = base
            .query()
            .unwrap()
            .candidates
            .items
            .into_iter()
            .map(|c| c.text)
            .collect();
        let mut candidate =
            engine().with_search_model(Box::new(ContextModel(calls.clone())), "test-search");
        if zero {
            candidate = candidate.with_sentence_scorer(Box::new(Scorer(true)), None, None, None);
            candidate.configure_neural(0.0, false, Duration::from_millis(500));
        }
        candidate.set_input("woxiangquchi");
        let actual: Vec<_> = candidate
            .query()
            .unwrap()
            .candidates
            .items
            .into_iter()
            .map(|c| c.text)
            .collect();
        assert_eq!(actual, expected);
        assert_eq!(calls.load(Ordering::Relaxed), 0);
    }
}

#[test]
fn missing_scores_leave_the_baseline_first() {
    let mut candidate = engine()
        .with_sentence_scorer(Box::new(Scorer(false)), Some(1.0), None, None)
        .with_search_model(
            Box::new(ContextModel(Arc::new(AtomicUsize::new(0)))),
            "test-search",
        );
    candidate.set_input("woxiangquchi");
    assert_eq!(
        candidate.query().unwrap().candidates.items[0].text,
        "我想去吃"
    );
}

#[test]
fn a_proposed_visible_sentence_still_supports_aux_filtering() {
    let codes = Arc::new(AuxCodeTable::from_pairs([("翔".into(), "kk".into())]).unwrap());
    let mut candidate = engine()
        .with_sentence_scorer(Box::new(Scorer(true)), Some(1.0), None, None)
        .with_search_model(
            Box::new(ContextModel(Arc::new(AtomicUsize::new(0)))),
            "test-search",
        )
        .with_aux_codes(vec![codes]);
    candidate.set_aux_enabled(true);
    candidate.set_aux_match_mode(AuxMatchMode::AnyChar);
    candidate.set_input("woxiangquchi");
    assert_eq!(
        candidate.query().unwrap().candidates.items[0].text,
        "喔翔去吃"
    );
    candidate.enter_aux();
    candidate.push_aux_code('k');
    candidate.push_aux_code('k');
    let selected = candidate.query().unwrap().candidates.items[0].clone();
    assert_eq!(selected.text, "喔翔去吃");
    assert!(candidate.sentence_evidence(&selected).is_some());
    candidate.set_aux_match_mode(AuxMatchMode::Difference);
    assert_eq!(
        candidate.query().unwrap().candidates.items[0].text,
        "喔翔去吃"
    );
}

#[test]
fn short_abbreviated_and_comparison_queries_do_not_use_the_search_model() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut candidate = engine()
        .with_sentence_scorer(Box::new(Scorer(true)), Some(1.0), None, None)
        .with_search_model(Box::new(ContextModel(calls.clone())), "test-search");
    for input in ["woqu", "w'x'q'chi"] {
        candidate.set_input(input);
        candidate.query().unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 0);
    }
    let patterns = ["wo", "xiang", "qu", "chi"].map(SyllablePattern::complete);
    candidate.convert_sentence_with(&patterns, false, false);
    assert_eq!(calls.load(Ordering::Relaxed), 0);
}
