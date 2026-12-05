//! 显示光标、标记恢复及原键边界。

use super::window;
use crate::MarkedKind;
use crate::engine::tests::positioned::{engine, menu};

#[test]
fn editing_moves_only_the_window_caret_and_never_leaks_code_to_the_application() {
    for raw in [false, true] {
        let mut e = engine();
        e.set_shuangpin_raw_preedit(raw);
        let plain = e.query().unwrap().marked_text();
        menu(&mut e);
        for key in "p2ds".chars() {
            e.positioned_aux_text(key);
        }
        let q = e.query().unwrap();
        assert_eq!(q.marked_text(), plain);
        assert_eq!(q.marked_cursor(), plain.chars().count());
        assert_eq!(window(&e), ("kai'fa[ds]'zhan".into(), "kai'fa[ds".len()));
        assert_eq!(e.composition().cursor(), 6);
        assert_eq!(e.composition().scope(), "klfavj");
        let (segments, _) = e.positioned_aux_preedit(None).unwrap();
        assert!(
            segments
                .iter()
                .any(|s| s.kind == MarkedKind::AuxCode && s.text == "[ds]")
        );
    }
}

#[test]
fn save_cancel_replace_and_delete_keep_saved_markers_at_the_original_units() {
    let mut e = engine();
    e.apply_positioned_aux_at(3, "u").unwrap();
    menu(&mut e);
    for key in "p2ds".chars() {
        e.positioned_aux_text(key);
    }
    e.positioned_aux_enter();
    assert_eq!(
        window(&e),
        ("kai'fa[ds]'zhan[u]".into(), "kai'fa[ds]'zhan[u]".len())
    );
    menu(&mut e);
    for key in "p2".chars() {
        e.positioned_aux_text(key);
    }
    e.positioned_aux_enter();
    e.positioned_aux_text('n');
    assert!(window(&e).0.contains("fa[n]"));
    e.clear_aux();
    assert!(window(&e).0.contains("fa[ds]"));
    menu(&mut e);
    for key in "p2".chars() {
        e.positioned_aux_text(key);
    }
    e.positioned_aux_enter();
    e.backspace();
    assert!(window(&e).0.contains("fa[]"));
    e.positioned_aux_enter();
    assert_eq!(window(&e).0, "kai'fa'zhan[u]");
    menu(&mut e);
    e.positioned_aux_text('c');
    assert!(e.positioned_aux_preedit(None).is_none());
}

#[test]
fn multidigit_targets_separators_and_cursor_movement_use_raw_unit_spans() {
    let mut e = engine();
    e.set_input(&"kl".repeat(12));
    menu(&mut e);
    for key in "p12ac".chars() {
        e.positioned_aux_text(key);
    }
    let (text, cursor) = window(&e);
    assert!(text.ends_with("kai[ac]"));
    assert_eq!(cursor, text.len() - 1);
    e.clear_aux();
    e.set_input("kl''favj");
    e.apply_positioned_aux_at(2, "d").unwrap();
    e.move_cursor_home();
    e.move_cursor_right();
    e.move_cursor_right();
    let (text, cursor) = window(&e);
    assert_eq!(text, "kai'fa[d]'zhan");
    assert_eq!(cursor, 3);
    e.move_cursor_end();
    assert_eq!(window(&e).1, text.len());
}

#[test]
fn held_chinese_prefix_counts_as_one_display_character_and_keeps_the_full_tail() {
    let mut e = engine();
    e.set_hold_selections(true);
    let prefix = e
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "开")
        .unwrap();
    e.commit(&prefix);
    menu(&mut e);
    for key in "p1d".chars() {
        e.positioned_aux_text(key);
    }
    let (text, cursor) = window(&e);
    assert_eq!(text, "开fa[d]'zhan");
    assert_eq!(cursor, 5);
    assert_eq!(e.composition().text(), "favj");
    e.positioned_aux_enter();
    assert_eq!(window(&e).1, text.chars().count());
}
