//! 全拼组句应保留其他合法切分，不能把正常边界当成敲错来学习。

use crate::{CandidateKind, Engine};
use qingjian_dictionary::Dictionary;

fn engine() -> Engine {
    Engine::new(
        Dictionary::parse(
            "的\tde\t100000\n内容\tnei rong\t100000\n扽\tden\t100\n欸\tei\t100\n容\trong\t100\n",
        )
        .unwrap(),
    )
}

#[test]
fn a_valid_alternate_segmentation_is_not_an_artificial_typo() {
    let mut engine = engine();
    engine.set_input("deneirong");
    let query = engine.query().unwrap();
    let first = &query.candidates.items[0];
    assert_eq!(first.text, "的内容");
    assert_eq!(first.kind, CandidateKind::Sentence);
    assert_eq!(engine.sentence_evidence(first).unwrap().penalty, 0.0);
    assert_eq!(query.segmentations[0].joined(" "), "de nei rong");
    assert_eq!(engine.commit(first), "的内容");
    assert!(engine.composition().is_empty());
}

#[test]
fn explicit_boundaries_are_not_silently_joined() {
    let mut engine = engine();
    engine.set_input("den'ei'rong");
    let query = engine.query().unwrap();
    assert_eq!(query.segmentations[0].joined(" "), "den ei rong");
    for candidate in query
        .candidates
        .items
        .iter()
        .filter(|candidate| candidate.text == "的内容")
    {
        assert!(engine.sentence_evidence(candidate).unwrap().penalty > 0.0);
    }
}

#[test]
fn an_alternate_sentence_remains_filterable_by_its_actual_characters() {
    use crate::AuxMatchMode;
    use qingjian_dictionary::AuxCodeTable;
    use std::sync::Arc;
    let codes = AuxCodeTable::from_pairs([("内".into(), "kk".into())]).unwrap();
    let mut engine = engine().with_aux_codes(vec![Arc::new(codes)]);
    engine.set_aux_enabled(true);
    engine.set_aux_match_mode(AuxMatchMode::AnyChar);
    engine.set_input("deneirong");
    engine.query().unwrap();
    engine.enter_aux();
    engine.push_aux_code('k');
    engine.push_aux_code('k');
    let candidate = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(candidate.text, "的内容");
    assert_eq!(engine.sentence_evidence(&candidate).unwrap().penalty, 0.0);
    assert_eq!(engine.commit(&candidate), "的内容");
    assert!(engine.composition().is_empty());
}
