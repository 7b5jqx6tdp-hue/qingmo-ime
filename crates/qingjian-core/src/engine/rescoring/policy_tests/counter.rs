//! 记录补句调用次数的模型。

use crate::sentence::SentenceScorer;
use std::sync::{Arc, Mutex};

pub(super) struct Counter(pub(super) Arc<Mutex<usize>>, pub(super) f64);

impl SentenceScorer for Counter {
    fn score(&self, _: &str, _: &str, texts: &[&str]) -> Vec<f64> {
        vec![self.1; texts.len()]
    }
    fn generate(&self, _: &str, _: usize, _: usize) -> Vec<String> {
        *self.0.lock().unwrap() += 1;
        vec!["模型补句".into()]
    }
}
