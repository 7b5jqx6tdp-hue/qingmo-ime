//! 相同前缀文本但末词不同，未来的上下文评分可能不同，不能提前合并。

use crate::sentence::{LanguageModel, Personal, SpanCache};
use qingjian_dictionary::{Dictionary, SyllablePattern};

struct TailModel;

impl LanguageModel for TailModel {
    fn log_prob(&self, previous: Option<&str>, word: &str) -> Option<f64> {
        Some(if word == "丙" && previous != Some("乙") {
            -100.0
        } else {
            0.0
        })
    }
}

#[test]
fn equivalent_text_with_a_different_last_word_keeps_its_transition_context() {
    let dictionary = Dictionary::parse(
        "甲乙\tjia yi\t1000000\n甲\tjia\t1000000\n乙\tyi\t1000000\n丙\tbing\t1000000\n",
    )
    .unwrap();
    let positions = ["jia", "yi", "bing"].map(|s| vec![SyllablePattern::complete(s)]);
    let paths = super::convert_paths(
        &[&dictionary],
        &positions,
        false,
        2,
        &TailModel,
        Personal::NONE,
        |_, _| None,
        |_, _| 0.0,
        &mut SpanCache::default(),
    );
    assert_eq!(paths[0].text, "甲乙丙");
    assert_eq!(
        paths[0]
            .words
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>(),
        ["甲", "乙", "丙"]
    );
}
