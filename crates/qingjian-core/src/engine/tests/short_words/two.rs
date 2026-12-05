//! 二码 Tab 与一码开关独立；保留飞键、普通候选、按键顺序及提交边界。

use std::sync::Arc;

use super::engine;
use crate::shuangpin::MOQI_ZIRANMA_FLYKEYS;
use crate::{CandidateKind, CustomPhrase, ShuangpinScheme, chord::Stroke};

#[test]
fn two_letter_words_are_opt_in_independent_and_keep_normal_query_unchanged() {
    let mut engine = engine();
    engine.set_input("ky");
    let before = engine.query().unwrap().candidates.items;
    assert_eq!(engine.tab_short_word(), None);
    engine.set_moqi_super_two(true);
    for (code, word) in [
        ("wm", "我们"),
        ("ky", "可以"),
        ("yq", "要求"),
        ("gn", "国内"),
    ] {
        engine.set_input(code);
        let target = engine.tab_short_word().unwrap();
        assert_eq!(target.text, word);
        assert_eq!(target.kind, CandidateKind::Shortcut);
        assert_eq!(engine.commit(&target), word);
        assert!(!engine.is_composing());
    }
    engine.set_input("ky");
    assert_eq!(engine.query().unwrap().candidates.items, before);
    engine.set_input("k");
    assert_eq!(engine.tab_short_word(), None);
    engine.set_moqi_short_words(true);
    assert_eq!(engine.tab_short_word().unwrap().text, "可以");
    engine.set_moqi_super_two(false);
    engine.set_input("ky");
    assert_eq!(engine.tab_short_word(), None);
}

#[test]
fn missing_codes_and_other_lengths_leave_tab_to_the_existing_handler() {
    let mut engine = engine();
    engine.set_moqi_super_two(true);
    for input in ["", "k", "womf", "jsj", "w'", "V", "U", "?w", "FO"] {
        engine.set_input(input);
        assert_eq!(engine.tab_short_word(), None, "{input}");
    }
    let table = include_str!("../../../../../../assets/shortcuts/moqi/super-two.tsv");
    let missing: Vec<_> = ('a'..='z')
        .flat_map(|a| ('a'..='z').map(move |b| format!("{a}{b}")))
        .filter(|code| {
            !table
                .lines()
                .any(|line| line.split_once('\t').is_some_and(|(key, _)| key == code))
        })
        .collect();
    assert_eq!(missing.len(), 7);
    for input in missing {
        engine.set_input(&input);
        assert_eq!(engine.tab_short_word(), None);
    }
}

#[test]
fn personal_phrase_priority_and_traditional_conversion_match_the_one_letter_path() {
    let mut engine = engine();
    engine.set_moqi_super_two(true);
    engine.set_traditional_mode(true);
    engine.set_input("wm");
    assert_eq!(engine.tab_short_word().unwrap().text, "我們");
    engine
        .set_custom_phrases(vec![
            CustomPhrase {
                code: "wm".into(),
                text: "停用".into(),
                position: 1,
                enabled: false,
            },
            CustomPhrase {
                code: "wm".into(),
                text: "个人原文".into(),
                position: 2,
                enabled: true,
            },
        ])
        .unwrap();
    let target = engine.tab_short_word().unwrap();
    assert_eq!(target.kind, CandidateKind::Custom(2));
    assert_eq!(engine.commit(&target), "个人原文");
}

#[test]
fn flykey_and_chord_output_keep_distinct_space_and_tab_targets() {
    let mut engine = engine();
    let layout = ShuangpinScheme::Ziranma
        .layout()
        .clone()
        .with_flykeys(MOQI_ZIRANMA_FLYKEYS)
        .unwrap();
    engine.set_shuangpin_layout(Some(Arc::new(layout)));
    engine.set_moqi_super_two(true);
    engine.set_input("yq");
    let normal = engine.query().unwrap().candidates.items;
    assert!(normal.iter().any(|candidate| candidate.text == "烟"));
    assert_eq!(engine.tab_short_word().unwrap().text, "要求");
    assert_eq!(engine.query().unwrap().candidates.items, normal);
    engine.clear();
    assert!(engine.push_chord(&Stroke { raw: "atjp".into() }));
    assert_eq!(engine.composition().text(), "yq");
    let target = engine.tab_short_word().unwrap();
    assert_eq!(engine.commit(&target), "要求");
    assert!(!engine.is_composing());
}

#[test]
fn two_letter_shortcuts_respect_editor_and_mode_boundaries() {
    let mut engine = engine();
    engine.set_moqi_super_two(true);
    engine.set_input("wm");
    engine.move_cursor_left();
    assert_eq!(engine.tab_short_word(), None);
    engine.move_cursor_end();
    engine.set_aux_enabled(true);
    engine.enter_aux();
    assert_eq!(engine.tab_short_word(), None);
    engine.clear();
    engine.set_input("wm");
    engine.set_english_mode(true);
    assert_eq!(engine.tab_short_word(), None);
    engine.set_english_mode(false);
    assert!(engine.open_symbol_panel());
    assert_eq!(engine.tab_short_word(), None);
    engine.clear();
    engine.set_shift_letter_compose(true);
    engine.push('W');
    engine.push('m');
    assert_eq!(engine.composition().text(), "wm");
    assert_eq!(engine.tab_short_word(), None);
    engine.clear();
    engine.set_input("wm");
    engine.set_code_table(Some(
        crate::dictionary::CodeTable::parse("甲\twm\t100\n").unwrap(),
    ));
    assert_eq!(engine.tab_short_word(), None);
}
