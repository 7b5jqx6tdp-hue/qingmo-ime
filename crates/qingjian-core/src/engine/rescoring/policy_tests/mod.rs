//! 模型试点策略不允许迟到结果或旧补句影响新输入。

mod counter;
mod editing;
mod gate;
mod groups;
mod keys;

use super::super::Engine;
use crate::sentence::Conversion;
use counter::Counter;
use gate::Gate;
use qingjian_dictionary::Dictionary;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

fn engine() -> Engine {
    Engine::new(Dictionary::parse("开发\tkai fa\t100\n开放\tkai fang\t90\n").unwrap())
}

#[test]
fn disabled_generation_and_zero_weight_do_not_call_the_generator() {
    let calls = Arc::new(Mutex::new(0));
    let mut engine =
        engine().with_sentence_scorer(Box::new(Counter(calls.clone(), 0.0)), None, None, None);
    engine.configure_neural(0.75, false, Duration::from_millis(500));
    assert!(engine.generated_sentences("kaifa").is_empty());
    engine.configure_neural(0.0, true, Duration::from_millis(500));
    assert!(engine.generated_sentences("kaifa").is_empty());
    assert_eq!(*calls.lock().unwrap(), 0);
    engine.configure_neural(0.75, true, Duration::from_millis(500));
    assert_eq!(engine.generated_sentences("kaifa"), ["模型补句"]);
    assert_eq!(*calls.lock().unwrap(), 1);
}

#[test]
fn an_old_generation_cannot_cancel_the_new_pending_request() {
    let mut cache = super::NeuralCache::default();
    cache.want_generation("old");
    assert_eq!(cache.take_wanted_generation().as_deref(), Some("old"));
    cache.want_generation("new");
    assert!(!cache.accept_generated("old", vec!["旧句".into()]));
    assert_eq!(cache.wanted_generation(), Some("new"));
    assert!(cache.accept_generated("new", vec!["新句".into()]));
    assert_eq!(cache.generated("new").unwrap(), ["新句"]);
}

#[test]
fn non_finite_scores_do_not_replace_the_dictionary_order() {
    let engine = engine().with_sentence_scorer(
        Box::new(Counter(Arc::new(Mutex::new(0)), f64::NAN)),
        None,
        None,
        None,
    );
    let path = |text: &str| Conversion {
        rescore: None,
        text: text.into(),
        syllables: Vec::new(),
        words: Vec::new(),
        score: -10.0,
        static_score: -10.0,
        penalty: 0.0,
    };
    let mut paths = vec![path("开发"), path("开放")];
    engine.rescore_paths(&mut paths, "kaifa");
    assert_eq!(paths[0].text, "开发");
    assert!(!engine.last_rescored.get());
}

#[test]
fn hidden_model_queries_preserve_the_entire_visible_snapshot() {
    let mut engine = engine();
    engine.set_input("kaifa");
    engine.query().unwrap();
    let snapshot = engine.last_query.borrow().clone();
    engine
        .traditional_map
        .borrow_mut()
        .insert("開發".into(), "开发".into());
    let traditional = engine.traditional_map.borrow().clone();
    engine.set_async_sentence_scorer(Some(Box::new(Counter(Arc::new(Mutex::new(0)), 0.0))));
    engine.prepare_rescoring().unwrap();
    assert_eq!(*engine.last_query.borrow(), snapshot);
    assert_eq!(*engine.traditional_map.borrow(), traditional);
}

#[test]
fn corrected_candidate_consumption_uses_the_displayed_correction() {
    let mut engine = Engine::new(Dictionary::parse("你好\tni hao\t500000\n").unwrap());
    engine.set_input("nihoa");
    let query = engine.query().unwrap();
    assert!(query.correction.is_some());
    let candidate = query
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "你好")
        .unwrap();
    engine.set_rescoring_context(Some("改变模型前文".into()));
    assert!(engine.correction_cache.borrow().is_none());
    assert_eq!(engine.consumed_by(&candidate).0, 5);
    assert!(
        engine.correction_cache.borrow().is_none(),
        "确认已显示候选时不重新搜索纠错"
    );
}

#[test]
fn late_async_scores_cannot_change_the_current_candidates() {
    let (entered, entered_rx) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let mut engine =
        engine().with_async_sentence_scorer(Box::new(Gate { entered, released }), None, None, None);
    engine.configure_neural(0.75, false, Duration::from_millis(50));
    let path = |text: &str| Conversion {
        rescore: None,
        text: text.into(),
        syllables: Vec::new(),
        words: Vec::new(),
        score: -10.0,
        static_score: -10.0,
        penalty: 0.0,
    };
    let mut paths = vec![path("开发"), path("开放")];
    engine.rescore_paths(&mut paths, "kaifa");
    assert!(engine.request_rescoring());
    entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    std::thread::sleep(Duration::from_millis(70));
    release.send(()).unwrap();
    // 释放线程后等其发送，已超时结果无论何时轮询都必须被拒绝。
    for _ in 0..20 {
        assert!(!engine.poll_rescoring());
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(paths[0].text, "开发");
    assert!(!engine.last_rescored.get());
}

#[test]
fn changing_context_length_rejects_old_inflight_scores() {
    let (entered, entered_rx) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let mut engine =
        engine().with_async_sentence_scorer(Box::new(Gate { entered, released }), None, None, None);
    engine.set_rescoring_context(Some("上一段前文".into()));
    engine.set_input("kaifa");
    engine.query().unwrap();
    let mut paths = vec![
        Conversion {
            text: "开发".into(),
            score: -10.0,
            static_score: -10.0,
            syllables: Vec::new(),
            words: Vec::new(),
            rescore: None,
            penalty: 0.0,
        };
        2
    ];
    engine.rescore_paths(&mut paths, "kaifa");
    assert!(engine.request_rescoring());
    entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    engine.set_neural_context(0);
    engine.rescore_paths(&mut paths, "kaifa");
    assert!(engine.request_rescoring());
    release.send(()).unwrap();
    // 第二轮进入评分前，线程已把第一轮结果发送到队列；无需碰运气等待旧分数。
    entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(!engine.poll_rescoring());
    assert!(engine.neural_cache.borrow().get("开发").is_none());
    release.send(()).unwrap();
    let until = std::time::Instant::now() + Duration::from_secs(2);
    while !engine.poll_rescoring() {
        assert!(std::time::Instant::now() < until);
        std::thread::yield_now();
    }
    assert_eq!(engine.neural_cache.borrow().get("开发"), Some(0.0));
}
