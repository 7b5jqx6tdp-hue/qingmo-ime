//! N-best 必须保留前半句差异，不能只提供最后一个词的同音备选。

use crate::sentence::{NoLanguageModel, Personal, SpanCache};
use qingjian_dictionary::{Dictionary, SyllablePattern};

#[test]
fn alternate_prefix_survives_a_shared_final_word() {
    let dictionary =
        Dictionary::parse("我\two\t1000000\n窝\two\t100000\n去\tqu\t1000000\n趣\tqu\t1000\n")
            .unwrap();
    let patterns = vec![
        vec![SyllablePattern::complete("wo")],
        vec![SyllablePattern::complete("qu")],
    ];
    let paths = super::convert_paths(
        &[&dictionary],
        &patterns,
        false,
        4,
        &NoLanguageModel,
        Personal::NONE,
        |_, _| None,
        |_, _| 0.0,
        &mut SpanCache::default(),
    );
    assert_eq!(paths[0].text, "我去");
    assert_eq!(paths[1].text, "窝去");
    assert_eq!(paths.len(), 4);
}

#[test]
fn repeated_segmentations_do_not_fill_the_multisentence_beam() {
    let text: Vec<char> = "甲乙丙丁戊己庚辛壬癸子丑".chars().collect();
    let syllables = [
        "jia", "yi", "bing", "ding", "wu", "ji", "geng", "xin", "ren", "gui", "zi", "chou",
    ];
    let mut rows = String::new();
    for start in 0..text.len() {
        for end in start + 1..=text.len().min(start + 3) {
            let word: String = text[start..end].iter().collect();
            rows.push_str(&format!(
                "{}\t{}\t1000000\n",
                word,
                syllables[start..end].join(" ")
            ));
        }
    }
    rows.push_str("假\tjia\t100\n");
    let dictionary = Dictionary::parse(&rows).unwrap();
    let positions = syllables
        .iter()
        .map(|s| vec![SyllablePattern::complete(s)])
        .collect::<Vec<_>>();
    let paths = super::convert_paths(
        &[&dictionary],
        &positions,
        false,
        6,
        &NoLanguageModel,
        Personal::NONE,
        |_, _| None,
        |_, _| 0.0,
        &mut SpanCache::default(),
    );
    assert_eq!(
        paths.len(),
        2,
        "two distinct texts exist despite many word boundaries"
    );
    assert_eq!(paths[0].text, "甲乙丙丁戊己庚辛壬癸子丑");
    assert_eq!(paths[1].text, "假乙丙丁戊己庚辛壬癸子丑");
}
