//! 记录每条文本实际得到的模型条件，缺失条件不能靠相同文本的缓存掩盖。

use crate::sentence::SentenceScorer;
use std::sync::{Arc, Mutex};

type Calls = Arc<Mutex<Vec<(String, Vec<String>)>>>;

pub(super) struct KeyedScorer {
    pub calls: Calls,

    pub reject_derived: bool,
}

impl SentenceScorer for KeyedScorer {
    fn score(&self, _context: &str, keys: &str, texts: &[&str]) -> Vec<f64> {
        self.calls
            .lock()
            .unwrap()
            .push((keys.into(), texts.iter().map(|s| (*s).into()).collect()));
        if self.reject_derived && keys == "woqiejiao" {
            return vec![f64::NAN; texts.len()];
        }
        texts
            .iter()
            .map(|text| {
                if (*text == "我切角" && keys == "woqiejiao")
                    || (*text == "我恰居" && keys == "woqiaju")
                {
                    10.0
                } else {
                    -100.0
                }
            })
            .collect()
    }
}
