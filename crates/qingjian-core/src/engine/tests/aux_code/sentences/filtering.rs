//! 本地整句与词库候选共同筛选，原候选语义和词码兼容性保持一致。

use super::{KEYS, candidates, filter, fixture};
use crate::{AuxMatchMode, CandidateKind};

#[test]
fn a_character_inside_an_existing_sentence_filters_the_whole_sentence() {
    for mode in [AuxMatchMode::AnyChar, AuxMatchMode::Difference] {
        let mut engine = fixture(mode);
        let before = candidates(&engine);
        assert!(before.iter().any(|c| c.text == "我想去工原"));
        let original = before.iter().find(|c| c.text == "我想去公园").unwrap();
        assert_eq!(original.kind, CandidateKind::Sentence);
        assert_eq!(original.aux_code.as_deref(), Some("wxqbk"));
        for prefix in ["bs", "ky", "bk", "wxqbk"] {
            let kept = filter(&mut engine, prefix);
            assert_eq!(kept.len(), 1, "{mode:?} {prefix}");
            assert_eq!(kept[0].text, original.text);
            assert_eq!(kept[0].kind, original.kind);
            assert_eq!(kept[0].syllables, original.syllables);
            assert!(engine.sentence_evidence(&kept[0]).is_some());
            assert_eq!(engine.composition().text(), KEYS);
        }
        let kept = filter(&mut engine, "bs");
        assert_eq!(kept[0].aux_hint.as_deref(), Some("公[bs]"));
        for prefix in ["kb", "bb", "bsx"] {
            assert!(filter(&mut engine, prefix).is_empty());
        }
    }
}

#[test]
fn legacy_word_code_mode_still_excludes_composed_sentences() {
    let mut engine = fixture(AuxMatchMode::Word);
    assert!(
        candidates(&engine)
            .iter()
            .any(|c| c.kind == CandidateKind::Sentence)
    );
    assert!(filter(&mut engine, "bs").is_empty());
    engine.set_aux_match_mode(AuxMatchMode::AnyChar);
    assert_eq!(candidates(&engine)[0].text, "我想去公园");
}

#[test]
fn enabling_code_display_does_not_change_the_unfiltered_candidate_order() {
    let mut engine = fixture(AuxMatchMode::AnyChar);
    engine.set_aux_show(false);
    let hidden = candidates(&engine);
    assert!(
        hidden
            .iter()
            .all(|c| c.aux_code.is_none() && c.aux_hint.is_none())
    );
    engine.set_aux_show(true);
    let shown = candidates(&engine);
    assert_eq!(
        hidden.iter().map(|c| (&c.text, c.kind)).collect::<Vec<_>>(),
        shown.iter().map(|c| (&c.text, c.kind)).collect::<Vec<_>>()
    );
    let sentence = shown
        .iter()
        .find(|c| c.kind == CandidateKind::Sentence)
        .unwrap();
    assert!(sentence.aux_hint.as_ref().unwrap().contains("公[bs]"));
}
