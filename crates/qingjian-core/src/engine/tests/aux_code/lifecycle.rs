//! 新辅码方式仍沿用已有删除、会话、候选选择与提交路径。

use super::filtering::{filter, fixture};
use crate::{AuxMatchMode, CandidateLayout};

#[test]
fn deleting_the_code_restores_candidates_and_plain_pinyin() {
    for mode in [AuxMatchMode::AnyChar, AuxMatchMode::Difference] {
        let mut engine = fixture(mode);
        let before = engine.query().unwrap().candidates.items;
        assert!(filter(&mut engine, "jx").is_empty());
        assert!(engine.backspace());
        assert!(!engine.query().unwrap().candidates.items.is_empty());
        assert!(engine.backspace());
        assert_eq!(
            engine
                .query()
                .unwrap()
                .candidates
                .items
                .iter()
                .map(|c| &c.text)
                .collect::<Vec<_>>(),
            before.iter().map(|c| &c.text).collect::<Vec<_>>()
        );
        assert!(engine.in_aux());
        assert!(engine.backspace());
        assert!(!engine.in_aux());
        assert_eq!(engine.composition().text(), "uiji");
        assert_eq!(engine.query().unwrap().candidates.items, before);
    }
}

#[test]
fn selection_commits_text_and_preserves_phonetic_learning_keys() {
    let mut engine = fixture(AuxMatchMode::Difference);
    let items = filter(&mut engine, "k");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].text, "诗记");
    assert_eq!(engine.commit(&items[0]), "诗记");
    assert!(!engine.in_aux());
    assert!(engine.composition().is_empty());
    let last = engine.recent_commits.last().unwrap();
    assert_eq!(last.text, "诗记");
    assert_eq!(last.input, "shiji");
}

#[test]
fn the_same_filtered_list_drives_paging_and_numeric_selection() {
    let mut engine = fixture(AuxMatchMode::AnyChar);
    let items = filter(&mut engine, "s");
    let layout = CandidateLayout::new(items, 2, 0);
    assert_eq!(layout.pages(), 2);
    let page = layout.page(1);
    let selected = page[0].candidate().unwrap();
    assert_eq!(selected.text, "诗集册");
    assert_eq!(engine.commit(selected), "诗集册");
}

#[test]
fn switching_back_to_word_mode_keeps_the_code_and_legacy_meaning() {
    let mut engine = fixture(AuxMatchMode::Difference);
    filter(&mut engine, "sj");
    engine.set_aux_match_mode(AuxMatchMode::Word);
    let items = engine.query().unwrap().candidates.items;
    assert_eq!(items[0].text, "诗集");
    assert_eq!(items[0].aux_code.as_deref(), Some("sj"));
    assert!(items[0].aux_hint.is_none());
    assert_eq!(engine.aux_code(), "sj");
    engine.clear_aux();
    engine.set_aux_enabled(false);
    assert!(!engine.aux_trigger(';'));
    assert!(
        engine
            .query()
            .unwrap()
            .candidates
            .items
            .iter()
            .all(|c| c.aux_hint.is_none() && c.aux_code.is_none())
    );
}
