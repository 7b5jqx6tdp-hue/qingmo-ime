//! 码段属于输入会话；暂停、恢复和显式丢弃不能把筛选带给另一个输入框。

use super::aux_engine;
use crate::EngineSession;

#[test]
fn suspended_auxiliary_input_is_restored_only_with_its_own_composition() {
    for code in ["", "k", "kf"] {
        let mut engine = aux_engine();
        engine.set_input("kaifa");
        engine.enter_aux();
        for c in code.chars() {
            engine.push_aux_code(c);
        }
        let before = engine.query().unwrap();
        let mut saved = EngineSession::default();
        engine.swap_session(&mut saved);
        assert!(engine.composition().is_empty());
        assert!(!engine.in_aux(), "fresh session inherited {code:?}");
        engine.set_input("kaifa");
        assert!(!engine.in_aux());
        let plain = engine.query().unwrap();
        assert!(!plain.marked_text().contains(';'));
        engine.swap_session(&mut saved);
        assert!(engine.in_aux());
        assert_eq!(engine.aux_code(), code);
        assert_eq!(engine.query().unwrap().marked_text(), before.marked_text());
        assert_eq!(
            engine.query().unwrap().candidates.items,
            before.candidates.items
        );
        engine.swap_session(&mut saved);
        assert!(!engine.in_aux());
        assert_eq!(engine.query().unwrap().marked_text(), plain.marked_text());
    }
}

#[test]
fn discarding_current_input_also_discards_the_auxiliary_segment() {
    let mut engine = aux_engine();
    engine.set_input("kaifa");
    engine.enter_aux();
    engine.push_aux_code('k');
    engine.discard_input();
    assert!(engine.composition().is_empty());
    assert!(!engine.in_aux());
    engine.set_input("kaifa");
    assert!(!engine.query().unwrap().marked_text().contains(';'));
}

#[test]
fn discarding_suspended_input_cannot_restore_an_orphaned_auxiliary_segment() {
    let mut engine = aux_engine();
    engine.set_input("kaifa");
    engine.enter_aux();
    engine.push_aux_code('k');
    let mut saved = EngineSession::default();
    engine.swap_session(&mut saved);
    saved.discard_input();
    engine.swap_session(&mut saved);
    assert!(engine.composition().is_empty());
    assert!(!engine.in_aux());
}
