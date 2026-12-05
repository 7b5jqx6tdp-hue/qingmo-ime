//! 异步补充分数和热切换不得破坏已显示候选的确认凭据。

use super::{context::ContextModel, engine, scorer::Scorer};
use std::sync::{Arc, atomic::AtomicUsize};
use std::time::{Duration, Instant};

#[test]
fn asynchronous_proposals_keep_baseline_until_scores_arrive_and_can_be_disabled() {
    let mut engine = engine()
        .with_async_sentence_scorer(Box::new(Scorer(true)), Some(1.0), None, None)
        .with_search_model(
            Box::new(ContextModel(Arc::new(AtomicUsize::new(0)))),
            "test",
        );
    engine.configure_neural(1.0, false, Duration::from_secs(2));
    engine.set_input("woxiangquchi");
    let first = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(first.text, "我想去吃");
    let before = engine.sentence_evidence(&first).unwrap();
    assert!(engine.request_rescoring());
    let start = Instant::now();
    while !engine.poll_rescoring() {
        assert!(start.elapsed() < Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(engine.sentence_evidence(&first), Some(before));
    let chosen = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(chosen.text, "喔翔去吃");
    let displayed = engine.sentence_evidence(&chosen).unwrap();
    engine.set_search_model(None, "");
    assert!(!engine.has_search_model());
    assert_eq!(engine.sentence_evidence(&chosen), Some(displayed));
    assert_eq!(engine.commit(&chosen), "喔翔去吃");
    engine.set_input("woxiangquchi");
    assert_ne!(engine.query().unwrap().candidates.items[0].text, "喔翔去吃");
}
