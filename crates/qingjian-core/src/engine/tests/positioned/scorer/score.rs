//! 偏好不满足目标码的读音，用于验证模型不能越过硬约束。
use crate::sentence::SentenceScorer;
pub(in crate::engine::tests::positioned) struct Score;
impl SentenceScorer for Score {
    fn score(&self, _: &str, _: &str, texts: &[&str]) -> Vec<f64> {
        texts
            .iter()
            .map(|text| if text.ends_with('站') { 1000.0 } else { 0.0 })
            .collect()
    }
}
