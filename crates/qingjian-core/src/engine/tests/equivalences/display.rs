//! 候选窗只消解完整双读单元；原键、未完成音节、编辑位置均保留。

use super::{engine, pick};
use crate::{Candidate, CandidateKind, Engine, MarkedKind};
use qingjian_dictionary::{AuxCodeTable, Dictionary};
use std::sync::Arc;

fn fixture() -> Engine {
    let mut engine = engine();
    engine.dictionary = Dictionary::parse("教育\tjiao yu\t9000\n居于\tju yu\t8000\n教育行业\tjiao yu hang ye\t10000\n居于行业\tju yu hang ye\t8000\n教\tjiao\t3000\n居\tju\t2000\n击\tji\t1000\n解\tjie\t1000\n").unwrap();
    engine
}

fn display(engine: &Engine, candidate: &Candidate) -> (String, usize) {
    let (segments, cursor) = engine.candidate_equivalent_preedit(candidate).unwrap();
    (segments.iter().map(|s| s.text.as_str()).collect(), cursor)
}

#[test]
fn the_highlighted_reading_changes_the_window_but_not_the_original_keys() {
    let mut engine = fixture();
    engine.set_shuangpin_raw_preedit(true);
    engine.set_input("jvyuhhye");
    let education = pick(&engine, "教育行业");
    let primary = pick(&engine, "居于行业");
    assert_eq!(display(&engine, &education), ("jiao'yu'hang'ye".into(), 15));
    assert_eq!(display(&engine, &primary), ("ju'yu'hang'ye".into(), 13));
    assert_eq!(display(&engine, &education).0, "jiao'yu'hang'ye");
    assert_eq!(engine.shuangpin_key_preedit().unwrap().0, "jv'yu'hh'ye");
    assert_eq!(engine.take_raw(), "jvyuhhye");
}

#[test]
fn candidate_completion_never_supplies_untyped_syllables_or_letters() {
    let mut engine = fixture();
    engine.set_input("jv");
    assert_eq!(display(&engine, &pick(&engine, "教育")).0, "jiao");
    engine.push('y');
    assert_eq!(display(&engine, &pick(&engine, "教育")).0, "jiao'y");
    engine.set_input("jx");
    engine.backspace();
    let candidate = pick(&engine, "击");
    assert!(engine.candidate_equivalent_preedit(&candidate).is_none());
    assert_eq!(engine.query().unwrap().marked_text(), "j");
}

#[test]
fn auxiliary_segments_and_the_middle_cursor_keep_their_original_scope() {
    let mut engine = fixture();
    engine.set_input("jvyuhhye");
    engine.move_cursor_home();
    engine.move_cursor_right();
    engine.move_cursor_right();
    let selected = pick(&engine, "教");
    assert_eq!(display(&engine, &selected), ("jiao'yu'hang'ye".into(), 4));
    engine.move_cursor_end();
    engine.set_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("教\tab\n居\tcd\n").unwrap(),
    )]);
    engine.set_aux_enabled(true);
    engine.set_aux_match_mode(crate::AuxMatchMode::AnyChar);
    engine.enter_aux();
    engine.push_aux_code('a');
    engine.push_aux_code('b');
    let selected = pick(&engine, "教育行业");
    let (segments, cursor) = engine.candidate_equivalent_preedit(&selected).unwrap();
    assert_eq!(segments.last().unwrap().kind, MarkedKind::AuxCode);
    assert_eq!(display(&engine, &selected).0, "jiao'yu'hang'ye;ab");
    assert_eq!(cursor, 18);
    assert_eq!(engine.composition().text(), "jvyuhhye");
}

#[test]
fn disabled_equivalences_and_non_phonetic_candidates_do_not_relabel_input() {
    let mut engine = fixture();
    engine.set_input("jvyuhhye");
    let candidate = pick(&engine, "教育行业");
    let mut non_phonetic = candidate.clone();
    non_phonetic.kind = CandidateKind::English;
    assert!(engine.candidate_equivalent_preedit(&non_phonetic).is_none());
    let plain = engine
        .shuangpin()
        .unwrap()
        .clone()
        .with_equivalences("")
        .unwrap();
    engine.set_shuangpin_layout(Some(Arc::new(plain)));
    assert!(engine.candidate_equivalent_preedit(&candidate).is_none());
}
