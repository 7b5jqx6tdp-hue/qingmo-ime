//! 多位置双读、分段暂存/撤销与已有辅码使用同一份实际读音。

use super::{engine, pick};
use crate::dictionary::AuxCodeTable;
use crate::{AuxMatchMode, CandidateKind};
use std::sync::Arc;

#[test]
fn multiple_derived_positions_reach_sentences_aux_and_resolved_feedback() {
    let mut e = engine();
    e.set_input("woqwjv");
    let chosen = pick(&e, "我切角");
    assert_eq!(chosen.kind, CandidateKind::Sentence);
    assert_eq!(chosen.syllables, ["wo", "qie", "jiao"]);
    let feedback = e.resolved_flykey_feedback(&chosen);
    assert_eq!(
        feedback
            .iter()
            .map(|f| (f.keys.as_str(), f.pinyin.as_str()))
            .collect::<Vec<_>>(),
        [("qw", "qie"), ("jv", "jiao")]
    );
    e.set_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("切\tcc\n角\tjj\n恰\tqq\n居\tss\n我\tww\n").unwrap(),
    )]);
    e.set_aux_enabled(true);
    e.set_aux_match_mode(AuxMatchMode::AnyChar);
    e.enter_aux();
    e.push_aux_code('c');
    e.push_aux_code('c');
    assert_eq!(pick(&e, "我切角").syllables, chosen.syllables);
    e.backspace();
    e.backspace();
    e.backspace();
    assert!(!e.in_aux());
    assert_eq!(e.composition().text(), "woqwjv");
    e.set_input("jvyv");
    assert_eq!(
        e.resolved_flykey_feedback(&pick(&e, "居于"))[0].pinyin,
        "ju"
    );
    assert_eq!(
        e.resolved_flykey_feedback(&pick(&e, "教育"))[0].pinyin,
        "jiao"
    );
}

#[test]
fn held_selection_undo_and_later_appended_input_keep_the_actual_learning_key() {
    let mut e = engine();
    e.set_hold_selections(true);
    e.set_input("jvyv");
    assert_eq!(e.commit(&pick(&e, "教")), "");
    assert_eq!(e.learner().choice_weight("jiao", "教"), 0);
    assert!(e.undo_selection());
    assert_eq!(e.composition().text(), "jvyv");
    assert_eq!(e.commit(&pick(&e, "教")), "");
    e.push('j');
    e.push('v');
    assert_eq!(e.commit(&pick(&e, "育")), "");
    assert_eq!(e.commit(&pick(&e, "教")), "教育教");
    assert_eq!(e.learner().choice_weight("jiaoyujiao", "教育教"), 1);
    assert_eq!(e.learner().choice_weight("juyuju", "教育教"), 0);
    assert_eq!(e.learner().typo_count("ju", "jiao"), 0);
}

#[test]
fn explicit_separator_is_consumed_with_the_selected_unit() {
    let mut e = engine();
    e.set_input("jv'jv");
    assert_eq!(e.commit(&pick(&e, "教")), "教");
    assert_eq!(e.composition().text(), "jv");
    assert_eq!(e.commit(&pick(&e, "居")), "居");
    assert_eq!(e.learner().choice_weight("jiaoju", "教居"), 1);
}

#[test]
fn disabling_equivalences_does_not_relabel_an_already_held_reading() {
    let mut e = engine();
    e.set_hold_selections(true);
    e.set_input("jvyv");
    assert_eq!(e.commit(&pick(&e, "教")), "");
    let plain = e
        .shuangpin()
        .unwrap()
        .clone()
        .with_equivalences("")
        .unwrap();
    e.set_shuangpin_layout(Some(Arc::new(plain)));
    assert_eq!(e.commit(&pick(&e, "育")), "教育");
    assert_eq!(e.learner().choice_weight("jiaoyu", "教育"), 1);
    assert_eq!(e.learner().choice_weight("juyu", "教育"), 0);
}

#[test]
fn tab_targets_stay_independent_of_the_extra_readings() {
    let mut e = engine();
    e.set_moqi_short_words(true);
    e.set_moqi_super_two(true);
    e.set_moqi_super_three(true);
    e.set_moqi_super_four(true);
    let with_extra = e.shuangpin().unwrap().clone();
    let without_extra = with_extra.clone().with_equivalences("").unwrap();
    for keys in ["qw", "jv", "qwjv", "jvyv"] {
        e.set_shuangpin_layout(Some(Arc::new(with_extra.clone())));
        e.set_input(keys);
        let expected = e.tab_short_word();
        if let Some(word) = &expected {
            assert!(e.resolved_flykey_feedback(word).is_empty());
        }
        e.set_shuangpin_layout(Some(Arc::new(without_extra.clone())));
        assert_eq!(e.tab_short_word(), expected);
    }
}

#[test]
fn a_now_invalid_candidate_cannot_commit_without_consuming_any_keys() {
    let mut e = engine();
    e.set_input("jvyv");
    let old = pick(&e, "教育");
    let plain = e
        .shuangpin()
        .unwrap()
        .clone()
        .with_equivalences("")
        .unwrap();
    e.set_shuangpin_layout(Some(Arc::new(plain)));
    assert_eq!(e.commit(&old), "");
    assert_eq!(e.composition().text(), "jvyv");
    assert_eq!(e.learner().weight("教育"), 0);
    assert_eq!(e.commit(&pick(&e, "居于")), "居于");
    assert!(e.composition().is_empty());
}

#[test]
fn stale_sentence_cannot_commit_a_valid_first_unit_and_leave_the_rest_behind() {
    let mut e = engine();
    e.set_input("wojvyv");
    let old = pick(&e, "我教育");
    let plain = e
        .shuangpin()
        .unwrap()
        .clone()
        .with_equivalences("")
        .unwrap();
    e.set_shuangpin_layout(Some(Arc::new(plain)));
    assert_eq!(e.commit(&old), "");
    assert_eq!(e.composition().text(), "wojvyv");
}

#[test]
fn sentences_do_not_restore_deleted_units_but_dictionary_words_may_complete_tail() {
    let mut e = engine();
    e.set_input("wojvyv");
    let old = pick(&e, "我教育");
    e.set_input("wo");
    assert_eq!(e.commit(&old), "");
    assert_eq!(e.composition().text(), "wo");
    e.set_input("jv");
    let word = pick(&e, "教育");
    assert_eq!(word.kind, CandidateKind::Chinese);
    assert_eq!(e.commit(&word), "教育");
    assert!(e.composition().is_empty());
}
