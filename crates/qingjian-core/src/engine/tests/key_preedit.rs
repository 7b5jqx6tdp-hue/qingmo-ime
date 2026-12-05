//! 原双拼的输入框分隔只改变显示，不改变实际输入和原样提交。

use crate::{Engine, ShuangpinScheme};
use qingjian_dictionary::Dictionary;

fn engine() -> Engine {
    let mut engine =
        Engine::new(Dictionary::parse("如图所示\tru tu suo shi\t9000\n如\tru\t1000\n").unwrap());
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine.set_shuangpin_raw_preedit(true);
    engine
}

#[test]
fn cursor_uses_real_key_boundaries_and_backspace_does_not_delete_display_quotes() {
    let mut engine = engine();
    for (raw_cursor, display_cursor) in [0, 1, 2, 4, 5, 7, 8, 10, 11].into_iter().enumerate() {
        engine.set_input("rutusoui");
        engine.move_cursor_home();
        for _ in 0..raw_cursor {
            engine.move_cursor_right();
        }
        let query = engine.query().unwrap();
        assert_eq!(query.marked_text(), "ru'tu'so'ui");
        assert_eq!(query.marked_cursor(), display_cursor, "raw {raw_cursor}");
    }
    engine.move_cursor_end();
    engine.backspace();
    assert_eq!(engine.composition().text(), "rutusou");
    assert_eq!(engine.query().unwrap().marked_text(), "ru'tu'so'u");
    engine.set_input("jx");
    engine.backspace();
    assert_eq!(engine.query().unwrap().marked_text(), "j");
    assert_eq!(engine.composition().text(), "j");
}

#[test]
fn explicit_separators_case_and_unknown_tails_are_preserved() {
    let mut engine = engine();
    engine.set_shift_letter_compose(true);
    for (input, displayed) in [
        ("rutu'soui", "ru'tu'so'ui"),
        ("ru''tusoui", "ru''tu'so'ui"),
        ("RuTuSoUi", "Ru'Tu'So'Ui"),
    ] {
        engine.set_input(input);
        assert_eq!(engine.query().unwrap().marked_text(), displayed);
        assert_eq!(engine.take_raw(), input);
    }
    engine.set_shuangpin(Some(ShuangpinScheme::Xiaohe));
    engine.set_input("kdfl");
    assert_eq!(engine.query().unwrap().marked_text(), "kd'fl");
    assert_eq!(engine.take_raw(), "kdfl");
    engine.set_shuangpin(Some(ShuangpinScheme::Microsoft));
    engine.set_input("x;ni");
    assert_eq!(engine.query().unwrap().marked_text(), "x;'ni");
    assert_eq!(engine.take_raw(), "x;ni");
}

#[test]
fn auxiliary_codes_and_held_prefix_share_the_same_display_mapping() {
    let mut engine = engine();
    engine.set_input("rutusoui");
    engine.enter_aux();
    engine.push_aux_code('n');
    engine.push_aux_code('k');
    let query = engine.query().unwrap();
    assert_eq!(query.marked_text(), "ru'tu'so'ui;nk");
    assert_eq!(query.marked_cursor(), 14);
    assert_eq!(engine.composition().text(), "rutusoui");
    engine.backspace();
    assert_eq!(engine.query().unwrap().marked_text(), "ru'tu'so'ui;n");
    engine.clear_aux();
    assert_eq!(engine.query().unwrap().marked_text(), "ru'tu'so'ui");
    engine.set_hold_selections(true);
    let prefix = engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "如")
        .unwrap();
    assert_eq!(engine.commit(&prefix), "");
    let query = engine.query().unwrap();
    assert_eq!(query.marked_text(), "如tu'so'ui");
    assert_eq!(query.marked_cursor(), 9);
    assert_eq!(engine.take_raw(), "如tusoui");
}

#[test]
fn english_and_full_pinyin_display_keep_their_existing_paths() {
    let mut engine = engine();
    engine.set_input("rutusoui");
    engine.set_shuangpin_raw_preedit(false);
    assert_eq!(engine.query().unwrap().marked_text(), "ru'tu'suo'shi");
    assert!(engine.shuangpin_key_preedit().is_none());
    engine.set_shuangpin_raw_preedit(true);
    engine.set_english_mode(true);
    engine.set_input("obsidian");
    assert_eq!(engine.query().unwrap().marked_text(), "obsidian");
    assert!(engine.shuangpin_key_preedit().is_none());
}

#[test]
fn raw_keys_have_syllable_separators_without_changing_the_buffer() {
    let mut engine = engine();
    engine.set_input("rutusoui");
    let query = engine.query().unwrap();
    assert_eq!(query.marked_text(), "ru'tu'so'ui");
    assert_eq!(query.marked_cursor(), 11);
    assert_eq!(query.marked_segments()[0].text, "ru'tu'suo'shi");
    assert_eq!(query.candidates.items[0].text, "如图所示");
    assert_eq!(engine.composition().text(), "rutusoui");
    assert_eq!(engine.take_raw(), "rutusoui");
}
