//! 可偏好额外路径，也可模拟评分失败。

use crate::sentence::SentenceScorer;

pub(super) struct Scorer(pub bool);

impl SentenceScorer for Scorer {
    fn score(&self, _: &str, _: &str, texts: &[&str]) -> Vec<f64> {
        if !self.0 {
            return Vec::new();
        }
        texts
            .iter()
            .map(|text| {
                if *text == "喔翔去吃" {
                    -1.0
                } else {
                    -100.0
                }
            })
            .collect()
    }
}
