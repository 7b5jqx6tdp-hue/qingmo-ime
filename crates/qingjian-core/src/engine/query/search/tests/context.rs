//! 辅助搜索可主动找出低频前缀，但不能直接支配最终得分。

use crate::sentence::LanguageModel;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

pub(super) struct ContextModel(pub Arc<AtomicUsize>);

impl LanguageModel for ContextModel {
    fn log_prob(&self, previous: Option<&str>, word: &str) -> Option<f64> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Some(
            if matches!(
                (previous, word),
                (None, "喔") | (Some("喔"), "翔") | (Some("翔"), "去") | (Some("去"), "吃")
            ) {
                0.0
            } else {
                -100.0
            },
        )
    }
}
