//! 测试控制模型完成时刻。
use crate::sentence::SentenceScorer;
use std::sync::mpsc;
pub(in crate::engine::tests::positioned) struct Gate {
    pub(in crate::engine::tests::positioned) entered: mpsc::Sender<()>,
    pub(in crate::engine::tests::positioned) release: mpsc::Receiver<()>,
}
impl SentenceScorer for Gate {
    fn score(&self, _: &str, _: &str, texts: &[&str]) -> Vec<f64> {
        self.entered.send(()).unwrap();
        self.release.recv().unwrap();
        vec![0.0; texts.len()]
    }
}
