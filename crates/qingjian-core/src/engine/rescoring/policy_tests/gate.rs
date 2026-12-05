//! 可由测试控制返回时机的模型。

use crate::sentence::SentenceScorer;
use std::sync::mpsc;

pub(super) struct Gate {
    pub(super) entered: mpsc::Sender<()>,

    pub(super) released: mpsc::Receiver<()>,
}

impl SentenceScorer for Gate {
    fn score(&self, _: &str, _: &str, texts: &[&str]) -> Vec<f64> {
        self.entered.send(()).unwrap();
        self.released.recv().unwrap();
        vec![0.0; texts.len()]
    }
}
