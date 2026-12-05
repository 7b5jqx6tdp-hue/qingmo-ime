//! 可控的在途评分，验证单字提交不等待上一轮多字评分。

use crate::sentence::SentenceScorer;
use std::sync::mpsc::{Receiver, Sender};

pub(super) struct Gate {
    pub entered: Sender<()>,

    pub release: Receiver<()>,
}

impl SentenceScorer for Gate {
    fn score(&self, _: &str, _: &str, texts: &[&str]) -> Vec<f64> {
        self.entered.send(()).unwrap();
        self.release.recv().unwrap();
        vec![0.0; texts.len()]
    }
}
