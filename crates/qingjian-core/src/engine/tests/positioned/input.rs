//! 菜单、编号和局部码编辑不得落入普通上屏按键。
use super::*;

#[test]
fn enter_saves_escape_restores_and_old_code_is_selected() {
    let mut e = engine();
    menu(&mut e);
    for c in "p2ds".chars() {
        assert!(e.positioned_aux_text(c));
    }
    assert_eq!(
        e.positioned_aux_view().unwrap().draft.as_deref(),
        Some("ds")
    );
    assert!(e.positioned_aux_enter());
    assert_eq!(e.positioned_aux_constraints()[0].prefix, "ds");
    assert_eq!(e.composition().text(), "klfavj");
    menu(&mut e);
    for c in "p2".chars() {
        e.positioned_aux_text(c);
    }
    e.positioned_aux_enter();
    assert_eq!(e.aux_code(), "ds");
    e.positioned_aux_text('n');
    assert_eq!(e.aux_code(), "n");
    e.clear_aux();
    assert_eq!(e.positioned_aux_constraints()[0].prefix, "ds");
    menu(&mut e);
    for c in "p2".chars() {
        e.positioned_aux_text(c);
    }
    e.positioned_aux_enter();
    e.backspace();
    assert_eq!(e.aux_code(), "");
    e.positioned_aux_enter();
    assert!(e.positioned_aux_constraints().is_empty());
}

#[test]
fn multidigit_invalid_delete_and_clear() {
    let mut e = engine();
    e.set_input(&"kl".repeat(12));
    menu(&mut e);
    for c in "p12ac".chars() {
        assert!(e.positioned_aux_text(c));
    }
    e.positioned_aux_enter();
    assert_eq!(e.positioned_aux_constraints()[0].input_span, 22..24);
    menu(&mut e);
    for c in "d99".chars() {
        e.positioned_aux_text(c);
    }
    e.positioned_aux_enter();
    assert!(e.positioned_aux_menu_active());
    assert_eq!(e.positioned_aux_constraints().len(), 1);
    assert!(e.query().unwrap().candidates.items.is_empty());
    e.clear_aux();
    menu(&mut e);
    for c in "d12".chars() {
        e.positioned_aux_text(c);
    }
    e.positioned_aux_enter();
    assert!(e.positioned_aux_constraints().is_empty());
    e.apply_positioned_aux_at(1, "ac").unwrap();
    menu(&mut e);
    e.positioned_aux_text('c');
    assert!(e.positioned_aux_constraints().is_empty());
    assert_eq!(e.composition().text().len(), 24);
}

#[test]
fn unavailable_and_disabled_preserve_ordinary_aux() {
    let mut e = engine();
    e.set_positioned_aux(false);
    e.enter_aux();
    assert!(!e.positioned_aux_text(';'));
    assert!(e.push_aux_code('a'));
    assert_eq!(e.aux_code(), "a");
    e.clear_aux();
    e.set_positioned_aux(true);
    e.set_shuangpin(None);
    e.set_input("kaifa");
    e.enter_aux();
    assert!(e.positioned_aux_text(';'));
    assert!(!e.positioned_aux_menu_active());
    assert!(e.positioned_aux_view().unwrap().prompt.contains("双拼"));
}

#[test]
fn positioned_draft_stays_in_window_and_escape_restores_plain_preedit() {
    let mut e = engine();
    e.set_shuangpin_raw_preedit(true);
    let plain = e.query().unwrap().marked_text();
    menu(&mut e);
    for key in "p2ds".chars() {
        e.positioned_aux_text(key);
    }
    let query = e.query().unwrap();
    assert_eq!(query.marked_text(), plain);
    assert_eq!(query.positioned_aux.unwrap().draft.as_deref(), Some("ds"));
    e.clear_aux();
    assert_eq!(e.query().unwrap().marked_text(), plain);
    assert!(e.positioned_aux_constraints().is_empty());
}
