//! 自动提交与暂选、旧轮次异步结果的边界。

use super::{displayed, engine, gate::Gate, input};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[test]
fn held_prefix_and_undo_stay_manual() {
    let mut e = engine();
    e.set_aux_commit_rules(true, true);
    e.set_hold_selections(true);
    e.set_input("klfa");
    let prefix = e
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "开")
        .unwrap();
    assert!(e.commit(&prefix).is_empty());
    e.enter_aux();
    e.push_aux_code('n');
    e.push_aux_code('v');
    let last = displayed(&e);
    assert_eq!(last.text, "发");
    assert!(e.commit_unique_aux().is_none());
    assert!(e.commit_aux_top(&last, 'n').is_none());
    assert_eq!(e.held_text(), "开");
    assert_eq!(e.composition().text(), "fa");
    e.clear_aux();
    e.backspace();
    assert_eq!(e.composition().text(), "klfa");
    assert!(e.held_text().is_empty());
}

#[test]
fn previous_model_result_neither_blocks_nor_recommits_after_single_character_commit() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let mut e = engine();
    e.set_aux_commit_rules(true, true);
    e.set_async_sentence_scorer(Some(Box::new(Gate {
        entered: entered_tx,
        release: release_rx,
    })));
    e.set_input("klfa");
    e.query().unwrap();
    assert!(e.request_rescoring());
    entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    let started = Instant::now();
    input(&mut e, "ac");
    assert_eq!(e.commit_unique_aux().as_deref(), Some("开"));
    assert!(started.elapsed() < Duration::from_millis(50));
    e.push('f');
    e.query().unwrap();
    let snapshot = e.last_query.borrow().clone();
    release_tx.send(()).unwrap();
    for _ in 0..20 {
        assert!(!e.poll_rescoring());
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(*e.last_query.borrow(), snapshot);
    assert_eq!(e.composition().text(), "f");
    assert!(e.commit_unique_aux().is_none());
}
