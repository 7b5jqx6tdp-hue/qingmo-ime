//! 模型及补充召回只可重排满足约束的路径；旧轮次不得回流。
use super::*;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::scorer::{Gate, Order, Score};

#[test]
fn scorer_and_both_supplement_sources_never_remove_constraints() {
    for dictionary in [false, true] {
        for order in [false, true] {
            for model in [false, true] {
                let mut e = engine();
                if model {
                    e = e.with_sentence_scorer(Box::new(Score), Some(0.75), None, None);
                }
                e.set_dictionary_sentence_search(dictionary);
                if order {
                    e.set_search_model(Some(Box::new(Order)), "test");
                }
                e.apply_positioned_aux_at(3, "u").unwrap();
                let results = texts(&e);
                assert!(!results.is_empty());
                assert!(results.iter().all(|w| w.ends_with('展')), "{results:?}");
            }
        }
    }
}

#[test]
fn pending_model_does_not_block_menu_and_late_result_is_rejected() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let mut e = engine();
    e.set_async_sentence_scorer(Some(Box::new(Gate {
        entered: entered_tx,
        release: release_rx,
    })));
    // 排除可靠整词，确保确有多条词图路径待打分。
    e.apply_positioned_aux_at(3, "u").unwrap();
    e.query().unwrap();
    assert!(e.request_rescoring());
    entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    let start = Instant::now();
    menu(&mut e);
    e.positioned_aux_text('p');
    e.positioned_aux_text('3');
    e.positioned_aux_text('l');
    e.positioned_aux_enter();
    e.query().unwrap();
    assert!(start.elapsed() < Duration::from_millis(50));
    let snapshot = e.last_query.borrow().clone();
    release_tx.send(()).unwrap();
    for _ in 0..20 {
        assert!(!e.poll_rescoring());
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(*e.last_query.borrow(), snapshot);
    assert!(texts(&e).iter().all(|w| w.ends_with('站')));
}

#[test]
fn old_cloud_sentence_and_direct_accept_cannot_bypass_constraints() {
    use crate::Prediction;
    use crate::engine::tests::EchoPredictor;

    let mut e = engine().with_predictor(Box::new(EchoPredictor {
        submitted: std::rc::Rc::default(),
        replies: vec![Prediction {
            sequence: 1,
            words: Vec::new(),
            sentence: Some("开发站".into()),
        }],
        sentence: true,
    }));
    assert!(e.request_prediction(None, &[]).is_some());
    e.apply_positioned_aux_at(3, "u").unwrap();
    assert!(e.poll_prediction().is_none());
    assert!(e.accept_prediction("开发站").is_empty());
    assert_eq!(e.composition().text(), "klfavj");
    e.clear_positioned_aux();
    menu(&mut e);
    for key in "p3".chars() {
        e.positioned_aux_text(key);
    }
    e.positioned_aux_enter();
    assert!(e.request_prediction(None, &[]).is_none());
    assert!(e.accept_prediction("开发站").is_empty());
}
