//! 为遗漏的同音词路径打高分，模拟可辨别该词的字符模型。

use crate::sentence::SentenceScorer;

pub(super) struct Scorer(pub bool, pub &'static str);

impl SentenceScorer for Scorer {
    fn score(&self, _: &str, _: &str, texts: &[&str]) -> Vec<f64> {
        if !self.0 {
            return Vec::new();
        }
        texts
            .iter()
            .map(|text| if *text == self.1 { -1.0 } else { -100.0 })
            .collect()
    }
}
