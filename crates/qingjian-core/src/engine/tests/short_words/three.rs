//! 三码独立启用、普通候选保持原样、提交/学习边界及反向提示可重放。

use std::collections::HashMap;

use super::super::CountingLearner;
use crate::dictionary::{Dictionary, WordList};
use crate::{Candidate, CandidateKind, CustomPhrase, Engine, ShuangpinScheme, chord::Stroke};

fn engine() -> Engine {
    let mut engine = Engine::new(Dictionary::parse("计算机\tji suan ji\t9000\n对不起\tdui bu qi\t9000\n没关系\tmei guan xi\t9000\n可以\tke yi\t9000\n我们\two men\t9000\n").unwrap());
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine
}

fn pick(engine: &Engine, text: &str) -> Candidate {
    engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|candidate| candidate.text == text)
        .unwrap()
}

#[test]
fn three_letter_words_are_independent_and_do_not_reorder_normal_candidates() {
    let mut engine = engine();
    engine.set_input("jsj");
    let before = engine.query().unwrap().candidates.items;
    assert_eq!(engine.tab_short_word(), None);
    engine.set_moqi_super_three(true);
    assert_eq!(engine.tab_short_word().unwrap().text, "计算机");
    assert_eq!(engine.query().unwrap().candidates.items, before);
    for (code, word) in [("jsj", "计算机"), ("dbq", "对不起"), ("mgx", "没关系")] {
        engine.set_input(code);
        let target = engine.tab_short_word().unwrap();
        assert_eq!(target.text, word);
        assert_eq!(target.kind, CandidateKind::Shortcut);
        assert_eq!(engine.commit(&target), word);
        assert!(!engine.is_composing());
    }
    engine.set_moqi_short_words(true);
    engine.set_moqi_super_two(true);
    engine.set_moqi_super_three(false);
    engine.set_input("k");
    assert_eq!(engine.tab_short_word().unwrap().text, "可以");
    engine.set_input("wm");
    assert_eq!(engine.tab_short_word().unwrap().text, "我们");
    engine.set_input("jsj");
    assert_eq!(engine.tab_short_word(), None);
}

#[test]
fn hints_use_the_effective_mapping_and_follow_traditional_output() {
    let mut engine = engine();
    engine.set_moqi_super_three(true);
    engine.set_input("jisrji");
    let word = pick(&engine, "计算机");
    assert_eq!(engine.short_code_hint(&word).as_deref(), Some("jsj"));
    engine.set_input("jsj");
    assert_eq!(engine.short_code_hint(&word), None);
    engine.set_input("jisrji");
    engine.set_traditional_mode(true);
    let traditional = pick(&engine, "計算機");
    assert_eq!(engine.short_code_hint(&traditional).as_deref(), Some("jsj"));
    engine
        .set_custom_phrases(vec![CustomPhrase {
            code: "jsj".into(),
            text: "个人原文".into(),
            position: 2,
            enabled: true,
        }])
        .unwrap();
    assert_eq!(engine.short_code_hint(&traditional), None);
    engine.set_input("jsj");
    let personal = engine.tab_short_word().unwrap();
    assert_eq!(personal.kind, CandidateKind::Custom(2));
    assert_eq!(engine.commit(&personal), "个人原文");
    engine.set_custom_phrases(Vec::new()).unwrap();
    engine.set_input("jsj");
    assert_eq!(engine.tab_short_word().unwrap().text, "計算機");
    engine.set_moqi_super_three(false);
    engine.set_input("jisrji");
    assert_eq!(engine.short_code_hint(&traditional), None);
}

#[test]
fn unmapped_codes_keep_tab_available_for_the_existing_handler() {
    let mut engine = engine();
    engine.set_moqi_super_three(true);
    let source = include_str!("../../../../../../assets/shortcuts/moqi/super-three.tsv");
    let codes: std::collections::HashSet<_> = source
        .lines()
        .filter_map(|line| line.split_once('\t').map(|(code, _)| code))
        .collect();
    let mut missing = 0;
    for a in 'a'..='z' {
        for b in 'a'..='z' {
            for c in 'a'..='z' {
                let code = format!("{a}{b}{c}");
                if !codes.contains(code.as_str()) {
                    engine.set_input(&code);
                    assert_eq!(engine.tab_short_word(), None, "{code}");
                    missing += 1;
                }
            }
        }
    }
    assert_eq!(missing, 26 * 26 * 26 - 14607);
}

#[test]
fn modes_cursor_caps_and_held_selections_keep_the_original_tab_path() {
    let mut engine = engine();
    engine.set_moqi_super_three(true);
    for input in ["", "j", "js", "jisrji", "js'", "JSJ", "V12", "?js"] {
        engine.set_input(input);
        assert_eq!(engine.tab_short_word(), None, "{input}");
    }
    engine.set_input("jsj");
    engine.move_cursor_left();
    assert_eq!(engine.tab_short_word(), None);
    engine.move_cursor_end();
    engine.set_aux_enabled(true);
    engine.enter_aux();
    assert_eq!(engine.tab_short_word(), None);
    engine.clear();
    engine.set_input("jsj");
    engine.set_english_mode(true);
    assert_eq!(engine.tab_short_word(), None);
    engine.set_english_mode(false);
    assert!(engine.open_symbol_panel());
    assert_eq!(engine.tab_short_word(), None);
    engine.clear();
    engine.set_shift_letter_compose(true);
    for key in "Jsj".chars() {
        engine.push(key);
    }
    assert_eq!(engine.tab_short_word(), None);
    engine.clear();
    engine.set_hold_selections(true);
    engine.set_input("womfjsj");
    assert_eq!(engine.commit(&pick(&engine, "我们")), "");
    assert_eq!(engine.composition().text(), "jsj");
    assert_eq!(engine.tab_short_word(), None);
}

#[test]
fn chord_input_commits_once_and_shortcuts_do_not_train_normal_word_ranking() {
    let mut engine = engine().with_learner(Box::new(CountingLearner(HashMap::new())));
    engine.set_moqi_super_three(true);
    assert!(engine.push_chord(&Stroke { raw: "adkl".into() }));
    engine.push('l');
    assert_eq!(engine.composition().text(), "kdl");
    let target = engine.tab_short_word().unwrap();
    assert_eq!(engine.commit(&target), "看到了");
    assert!(!engine.is_composing());
    assert_eq!(engine.learner().weight("看到了"), 0);
    assert_eq!(engine.learner().choice_weight("kdl", "看到了"), 0);
}

#[test]
fn long_english_word_priority_is_not_affected_by_enabling_three_letter_codes() {
    let mut engine = engine().with_english(WordList::parse("obsidian\tobsidian\t2950\n").unwrap());
    engine.set_input("obsidian");
    let before = engine.query().unwrap().candidates.items;
    engine.set_moqi_super_three(true);
    assert_eq!(engine.query().unwrap().candidates.items, before);
    assert_eq!(engine.tab_short_word(), None);
    assert_eq!(before[0].text, "obsidian");
}
