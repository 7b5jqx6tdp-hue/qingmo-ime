//! 辅助词序故意偏好站字。
use crate::sentence::LanguageModel;
pub(in crate::engine::tests::positioned) struct Order;
impl LanguageModel for Order {
    fn log_prob(&self, _: Option<&str>, word: &str) -> Option<f64> {
        Some(if word == "站" { 100.0 } else { 0.0 })
    }
}
