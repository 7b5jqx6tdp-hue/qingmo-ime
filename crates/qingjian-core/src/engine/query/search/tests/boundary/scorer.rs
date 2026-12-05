//! 偏好低频但合法的新边界路径，用来区分“没有召回”和“模型没选中”。

use crate::sentence::SentenceScorer;

pub(super) struct Scorer;

impl SentenceScorer for Scorer {
    fn score(&self, _: &str, _: &str, texts: &[&str]) -> Vec<f64> {
        texts
            .iter()
            .map(|text| {
                if *text == "包含这个词" {
                    -1.0
                } else {
                    -100.0
                }
            })
            .collect()
    }
}
