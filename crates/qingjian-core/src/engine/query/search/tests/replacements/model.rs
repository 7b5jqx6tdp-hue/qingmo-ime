//! 强制召回一条采用合法副读音的路径，用来验证准入而非最终排序。

use crate::sentence::LanguageModel;

pub(super) struct Model;

impl LanguageModel for Model {
    fn log_prob(&self, previous: Option<&str>, word: &str) -> Option<f64> {
        Some(
            if matches!(
                (previous, word),
                (None, "喔") | (Some("喔"), "切换") | (Some("切换"), "测试")
            ) {
                0.0
            } else {
                -100.0
            },
        )
    }
}
