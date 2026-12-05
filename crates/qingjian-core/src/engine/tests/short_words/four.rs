//! 四码固定目标复用既有Tab提交/提示，不能重排普通候选或写入简码学习。

use std::collections::HashMap;

use super::super::CountingLearner;
use crate::{CandidateKind, CustomPhrase, Engine, ShuangpinScheme};
use qingjian_dictionary::Dictionary;

fn engine() -> Engine {
    let mut engine = Engine::new(
        Dictionary::parse("不好意思\tbu hao yi si\t9000\n不可思议\tbu ke si yi\t9000\n").unwrap(),
    );
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine
}

#[test]
fn four_letter_targets_are_opt_in_and_leave_normal_candidates_unchanged() {
    let mut engine = engine().with_learner(Box::new(CountingLearner(HashMap::new())));
    engine.set_input("bhys");
    let before = engine.query().unwrap().candidates.items;
    assert_eq!(engine.tab_short_word(), None);
    engine.set_moqi_super_four(true);
    assert_eq!(engine.query().unwrap().candidates.items, before);
    for (code, word) in [
        ("bhys", "不好意思"),
        ("bksy", "不可思议"),
        ("uuqu", "实事求是"),
    ] {
        engine.set_input(code);
        let target = engine.tab_short_word().unwrap();
        assert_eq!(target.text, word);
        assert_eq!(target.kind, CandidateKind::Shortcut);
        assert_eq!(engine.commit(&target), word);
        assert!(!engine.is_composing());
        assert_eq!(engine.learner().weight(word), 0);
        assert_eq!(engine.learner().choice_weight(code, word), 0);
    }
    engine.set_moqi_super_four(false);
    engine.set_input("bhys");
    assert_eq!(engine.tab_short_word(), None);
}

#[test]
fn reverse_hint_respects_personal_override_and_traditional_output() {
    let mut engine = engine();
    engine.set_moqi_super_four(true);
    engine.set_input("buhkyisi");
    let word = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(word.text, "不好意思");
    assert_eq!(engine.short_code_hint(&word).as_deref(), Some("bhys"));
    engine
        .set_custom_phrases(vec![CustomPhrase {
            code: "bhys".into(),
            text: "个人短语".into(),
            position: 2,
            enabled: true,
        }])
        .unwrap();
    assert_eq!(engine.short_code_hint(&word), None);
    engine.set_input("bhys");
    assert_eq!(engine.tab_short_word().unwrap().text, "个人短语");
    engine.set_custom_phrases(Vec::new()).unwrap();
    engine.set_traditional_mode(true);
    engine.set_input("uuqu");
    assert_eq!(engine.tab_short_word().unwrap().text, "實事求是");
}

#[test]
fn unknown_codes_other_lengths_and_editing_modes_keep_the_original_tab() {
    let mut engine = engine();
    engine.set_moqi_super_four(true);
    let source = include_str!("../../../../../../assets/shortcuts/moqi/super-four.tsv");
    let codes: std::collections::HashSet<_> = source
        .lines()
        .filter_map(|s| s.split_once('\t').map(|x| x.0))
        .collect();
    let missing = (0..26usize.pow(4))
        .map(|mut n| {
            let mut keys = [b'a'; 4];
            for k in keys.iter_mut().rev() {
                *k += (n % 26) as u8;
                n /= 26;
            }
            String::from_utf8(keys.to_vec()).unwrap()
        })
        .find(|s| !codes.contains(s.as_str()))
        .unwrap();
    engine.set_input(&missing);
    assert_eq!(engine.tab_short_word(), None);
    for input in ["b", "bh", "bhy", "bhysx", "bh'ys", "BHYS"] {
        engine.set_input(input);
        assert_eq!(engine.tab_short_word(), None);
    }
    engine.set_input("bhys");
    engine.move_cursor_left();
    assert_eq!(engine.tab_short_word(), None);
    engine.move_cursor_end();
    engine.enter_aux();
    assert_eq!(engine.tab_short_word(), None);
    engine.clear_aux();
    engine.set_english_mode(true);
    assert_eq!(engine.tab_short_word(), None);
    engine.set_english_mode(false);
    engine.set_shuangpin(Some(ShuangpinScheme::Xiaohe));
    assert_eq!(engine.tab_short_word(), None);
}

#[test]
fn alternative_codes_remain_available_when_one_is_personally_overridden() {
    let mut engine = Engine::new(Dictionary::parse("泊松分布\tbo song fen bu\t9000\n").unwrap());
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine.set_moqi_super_four(true);
    let input = ["bo", "song", "fen", "bu"]
        .into_iter()
        .flat_map(|syllable| ShuangpinScheme::Ziranma.encode(syllable).unwrap())
        .collect::<String>();
    engine.set_input(&input);
    let word = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(word.text, "泊松分布");
    assert_eq!(engine.short_code_hint(&word).as_deref(), Some("bsfb"));
    engine
        .set_custom_phrases(vec![CustomPhrase {
            code: "bsfb".into(),
            text: "个人词".into(),
            position: 1,
            enabled: true,
        }])
        .unwrap();
    assert_eq!(engine.short_code_hint(&word).as_deref(), Some("psfb"));
    engine.set_input("psfb");
    assert_eq!(engine.tab_short_word().unwrap().text, "泊松分布");
}
