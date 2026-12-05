//! 前几条路径不能只换句首字：后面的低频同音词也应获得有界的重排机会。

mod dictionary;
mod model;
mod retention;
mod scorer;

use crate::sentence::NoLanguageModel;
use crate::{CandidateKind, Engine};
use qingjian_dictionary::Dictionary;

fn engine(scoring: bool) -> Engine {
    let mut text =
        "想\txiang\t1000000\n在比较\tzai bi jiao\t16000\n再比较\tzai bi jiao\t100\n".to_owned();
    for (word, frequency) in [
        ("我", 1000000),
        ("窝", 900000),
        ("卧", 800000),
        ("握", 700000),
        ("沃", 600000),
        ("喔", 500000),
    ] {
        text.push_str(&format!("{word}\two\t{frequency}\n"));
    }
    Engine::new(Dictionary::parse(&text).unwrap()).with_sentence_scorer(
        Box::new(scorer::Scorer(scoring, "我想再比较")),
        Some(0.75),
        None,
        None,
    )
}

#[test]
fn a_same_boundary_word_not_in_the_nbest_pool_can_be_rescored() {
    let mut baseline = engine(true);
    baseline.set_input("woxiangzaibijiao");
    assert!(
        !baseline
            .query()
            .unwrap()
            .candidates
            .items
            .iter()
            .any(|c| c.text == "我想再比较")
    );
    let mut expanded = engine(true).with_search_model(Box::new(NoLanguageModel), "test");
    expanded.set_input("woxiangzaibijiao");
    let selected = expanded.query().unwrap().candidates.items[0].clone();
    assert_eq!(selected.text, "我想再比较");
    assert_eq!(selected.kind, CandidateKind::Sentence);
    assert_eq!(
        expanded.sentence_search_evidence(&selected).unwrap().source,
        "同音词替换补充"
    );
    assert_eq!(expanded.commit(&selected), "我想再比较");
    assert!(expanded.composition().is_empty());
}

#[test]
fn missing_scores_preserve_the_original_first_choice() {
    let mut expanded = engine(false).with_search_model(Box::new(NoLanguageModel), "test");
    expanded.set_input("woxiangzaibijiao");
    assert_eq!(
        expanded.query().unwrap().candidates.items[0].text,
        "我想在比较"
    );
}

#[test]
fn replacement_paths_keep_the_same_reading_and_static_scoring_scale() {
    use crate::ranking::{EntryScore, dynamics::GRAMMAR_FALLBACK};
    use qingjian_dictionary::SyllablePattern;
    let engine = engine(true);
    let patterns = ["wo", "xiang", "zai", "bi", "jiao"].map(SyllablePattern::complete);
    let original = engine.raw_sentence_paths(&patterns, false, false, 3);
    let backup = original.clone();
    let proposed = engine.replacement_sentence_paths(&original);
    assert_eq!(original, backup);
    assert!(!proposed.is_empty() && proposed.len() <= 6);
    for path in &proposed {
        assert!(original.iter().take(2).any(|base| {
            path.syllables == base.syllables
                && path.words.len() == base.words.len()
                && path
                    .words
                    .iter()
                    .zip(&base.words)
                    .filter(|(a, b)| a.text != b.text)
                    .count()
                    == 1
        }));
        assert!(path.rescore.is_none() && !path.altered() && !path.has_placeholder());
    }
    let target = proposed.iter().find(|p| p.text == "我想再比较").unwrap();
    let expected = 2.0 * EntryScore::new(1000000, None).value()
        + EntryScore::new(100, None).value()
        + 3.0 * GRAMMAR_FALLBACK;
    assert!((target.score - expected).abs() < 1e-10);
    assert!((target.static_score - expected).abs() < 1e-10);
}

#[test]
fn a_search_proposal_can_use_a_complete_equivalent_flykey_reading() {
    use crate::ShuangpinScheme;
    use crate::shuangpin::MOQI_ZIRANMA_EQUIVALENCES;
    use std::sync::Arc;
    let mut data =
        "恰换\tqia huan\t1000000\n切换\tqie huan\t100\n测试\tce shi\t1000000\n".to_owned();
    for (word, frequency) in [
        ("我", 1000000),
        ("窝", 900000),
        ("卧", 800000),
        ("握", 700000),
        ("沃", 600000),
        ("喔", 500000),
    ] {
        data.push_str(&format!("{word}\two\t{frequency}\n"));
    }
    let layout = ShuangpinScheme::Ziranma
        .layout()
        .clone()
        .with_equivalences(MOQI_ZIRANMA_EQUIVALENCES)
        .unwrap();
    let mut engine = Engine::new(Dictionary::parse(&data).unwrap())
        .with_sentence_scorer(
            Box::new(scorer::Scorer(true, "喔切换测试")),
            Some(1.0),
            None,
            None,
        )
        .with_search_model(Box::new(model::Model), "equivalent-test");
    engine.set_shuangpin_layout(Some(Arc::new(layout)));
    engine.set_input("woqwhrceui");
    let selected = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(selected.text, "喔切换测试");
    assert_eq!(selected.syllables, ["wo", "qie", "huan", "ce", "shi"]);
    assert_eq!(
        engine.sentence_search_evidence(&selected).unwrap().source,
        "equivalent-test"
    );
    assert_eq!(engine.commit(&selected), "喔切换测试");
    assert!(engine.composition().is_empty());
    engine.set_shuangpin_layout(Some(Arc::new(ShuangpinScheme::Ziranma.layout().clone())));
    engine.set_input("woqwhrceui");
    assert!(
        !engine
            .query()
            .unwrap()
            .candidates
            .items
            .iter()
            .any(|c| c.text == "喔切换测试")
    );
}

#[test]
fn an_async_replacement_preserves_visible_receipts_and_can_be_disabled() {
    use std::time::{Duration, Instant};
    let mut engine = engine(true)
        .with_async_sentence_scorer(
            Box::new(scorer::Scorer(true, "我想再比较")),
            Some(0.75),
            None,
            None,
        )
        .with_search_model(Box::new(NoLanguageModel), "test");
    engine.configure_neural(0.75, false, Duration::from_secs(2));
    engine.set_input("woxiangzaibijiao");
    let before = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(before.text, "我想在比较");
    assert!(engine.request_rescoring());
    let start = Instant::now();
    while !engine.poll_rescoring() {
        assert!(start.elapsed() < Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(1));
    }
    let selected = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(selected.text, "我想再比较");
    engine.set_search_model(None, "");
    assert_eq!(engine.commit(&selected), "我想再比较");
    assert!(engine.composition().is_empty());
}
