//! 原始键区间在编辑、暂选、会话和方案变更中的迁移。
use super::*;
use crate::EngineSession;

#[test]
fn edit_before_shifts_touch_drops_and_cursor_preserves() {
    let mut e = engine();
    e.apply_positioned_aux_at(3, "u").unwrap();
    e.move_cursor_home();
    e.push('\'');
    assert_eq!(e.positioned.saved[0].input_span, 5..7);
    e.move_cursor_end();
    assert_eq!(e.positioned_aux_constraints().len(), 1);
    e.backspace();
    assert!(e.positioned_aux_constraints().is_empty());
}

#[test]
fn inserting_separator_keeps_unit_but_splitting_it_drops() {
    let mut e = engine();
    e.apply_positioned_aux_at(2, "n").unwrap();
    e.move_cursor_home();
    e.move_cursor_right();
    e.move_cursor_right();
    e.push('\'');
    assert_eq!(e.positioned.saved[0].input_span, 3..5);
    e.move_cursor_right();
    e.push('\'');
    assert!(e.positioned_aux_constraints().is_empty());
}

#[test]
fn session_and_scheme_changes() {
    let mut e = engine();
    e.apply_positioned_aux_at(2, "d").unwrap();
    let mut s = EngineSession::default();
    e.swap_session(&mut s);
    assert!(e.positioned_aux_constraints().is_empty());
    e.swap_session(&mut s);
    assert_eq!(e.positioned_aux_constraints().len(), 1);
    e.swap_session(&mut s);
    e.set_shuangpin(Some(Scheme::Xiaohe));
    e.swap_session(&mut s);
    assert!(e.positioned_aux_constraints().is_empty());
    assert_eq!(e.composition().text(), "klfavj");
}

#[test]
fn held_selection_undo_restores_original_constraint() {
    let mut e = engine();
    e.set_hold_selections(true);
    e.apply_positioned_aux_at(1, "a").unwrap();
    let q = e.query().unwrap();
    let open = q
        .candidates
        .items
        .iter()
        .find(|c| c.text == "开")
        .unwrap()
        .clone();
    e.commit(&open);
    assert_eq!(e.composition().text(), "favj");
    assert!(e.positioned_aux_constraints().is_empty());
    e.backspace();
    assert_eq!(e.composition().text(), "klfavj");
    assert_eq!(e.positioned_aux_constraints()[0].input_span, 0..2);
}

#[test]
fn undo_after_scheme_change_does_not_resurrect_old_constraints() {
    let mut e = engine();
    e.set_hold_selections(true);
    e.apply_positioned_aux_at(1, "a").unwrap();
    let first = e
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "开")
        .unwrap();
    e.commit(&first);
    e.set_shuangpin(Some(Scheme::Microsoft));
    e.backspace();
    assert_eq!(e.composition().text(), "klfavj");
    assert!(e.positioned_aux_constraints().is_empty());
}

#[test]
fn held_commit_records_selection_time_constraints_and_keeps_tail_constraints() {
    use crate::InputLogEntry;
    use crate::engine::tests::MemoryLogger;
    use std::sync::Mutex;

    let entries = Arc::new(Mutex::new(Vec::new()));
    let mut e = engine().with_input_logger(Box::new(MemoryLogger(entries.clone())));
    e.set_hold_selections(true);
    e.apply_positioned_aux_at(1, "a").unwrap();
    let first = e
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "开")
        .unwrap();
    assert!(e.commit(&first).is_empty());
    e.apply_positioned_aux_at(2, "u").unwrap();
    let tail = e
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "发展")
        .unwrap();
    assert_eq!(e.commit(&tail), "开发展");
    let entries = entries.lock().unwrap();
    let commits: Vec<_> = entries
        .iter()
        .filter_map(|entry| match entry {
            InputLogEntry::Commit(entry) => Some(entry),
            _ => None,
        })
        .collect();
    assert_eq!(commits.len(), 2);
    assert_eq!(commits[0].positioned_aux[0].input_span, 0..2);
    assert_eq!(commits[0].positioned_aux[0].prefix, "a");
    assert_eq!(commits[1].positioned_aux[0].input_span, 2..4);
    assert_eq!(commits[1].positioned_aux[0].prefix, "u");
    assert!(
        commits
            .iter()
            .all(|entry| !entry.keys.contains(';') && !entry.pinyin.contains(';'))
    );
}
