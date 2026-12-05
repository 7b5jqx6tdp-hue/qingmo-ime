//! 字表外的补充路径不能阻止原有可评分路径的异步重排。

use super::{context::ContextModel, engine};
use crate::sentence::SentenceScorer;
use std::collections::HashSet;
use std::sync::{Arc, atomic::AtomicUsize};
use std::time::{Duration, Instant};

struct VocabularyScorer;

impl SentenceScorer for VocabularyScorer {
    fn known_characters(&self) -> Option<HashSet<char>> {
        Some("我窝卧握沃喔想向响巷项去吃".chars().collect())
    }

    fn score(&self, _: &str, _: &str, texts: &[&str]) -> Vec<f64> {
        if texts.iter().any(|text| text.contains('翔')) {
            return Vec::new();
        }
        texts
            .iter()
            .map(|text| {
                if *text == "我向去吃" {
                    -1.0
                } else {
                    -100.0
                }
            })
            .collect()
    }
}

#[test]
fn an_unsupported_proposal_does_not_poison_the_background_batch() {
    for asynchronous in [false, true] {
        let candidate = engine().with_search_model(
            Box::new(ContextModel(Arc::new(AtomicUsize::new(0)))),
            "test",
        );
        let mut candidate = if asynchronous {
            candidate.with_async_sentence_scorer(Box::new(VocabularyScorer), Some(1.0), None, None)
        } else {
            candidate.with_sentence_scorer(Box::new(VocabularyScorer), Some(1.0), None, None)
        };
        candidate.configure_neural(1.0, false, Duration::from_secs(2));
        candidate.set_input("woxiangquchi");
        candidate.query().unwrap();
        if asynchronous {
            assert!(candidate.request_rescoring());
            let start = Instant::now();
            while !candidate.poll_rescoring() {
                assert!(start.elapsed() < Duration::from_secs(2));
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        let best = candidate.query().unwrap().candidates.items[0].clone();
        assert_eq!(best.text, "我向去吃");
        assert!(
            candidate
                .sentence_evidence(&best)
                .unwrap()
                .rescore
                .is_some()
        );
    }
}

#[test]
fn an_unsupported_alternate_segmentation_does_not_cancel_primary_scoring() {
    use crate::Engine;
    use qingjian_dictionary::Dictionary;
    let dictionary=Dictionary::parse("我\two\t1000000\n想\txiang\t1000000\n向\txiang\t900000\n去\tqu\t1000000\n吃\tchi\t1000000\n喔\txi\t1000000\n翔\tang\t1000000\n").unwrap();
    let mut engine = Engine::new(dictionary).with_async_sentence_scorer(
        Box::new(VocabularyScorer),
        Some(1.0),
        None,
        None,
    );
    engine.configure_neural(1.0, false, Duration::from_secs(2));
    engine.set_input("woxiangquchi");
    engine.query().unwrap();
    assert!(engine.request_rescoring());
    let started = Instant::now();
    while !engine.poll_rescoring() {
        assert!(started.elapsed() < Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(1));
    }
    let chosen = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(chosen.text, "我向去吃");
    assert!(engine.sentence_evidence(&chosen).unwrap().rescore.is_some());
}
