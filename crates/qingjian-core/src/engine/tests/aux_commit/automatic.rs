//! 满码不能由前缀、当前页或某张词库的局部唯一性代替。

use super::{MODES, displayed, engine, input};
use crate::engine::tests::MemoryLogger;
use crate::{InputLogEntry, ShuangpinScheme};
use qingjian_dictionary::{AuxCodeTable, Dictionary};
use std::sync::{Arc, Mutex};

#[test]
fn default_off_then_explicit_full_code_commits_once_with_canonical_reading() {
    let entries = Arc::new(Mutex::new(Vec::new()));
    let mut e = engine().with_input_logger(Box::new(MemoryLogger(entries.clone())));
    input(&mut e, "ac");
    assert!(e.commit_unique_aux().is_none());
    e.set_aux_commit_rules(true, false);
    assert_eq!(e.commit_unique_aux().as_deref(), Some("开"));
    assert!(e.commit_unique_aux().is_none());
    let entries = entries.lock().unwrap();
    let commits: Vec<_> = entries
        .iter()
        .filter_map(|row| match row {
            InputLogEntry::Commit(c) => Some(c),
            _ => None,
        })
        .collect();
    assert_eq!(commits.len(), 1);
    assert_eq!(commits[0].pinyin, "kai");
    assert_eq!(commits[0].intent, Some(crate::CommitIntent::Explicit));
    assert!(e.composition().is_empty());
}

#[test]
fn all_three_matching_modes_support_the_same_exact_single_character() {
    for mode in MODES {
        let mut e = engine();
        e.set_aux_match_mode(mode);
        e.set_aux_commit_rules(true, false);
        input(&mut e, "a");
        assert!(e.commit_unique_aux().is_none());
        e.push_aux_code('c');
        assert_eq!(e.commit_unique_aux().as_deref(), Some("开"));
    }
}

#[test]
fn an_exact_short_code_with_a_longer_continuation_is_not_terminal() {
    let mut e = engine();
    e.set_aux_commit_rules(true, false);
    e.set_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("开\ta\n开\tac\n").unwrap(),
    )]);
    input(&mut e, "a");
    assert!(e.commit_unique_aux().is_none());
    e.push_aux_code('c');
    assert_eq!(e.commit_unique_aux().as_deref(), Some("开"));
}

#[test]
fn another_homophones_longer_code_prevents_early_commit() {
    let mut e = engine();
    e.set_aux_commit_rules(true, true);
    e.set_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("开\tac\n凯\tacd\n").unwrap(),
    )]);
    input(&mut e, "ac");
    let first = displayed(&e);
    assert!(e.commit_aux_top(&first, 'f').is_none());
    assert!(e.commit_unique_aux().is_none());
    assert_eq!(e.composition().text(), "kl");
}

#[test]
fn all_dictionaries_participate_and_duplicate_text_is_not_ambiguity() {
    let mut e = engine();
    e.set_aux_commit_rules(true, false);
    e.set_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("开\tac\n凯\tac\n").unwrap(),
    )]);
    e.set_dictionary(Dictionary::parse("开\tkai\t1000\n").unwrap());
    e.set_extra_dictionaries(vec![Dictionary::parse("凯\tkai\t1\n").unwrap()]);
    input(&mut e, "ac");
    assert!(e.commit_unique_aux().is_none());
    e.set_extra_dictionaries(vec![Dictionary::parse("开\tkai\t1\n").unwrap()]);
    assert_eq!(e.commit_unique_aux().as_deref(), Some("开"));
}

#[test]
fn traditional_output_and_nonambiguous_flykey_keep_original_alignment() {
    let mut e = engine();
    e.set_aux_commit_rules(true, false);
    e.set_traditional_mode(true);
    input(&mut e, "ac");
    assert_eq!(e.commit_unique_aux().as_deref(), Some("開"));
    e.set_dictionary(Dictionary::parse("颜\tyan\t100\n").unwrap());
    e.set_aux_codes(vec![Arc::new(AuxCodeTable::parse("颜\tip\n").unwrap())]);
    let layout = ShuangpinScheme::Ziranma
        .layout()
        .clone()
        .with_flykeys(crate::shuangpin::MOQI_ZIRANMA_FLYKEYS)
        .unwrap();
    e.set_shuangpin_layout(Some(Arc::new(layout)));
    e.set_input("yq");
    e.enter_aux();
    e.push_aux_code('i');
    e.push_aux_code('p');
    assert_eq!(e.commit_unique_aux().as_deref(), Some("顏"));
}
