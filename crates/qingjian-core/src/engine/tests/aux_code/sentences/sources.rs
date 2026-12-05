//! 辅码不把其他来源伪装成本地整句；英文尾混排与直接生成各自留在原路径。

use super::{candidates, filter, fixture};
use crate::engine::query::EnglishTail;
use crate::engine::tests::EchoPredictor;
use crate::{AuxMatchMode, CandidateKind, Prediction};
use std::{cell::RefCell, rc::Rc};

#[test]
fn only_local_words_and_local_sentence_candidates_enter_the_filter() {
    let mut engine = fixture(AuxMatchMode::AnyChar);
    let sentence = candidates(&engine)
        .into_iter()
        .find(|c| c.kind == CandidateKind::Sentence)
        .unwrap();
    let items = [
        CandidateKind::Sentence,
        CandidateKind::English,
        CandidateKind::Cloud,
        CandidateKind::Generated,
        CandidateKind::Emoji,
        CandidateKind::Custom(1),
    ]
    .into_iter()
    .map(|kind| {
        let mut item = sentence.clone();
        item.kind = kind;
        item
    })
    .collect();
    engine.enter_aux();
    engine.push_aux_code('b');
    let kept = engine.aux_candidates(items);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].kind, CandidateKind::Sentence);
    assert_eq!(kept[0].text, "我想去公园");
}

#[test]
fn english_tail_sentences_are_not_added_while_filtering() {
    let mut engine = fixture(AuxMatchMode::AnyChar);
    engine.set_shuangpin(None);
    engine.set_input("woxiangrust");
    let segments = crate::parser::segment("woxiang").unwrap();
    let tail = EnglishTail {
        head_len: 7,
        word: "rust".into(),
        competes: false,
        log_prob: -10.0,
    };
    let mut normal = Vec::new();
    engine.insert_sentence(&mut normal, &segments, false, Some(&tail), true, false);
    assert!(normal.iter().any(|c| c.text == "我想rust"));
    engine.enter_aux();
    engine.push_aux_code('w');
    let mut filtered = Vec::new();
    engine.insert_sentence(&mut filtered, &segments, false, Some(&tail), true, false);
    assert!(filtered.is_empty());
}

#[test]
fn requesting_cloud_prediction_is_still_blocked_by_a_nonempty_aux_code() {
    let submitted = Rc::new(RefCell::new(Vec::new()));
    let mut engine = fixture(AuxMatchMode::AnyChar).with_predictor(Box::new(EchoPredictor {
        submitted: submitted.clone(),
        replies: vec![Prediction {
            sequence: 1,
            words: Vec::new(),
            sentence: Some("过期整句".into()),
        }],
        sentence: true,
    }));
    assert!(
        engine
            .request_prediction(None, &candidates(&engine))
            .is_some()
    );
    assert_eq!(submitted.borrow().len(), 1);
    let kept = filter(&mut engine, "bs");
    assert!(engine.request_prediction(None, &kept).is_none());
    assert_eq!(submitted.borrow().len(), 1);
    assert!(engine.poll_prediction().is_none());
}
