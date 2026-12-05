//! 任意字与差异字筛选：码的含义、候选组和稳定次序。

use crate::{AuxHintMode, AuxMatchMode, Candidate, Engine, ShuangpinScheme};
use qingjian_dictionary::{AuxCodeTable, AuxHintedTable, AuxWordRules, Dictionary};
use std::sync::Arc;

pub(super) fn fixture(mode: AuxMatchMode) -> Engine {
    let dictionary =
        Dictionary::parse("诗集\tshi ji\t9000\n诗记\tshi ji\t8000\n诗集册\tshi ji ce\t7000\n")
            .unwrap();
    let table = AuxCodeTable::parse("诗\tsy\n集\tjz\n集\tzz\n记\tkj\n册\tce\n")
        .unwrap()
        .with_word_rules(AuxWordRules::parse([(2, "AaBa"), (3, "AaBaCa")]).unwrap());
    let mut table = AuxHintedTable::new(table);
    table.set_hints("集\tjz\t隹木\t隹木\n").unwrap();
    let mut engine = Engine::new(dictionary).with_aux_codes(vec![Arc::new(table)]);
    engine.set_aux_enabled(true);
    engine.set_aux_match_mode(mode);
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine.set_input("uiji");
    engine
}

pub(super) fn filter(engine: &mut Engine, code: &str) -> Vec<Candidate> {
    engine.clear_aux();
    engine.enter_aux();
    for key in code.chars() {
        assert!(engine.push_aux_code(key));
    }
    engine.query().unwrap().candidates.items
}

fn texts(items: &[Candidate]) -> Vec<&str> {
    items.iter().map(|i| i.text.as_str()).collect()
}

#[test]
fn internal_character_can_select_a_word_without_a_word_code_prefix() {
    let mut engine = fixture(AuxMatchMode::Word);
    assert!(filter(&mut engine, "j").is_empty());
    engine.set_aux_match_mode(AuxMatchMode::AnyChar);
    let items = engine.query().unwrap().candidates.items;
    assert_eq!(texts(&items), ["诗集", "诗集册"]);
    assert_eq!(items[0].aux_code.as_deref(), Some("jz"));
    assert_eq!(items[0].aux_hint.as_deref(), Some("集[jz]"));
    assert_eq!(engine.aux_code(), "j");
    assert_eq!(engine.composition().text(), "uiji");
}

#[test]
fn differing_position_hits_exclude_other_lengths_and_shared_position_hits() {
    let mut engine = fixture(AuxMatchMode::Difference);
    let items = filter(&mut engine, "j");
    assert_eq!(texts(&items), ["诗集"]);
    // 诗是两个二字候选的共同字，不在差异位；无差异位命中后回退任意字。
    let items = filter(&mut engine, "s");
    assert_eq!(texts(&items), ["诗集", "诗记", "诗集册"]);
    // 独有的三字扩展也仍能通过回退找到。
    assert_eq!(texts(&filter(&mut engine, "c")), ["诗集册"]);
}

#[test]
fn whole_character_prefix_and_multiple_character_initials_are_both_supported() {
    let mut engine = fixture(AuxMatchMode::AnyChar);
    assert_eq!(texts(&filter(&mut engine, "jz")), ["诗集", "诗集册"]);
    let items = filter(&mut engine, "sj");
    assert_eq!(texts(&items), ["诗集", "诗集册"]);
    assert_eq!(items[0].aux_code.as_deref(), Some("sj"));
    assert_eq!(items[0].aux_hint.as_deref(), Some("诗[sy] · 集[jz]"));
    for absent in ["js", "ss", "sjx"] {
        assert!(filter(&mut engine, absent).is_empty(), "{absent}");
    }
    // 第三位既不忽略，也不把同一个字重复使用。
    assert_eq!(texts(&filter(&mut engine, "sjc")), ["诗集册"]);
    assert_eq!(texts(&filter(&mut engine, "z")), ["诗集", "诗集册"]);
}

#[test]
fn hints_use_the_matching_code_and_disabled_decomposition_does_not_leak() {
    let mut engine = fixture(AuxMatchMode::AnyChar);
    engine.set_aux_hint_mode(AuxHintMode::Full);
    assert!(
        filter(&mut engine, "j")[0]
            .aux_hint
            .as_ref()
            .unwrap()
            .contains("隹木")
    );
    assert!(
        !filter(&mut engine, "z")[0]
            .aux_hint
            .as_ref()
            .unwrap()
            .contains("隹木")
    );
    engine.set_aux_hint_mode(AuxHintMode::Off);
    assert!(
        !filter(&mut engine, "j")[0]
            .aux_hint
            .as_ref()
            .unwrap()
            .contains("隹木")
    );
}

#[test]
fn displayed_word_hints_are_usable_single_character_codes_and_leave_order_unchanged() {
    let mut engine = fixture(AuxMatchMode::Difference);
    let before = engine.query().unwrap().candidates.items;
    assert!(before.iter().all(|c| c.aux_hint.is_none()));
    engine.set_aux_show(true);
    let after = engine.query().unwrap().candidates.items;
    assert_eq!(texts(&before), texts(&after));
    assert_eq!(after[0].aux_hint.as_deref(), Some("诗[sy] 集[jz]"));
    assert_eq!(after[0].aux_code.as_deref(), Some("sj"));
    assert_eq!(after[2].aux_code.as_deref(), Some("sjc"));
    // 正常输入先提示组合首码；照着输入后仍经原筛选路径选到同一词。
    let combined = after[0].aux_code.as_ref().unwrap();
    assert!(
        filter(&mut engine, combined)
            .iter()
            .any(|c| c.text == "诗集")
    );
    assert_eq!(texts(&filter(&mut engine, "jz")), ["诗集"]);
    engine.set_aux_codes(vec![Arc::new(AuxCodeTable::parse("诗\tsy\n").unwrap())]);
    let partial = engine.query().unwrap().candidates.items;
    assert_eq!(partial[0].aux_hint.as_deref(), Some("诗[sy]"));
    assert!(partial[0].aux_code.is_none());
}

#[test]
fn single_candidate_and_identical_text_groups_fall_back_without_guessing_syllables() {
    let dictionary = Dictionary::parse("𠮷集\tshi ji\t9000\n").unwrap();
    let mut engine = Engine::new(dictionary).with_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("𠮷\txy\n集\tjz\n").unwrap(),
    )]);
    engine.set_aux_match_mode(AuxMatchMode::Difference);
    engine.set_input("shiji");
    let items = filter(&mut engine, "j");
    assert_eq!(texts(&items), ["𠮷集"]);
    assert_eq!(items[0].aux_hint.as_deref(), Some("集[jz]"));
}
