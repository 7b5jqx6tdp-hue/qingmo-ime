//! 移动相邻词边界须保留原路径、真实词典来源和统一评分尺度。

mod scorer;

use crate::ranking::{EntryScore, dynamics::GRAMMAR_FALLBACK};
use crate::sentence::NoLanguageModel;
use crate::{CandidateKind, Engine};
use qingjian_dictionary::Dictionary;

pub(super) fn engine() -> Engine {
    let mut data =
        "包含着\tbao han zhe\t1000000\n包含\tbao han\t500000\n这个词\tzhe ge ci\t100\n包\tbao\t10000\n含这个词\than zhe ge ci\t100\n".to_owned();
    for word in ["歌词", "个词", "各词", "割词", "隔词", "阁词", "格词"] {
        data.push_str(&format!("{word}\tge ci\t900000\n"));
    }
    Engine::new(Dictionary::parse(&data).unwrap()).with_sentence_scorer(
        Box::new(scorer::Scorer),
        Some(1.0),
        None,
        None,
    )
}

#[test]
fn a_lower_frequency_neighbour_boundary_can_enter_the_neural_pool() {
    let mut baseline = engine();
    baseline.set_input("baohanzhegeci");
    assert!(
        !baseline
            .query()
            .unwrap()
            .candidates
            .items
            .iter()
            .any(|c| c.text == "包含这个词")
    );
    let mut candidate = engine().with_search_model(Box::new(NoLanguageModel), "test");
    candidate.set_input("baohanzhegeci");
    let selected = candidate.query().unwrap().candidates.items[0].clone();
    assert_eq!(selected.text, "包含这个词");
    assert_eq!(selected.kind, CandidateKind::Sentence);
    let evidence = candidate.sentence_search_evidence(&selected).unwrap();
    assert_eq!(evidence.source, "相邻词边界补充");
    let expected = EntryScore::new(500000, None).value()
        + EntryScore::new(100, None).value()
        + 2.0 * GRAMMAR_FALLBACK;
    assert!((evidence.baseline_score - expected).abs() < 1e-10);
    assert_eq!(candidate.sentence_evidence(&selected).unwrap().penalty, 0.0);
    assert_eq!(candidate.commit(&selected), "包含这个词");
    assert!(candidate.composition().is_empty());
}

#[test]
fn the_new_boundary_path_remains_available_to_auxiliary_filtering() {
    use crate::AuxMatchMode;
    use qingjian_dictionary::AuxCodeTable;
    use std::sync::Arc;
    let codes = AuxCodeTable::from_pairs([("这".into(), "kk".into())]).unwrap();
    let mut candidate = engine()
        .with_search_model(Box::new(NoLanguageModel), "test")
        .with_aux_codes(vec![Arc::new(codes)]);
    candidate.set_aux_enabled(true);
    candidate.set_aux_match_mode(AuxMatchMode::AnyChar);
    candidate.set_input("baohanzhegeci");
    candidate.query().unwrap();
    candidate.enter_aux();
    candidate.push_aux_code('k');
    candidate.push_aux_code('k');
    let selected = candidate.query().unwrap().candidates.items[0].clone();
    assert_eq!(selected.text, "包含这个词");
    assert_eq!(candidate.commit(&selected), "包含这个词");
    assert!(candidate.composition().is_empty());
}
