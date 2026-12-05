//! 硬约束必须在词项截断与可靠整词判断之前参与。
use super::*;
use crate::CandidateKind;
use qingjian_dictionary::Dictionary;

#[test]
fn positions_and_single_character_semantics() {
    let mut e = engine();
    e.apply_positioned_aux_at(2, "d").unwrap();
    e.apply_positioned_aux_at(3, "u").unwrap();
    let words = texts(&e);
    assert!(words.contains(&"开法展".into()), "{words:?}");
    assert!(words.iter().all(|w| w.starts_with("开法展")));
    e.apply_positioned_aux_at(2, "a").unwrap();
    assert!(texts(&e).is_empty());
}

#[test]
fn rejected_reliable_word_does_not_block_sentence() {
    let mut e = engine();
    assert_eq!(texts(&e)[0], "开发站");
    e.apply_positioned_aux_at(3, "u").unwrap();
    let words = texts(&e);
    assert!(
        words.contains(&"开展展".into()) || words.contains(&"开发展".into()),
        "{words:?}"
    );
    assert!(!words.contains(&"开发站".into()));
}

#[test]
fn recovers_below_original_lattice_cut_without_frequency_change() {
    let mut e = engine();
    // 第七个同音字在原格子的六条截断之外。
    e.set_dictionary(Dictionary::parse("甲\tkai\t900\n乙\tkai\t800\n丙\tkai\t700\n丁\tkai\t600\n戊\tkai\t500\n己\tkai\t400\n开\tkai\t1\n发\tfa\t100\n展\tzhan\t100\n").unwrap());
    let before = e.query().unwrap();
    assert!(
        !before
            .candidates
            .items
            .iter()
            .any(|c| c.kind == CandidateKind::Sentence && c.text == "开发展")
    );
    e.apply_positioned_aux_at(1, "ac").unwrap();
    assert!(texts(&e).contains(&"开发展".into()));
    e.apply_positioned_aux_at(1, "").unwrap();
    let after = e.query().unwrap();
    assert_eq!(before.candidates.items, after.candidates.items);
}

#[test]
fn stale_candidate_and_foreign_candidates_cannot_commit() {
    let mut e = engine();
    let old = e.query().unwrap().candidates.items[0].clone();
    e.apply_positioned_aux_at(3, "u").unwrap();
    assert!(e.commit(&old).is_empty());
    e.query().unwrap();
    assert!(e.commit(&old).is_empty());
    assert_eq!(e.composition().text(), "klfavj");
}

#[test]
fn enabled_but_unused_matches_disabled_candidates() {
    let mut e = engine();
    for input in ["kl", "klfa", "klfavj", "jvyv", "woxdqugsyr"] {
        e.set_input(input);
        e.set_positioned_aux(false);
        let baseline = e.query().unwrap().candidates.items;
        e.set_positioned_aux(true);
        assert_eq!(e.query().unwrap().candidates.items, baseline, "{input}");
    }
}

#[test]
fn changing_auxiliary_tables_invalidates_filtered_lattice_cache() {
    let mut e = engine();
    e.set_dictionary(
        Dictionary::parse("开\tkai\t100\n发\tfa\t100\n展\tzhan\t100\n站\tzhan\t200\n").unwrap(),
    );
    e.apply_positioned_aux_at(3, "u").unwrap();
    assert!(texts(&e).contains(&"开发展".into()));
    e.set_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("展\tly\n站\tuc\n").unwrap(),
    )]);
    e.apply_positioned_aux_at(3, "u").unwrap();
    assert!(texts(&e).contains(&"开发站".into()));
}
