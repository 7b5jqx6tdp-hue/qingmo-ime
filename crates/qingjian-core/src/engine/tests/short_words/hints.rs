//! 提示必须可重放为同一个词，不能暗示已关闭、被覆盖或不缩短输入的写法。

use super::engine;
use crate::{Candidate, CandidateKind, CustomPhrase, Engine};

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

fn phrase(code: &str, text: &str) -> CustomPhrase {
    CustomPhrase {
        code: code.into(),
        text: text.into(),
        position: 1,
        enabled: true,
    }
}

#[test]
fn the_shortest_enabled_code_replays_to_the_displayed_word() {
    let mut engine = engine();
    engine.set_moqi_super_two(true);
    engine.set_input("womf");
    let word = pick(&engine, "我们");
    let code = engine.short_code_hint(&word).unwrap();
    assert_eq!(code, "wm");
    engine.set_input(&code);
    assert_eq!(engine.tab_short_word().unwrap().text, word.text);
    assert_eq!(engine.short_code_hint(&word), None, "已用最短码不再提示");
    engine.set_input("keyi");
    let word = pick(&engine, "可以");
    assert_eq!(engine.short_code_hint(&word).as_deref(), Some("ky"));
    engine.set_moqi_short_words(true);
    assert_eq!(engine.short_code_hint(&word).as_deref(), Some("k"));
    engine.set_short_code_hints(false);
    assert_eq!(engine.short_code_hint(&word), None);
    engine.set_input("ky");
    assert_eq!(engine.tab_short_word().unwrap().text, "可以");
}

#[test]
fn personal_overrides_remove_false_hints_and_personal_codes_can_be_learned() {
    let mut engine = engine();
    engine.set_moqi_super_two(true);
    engine.set_moqi_short_words(true);
    engine.set_input("keyi");
    let word = pick(&engine, "可以");
    engine
        .set_custom_phrases(vec![phrase("k", "别的词")])
        .unwrap();
    assert_eq!(engine.short_code_hint(&word).as_deref(), Some("ky"));
    engine
        .set_custom_phrases(vec![phrase("k", "别的词"), phrase("ky", "另一个词")])
        .unwrap();
    assert_eq!(engine.short_code_hint(&word), None);
    engine
        .set_custom_phrases(vec![
            phrase("k", "别的词"),
            phrase("ky", "另一个词"),
            phrase("zz", "可以"),
        ])
        .unwrap();
    assert_eq!(engine.short_code_hint(&word).as_deref(), Some("zz"));
    engine.set_input("zz");
    assert_eq!(engine.tab_short_word().unwrap().text, "可以");
}

#[test]
fn traditional_hints_are_checked_against_actual_output_and_literal_personal_text() {
    let mut engine = engine();
    engine.set_moqi_super_two(true);
    engine.set_traditional_mode(true);
    engine.set_input("womf");
    let word = pick(&engine, "我們");
    assert_eq!(engine.short_code_hint(&word).as_deref(), Some("wm"));
    engine
        .set_custom_phrases(vec![phrase("wm", "我们")])
        .unwrap();
    assert_eq!(
        engine.short_code_hint(&word),
        None,
        "个人短语保持简体，不应提示为繁体词的相同输出"
    );
}

#[test]
fn hints_do_not_escape_input_modes_or_mutate_the_query() {
    let mut engine = engine();
    engine.set_moqi_super_two(true);
    engine.set_input("womf");
    let word = pick(&engine, "我们");
    let before = engine.query().unwrap().candidates.items;
    assert!(engine.short_code_hint(&word).is_some());
    assert_eq!(engine.query().unwrap().candidates.items, before);
    let mut english = word.clone();
    english.kind = CandidateKind::English;
    assert_eq!(engine.short_code_hint(&english), None);
    engine.set_moqi_super_two(false);
    assert_eq!(engine.short_code_hint(&word), None);
    engine.set_moqi_super_two(true);
    engine.move_cursor_home();
    assert_eq!(engine.short_code_hint(&word), None);
    engine.move_cursor_end();
    engine.set_aux_enabled(true);
    engine.enter_aux();
    assert_eq!(engine.short_code_hint(&word), None);
    engine.clear();
    engine.set_input("womf");
    engine.set_english_mode(true);
    assert_eq!(engine.short_code_hint(&word), None);
}
