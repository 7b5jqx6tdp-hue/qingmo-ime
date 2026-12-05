//! Tab 快捷词独立于普通首选与调频，覆盖个人短语、模式边界和繁体输出。

mod four;
mod hints;
mod three;
mod two;

use super::CountingLearner;
use crate::{CandidateKind, CustomPhrase, Engine, ShuangpinScheme, dictionary::Dictionary};
use std::collections::HashMap;

fn engine() -> Engine {
    let mut engine =
        Engine::new(Dictionary::parse("可\tke\t9000\n可以\tke yi\t1000\n文\twen\t9000\n我们\two men\t12000\n要求\tyao qiu\t9000\n烟\tyan\t8000\n国内\tguo nei\t9000\n").unwrap());
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine
}

#[test]
fn opt_in_tab_words_never_reorder_the_normal_candidates() {
    let mut engine = engine();
    engine.set_input("k");
    let before = engine.query().unwrap().candidates.items;
    assert_eq!(engine.tab_short_word(), None);
    engine.set_moqi_short_words(true);
    let word = engine.tab_short_word().unwrap();
    assert_eq!(word.text, "可以");
    assert_eq!(word.kind, CandidateKind::Shortcut);
    assert_eq!(engine.query().unwrap().candidates.items, before);
    assert_eq!(engine.commit(&word), "可以");
    assert!(!engine.is_composing());
    engine.set_input("k");
    engine.set_moqi_short_words(false);
    assert_eq!(engine.tab_short_word(), None);
    assert_eq!(engine.query().unwrap().candidates.items, before);
}

#[test]
fn all_26_words_match_the_pinned_table() {
    let mut engine = engine();
    engine.set_moqi_short_words(true);
    let expected = [
        "爱好", "不是", "才能", "但是", "而且", "发现", "感觉", "好的", "差点", "觉得", "可以",
        "理解", "没有", "那么", "偶尔", "平时", "其实", "然后", "虽然", "同时", "什么", "只是",
        "问题", "现在", "已经", "自己",
    ];
    for (key, word) in ('a'..='z').zip(expected) {
        engine.set_input(&key.to_string());
        assert_eq!(engine.tab_short_word().unwrap().text, word, "{key}");
    }
}

#[test]
fn personal_same_code_phrase_precedes_system_without_overwriting_it() {
    let mut engine = engine();
    engine.set_moqi_short_words(true);
    engine
        .set_custom_phrases(vec![
            CustomPhrase {
                code: "k".into(),
                text: "停用".into(),
                position: 1,
                enabled: false,
            },
            CustomPhrase {
                code: "k".into(),
                text: "个人第二位".into(),
                position: 2,
                enabled: true,
            },
            CustomPhrase {
                code: "k".into(),
                text: "个人第三位".into(),
                position: 3,
                enabled: true,
            },
        ])
        .unwrap();
    engine.set_input("k");
    let candidate = engine.tab_short_word().unwrap();
    assert_eq!(candidate.text, "个人第二位");
    assert_eq!(candidate.kind, CandidateKind::Custom(2));
    assert_eq!(engine.commit(&candidate), "个人第二位");
    engine.set_custom_phrases(Vec::new()).unwrap();
    engine.set_input("k");
    assert_eq!(engine.tab_short_word().unwrap().text, "可以");
}

#[test]
fn longer_input_cursor_and_protected_modes_keep_normal_tab_behavior() {
    let mut engine = engine();
    engine.set_moqi_short_words(true);
    for input in ["", "ky", "kkk", "k'", "?k", "K", "k-", "V", "U"] {
        engine.set_input(input);
        assert_eq!(engine.tab_short_word(), None, "{input}");
    }
    engine.set_input("k");
    engine.move_cursor_home();
    assert_eq!(engine.tab_short_word(), None);
    engine.move_cursor_end();
    engine.set_aux_enabled(true);
    engine.enter_aux();
    assert_eq!(engine.tab_short_word(), None);
    engine.clear();
    engine.set_input("k");
    engine.set_english_mode(true);
    assert_eq!(engine.tab_short_word(), None);
    engine.set_english_mode(false);
    engine.set_shuangpin(Some(ShuangpinScheme::Xiaohe));
    assert_eq!(engine.tab_short_word(), None);
    engine.set_shuangpin(None);
    assert_eq!(engine.tab_short_word(), None);
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine.set_phonetic(false);
    assert_eq!(engine.tab_short_word(), None);
}

#[test]
fn system_words_follow_output_variant_but_personal_text_stays_literal() {
    let mut engine = engine();
    engine.set_moqi_short_words(true);
    engine.set_traditional_mode(true);
    engine.set_input("w");
    let candidate = engine.tab_short_word().unwrap();
    assert_eq!(candidate.text, "問題");
    assert_eq!(engine.commit(&candidate), "問題");
    engine
        .set_custom_phrases(vec![CustomPhrase {
            code: "w".into(),
            text: "问题原文".into(),
            position: 1,
            enabled: true,
        }])
        .unwrap();
    engine.set_input("w");
    assert_eq!(engine.tab_short_word().unwrap().text, "问题原文");
}

#[test]
fn tab_shortcut_does_not_train_a_single_initial_as_a_full_word() {
    let mut engine = engine().with_learner(Box::new(CountingLearner(HashMap::new())));
    engine.set_moqi_short_words(true);
    engine.set_input("k");
    let word = engine.tab_short_word().unwrap();
    assert_eq!(engine.commit(&word), "可以");
    assert_eq!(engine.learner().weight("可以"), 0);
    assert_eq!(engine.learner().choice_weight("k", "可以"), 0);
    assert_eq!(engine.learner().dynamic_weight("可以", "ke yi"), None);
}

#[test]
fn mixed_shape_panel_and_held_fragments_do_not_get_a_tab_shortcut() {
    let mut engine = engine();
    engine.set_moqi_short_words(true);
    engine.set_input("k");
    assert!(engine.open_symbol_panel());
    assert_eq!(engine.tab_short_word(), None);
    engine.clear();
    engine.set_input("k");
    engine.set_code_table(Some(
        crate::dictionary::CodeTable::parse("开\tk\t100\n").unwrap(),
    ));
    assert_eq!(engine.tab_short_word(), None);
    engine.set_code_table(None);
    engine.set_hold_selections(true);
    engine.set_input("kek");
    let first = engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|candidate| candidate.text == "可")
        .unwrap();
    assert_eq!(engine.commit(&first), "");
    assert_eq!(engine.composition().text(), "k");
    assert_eq!(engine.held_text(), "可");
    assert_eq!(engine.tab_short_word(), None);
}
