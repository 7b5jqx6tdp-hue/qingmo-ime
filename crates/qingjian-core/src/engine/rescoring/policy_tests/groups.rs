//! 同轮多条件不丢请求，待发/在途状态分开，旧请求不能冒充重打后的新一轮。

use super::{gate::Gate, keys::KeyedScorer};
use crate::Engine;
use crate::sentence::Conversion;
use qingjian_dictionary::Dictionary;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

pub(super) fn paths() -> Vec<Conversion> {
    ["开发", "开放"]
        .into_iter()
        .map(|text| Conversion {
            text: text.into(),
            syllables: Vec::new(),
            words: Vec::new(),
            score: -10.0,
            static_score: -10.0,
            penalty: 0.0,
            rescore: None,
        })
        .collect()
}

pub(super) fn settle_one(engine: &mut Engine) {
    let until = Instant::now() + Duration::from_secs(2);
    while !engine.poll_rescoring() {
        assert!(Instant::now() < until, "model result did not arrive");
        std::thread::yield_now();
    }
}

#[test]
fn one_query_preserves_every_scoring_condition() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let mut engine = super::engine().with_async_sentence_scorer(
        Box::new(KeyedScorer(calls.clone())),
        None,
        None,
        None,
    );
    engine.rescore_paths(&mut paths(), "kaifa");
    engine.rescore_paths(&mut paths(), "gongyuan");
    assert!(engine.request_rescoring());
    settle_one(&mut engine);
    assert_eq!(calls.lock().unwrap().len(), 2);
    let mut cache = engine.neural_cache.borrow_mut();
    for key in ["kaifa", "gongyuan"] {
        cache.ensure_condition("", key);
        assert_eq!(
            cache.get("开发"),
            Some(if key == "kaifa" { -1.0 } else { -2.0 })
        );
    }
}

#[test]
fn newly_needed_condition_waits_for_the_inflight_request() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let mut engine = super::engine().with_async_sentence_scorer(
        Box::new(KeyedScorer(calls.clone())),
        None,
        None,
        None,
    );
    engine.rescore_paths(&mut paths(), "kaifa");
    assert!(engine.request_rescoring());
    engine.rescore_paths(&mut paths(), "kaifa");
    assert!(!engine.rescoring_pending());
    engine.rescore_paths(&mut paths(), "gongyuan");
    assert!(engine.rescoring_pending());
    assert!(engine.rescoring_inflight());
    assert!(!engine.request_rescoring());
    settle_one(&mut engine);
    assert!(!engine.rescoring_inflight());
    assert!(engine.rescoring_pending());
    assert!(engine.request_rescoring());
    settle_one(&mut engine);
    assert_eq!(calls.lock().unwrap().len(), 2);
    assert!(!engine.rescoring_pending());
    assert!(!engine.rescoring_inflight());
}

#[test]
fn old_response_cannot_complete_a_new_request_after_same_input_is_retyped() {
    let (entered, entered_rx) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let mut engine = Engine::new(Dictionary::parse("开发\tkai fa\t1000\n").unwrap())
        .with_async_sentence_scorer(Box::new(Gate { entered, released }), None, None, None);
    engine.set_input("kaifa");
    engine.query().unwrap();
    engine.rescore_paths(&mut paths(), "kaifa");
    assert!(engine.request_rescoring());
    entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    engine.set_input("gongyuan");
    engine.query().unwrap();
    engine.set_input("kaifa");
    engine.query().unwrap();
    engine.rescore_paths(&mut paths(), "kaifa");
    assert!(engine.request_rescoring());
    release.send(()).unwrap();
    entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(!engine.poll_rescoring());
    assert!(engine.rescoring_inflight());
    release.send(()).unwrap();
    settle_one(&mut engine);
    assert!(!engine.rescoring_inflight());
}

#[test]
fn clearing_and_retyping_same_input_starts_a_fresh_request_without_an_empty_query() {
    let (entered, entered_rx) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let mut engine = super::engine().with_async_sentence_scorer(
        Box::new(Gate { entered, released }),
        None,
        None,
        None,
    );
    engine.set_input("kaifa");
    engine.query().unwrap();
    engine.rescore_paths(&mut paths(), "kaifa");
    assert!(engine.request_rescoring());
    entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    engine.clear();
    engine.set_input("kaifa");
    engine.query().unwrap();
    engine.rescore_paths(&mut paths(), "kaifa");
    assert!(
        engine.request_rescoring(),
        "new input must not inherit the previous in-flight job"
    );
    release.send(()).unwrap();
    entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(!engine.poll_rescoring());
    release.send(()).unwrap();
    settle_one(&mut engine);
}
