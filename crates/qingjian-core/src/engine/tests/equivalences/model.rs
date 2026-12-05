//! 两条合法派生路径必须分别按自己的拼音条件评分，同步和后台共同遵守。

use super::{engine, scorer::KeyedScorer};
use crate::sentence::Conversion;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn paths() -> Vec<Conversion> {
    [
        ("我恰居", ["wo", "qia", "ju"]),
        ("我切角", ["wo", "qie", "jiao"]),
    ]
    .into_iter()
    .map(|(text, readings)| Conversion {
        text: text.into(),
        syllables: readings.map(str::to_owned).to_vec(),
        words: Vec::new(),
        score: 0.0,
        static_score: 0.0,
        rescore: None,
        penalty: 0.0,
    })
    .collect()
}

#[test]
fn each_path_uses_its_adopted_equivalence_in_sync_and_async_models() {
    for asynchronous in [false, true] {
        let mut e = engine();
        e.set_input("woqwjv");
        e.configure_neural(1.0, false, Duration::from_secs(1));
        let calls = Arc::new(Mutex::new(Vec::new()));
        let scorer = Box::new(KeyedScorer {
            calls: calls.clone(),
            reject_derived: false,
        });
        if asynchronous {
            e.set_async_sentence_scorer(Some(scorer));
        } else {
            e = e.with_sentence_scorer(scorer, Some(1.0), None, None);
        }
        let mut candidate_paths = paths();
        e.rescore_paths(&mut candidate_paths, "woqiaju");
        if asynchronous {
            assert!(candidate_paths.iter().all(|p| p.rescore.is_none()));
            assert!(e.request_rescoring());
            let end = Instant::now() + Duration::from_secs(1);
            while !e.poll_rescoring() {
                assert!(Instant::now() < end);
                std::thread::sleep(Duration::from_millis(1));
            }
            e.rescore_paths(&mut candidate_paths, "woqiaju");
        }
        let recorded = calls.lock().unwrap();
        assert!(
            recorded
                .iter()
                .any(|(keys, texts)| keys == "woqiejiao" && texts.contains(&"我切角".into())),
            "{recorded:?}"
        );
        assert!(
            recorded
                .iter()
                .any(|(keys, texts)| keys == "woqiaju" && texts.contains(&"我恰居".into())),
            "{recorded:?}"
        );
        assert!(
            candidate_paths
                .iter()
                .all(|p| p.rescore.as_ref().unwrap().log_probability == 10.0)
        );
    }
}

#[test]
fn missing_derived_group_never_partially_rescores_pool() {
    for asynchronous in [false, true] {
        let mut e = engine();
        e.set_input("woqwjv");
        let scorer = Box::new(KeyedScorer {
            calls: Arc::default(),
            reject_derived: true,
        });
        e = if asynchronous {
            e.with_async_sentence_scorer(scorer, Some(1.0), None, None)
        } else {
            e.with_sentence_scorer(scorer, Some(1.0), None, None)
        };
        let mut candidate_paths = paths();
        let expected = candidate_paths.clone();
        e.rescore_paths(&mut candidate_paths, "woqiaju");
        if asynchronous {
            assert!(e.request_rescoring());
            let end = Instant::now() + Duration::from_secs(1);
            while !e.poll_rescoring() {
                assert!(Instant::now() < end);
                std::thread::sleep(Duration::from_millis(1));
            }
            e.rescore_paths(&mut candidate_paths, "woqiaju");
        }
        assert_eq!(candidate_paths, expected);
        assert!(!e.last_rescored.get());
    }
}
