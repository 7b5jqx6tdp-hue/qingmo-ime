//! 记录真正收到的拼音条件，并为不同条件给不同分数。

use crate::sentence::SentenceScorer;
use std::sync::{Arc, Mutex};

pub(super) struct KeyedScorer(pub(super) Arc<Mutex<Vec<String>>>);

impl SentenceScorer for KeyedScorer {
    fn score(&self, _: &str, keys: &str, texts: &[&str]) -> Vec<f64> {
        self.0.lock().unwrap().push(keys.to_owned());
        vec![if keys == "kaifa" { -1.0 } else { -2.0 }; texts.len()]
    }
}
