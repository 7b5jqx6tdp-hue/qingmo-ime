//! 候选目标字提示、词段对齐与双读字形。

use super::window;
use crate::engine::tests::positioned::{engine, menu};
use crate::{AuxMatchMode, ShuangpinScheme};
use qingjian_dictionary::{AuxCodeTable, Dictionary};
use std::sync::Arc;

#[test]
fn hints_only_describe_the_target_character_for_words_and_sentences_in_every_mode() {
    for mode in [
        AuxMatchMode::Word,
        AuxMatchMode::AnyChar,
        AuxMatchMode::Difference,
    ] {
        let mut e = engine();
        e.set_aux_match_mode(mode);
        menu(&mut e);
        for key in "p2d".chars() {
            e.positioned_aux_text(key);
        }
        let q = e.query().unwrap();
        assert!(!q.candidates.items.is_empty());
        let displayed: Vec<_> = q
            .candidates
            .items
            .iter()
            .map(|c| (c.text.clone(), c.kind, c.syllables.clone()))
            .collect();
        for c in q.candidates.items {
            assert!(c.aux_code.is_none());
            assert_eq!(c.aux_hint.as_deref(), Some("法[ds]"));
        }
        e.positioned_aux_enter();
        let saved = e.query().unwrap();
        assert_eq!(
            displayed,
            saved
                .candidates
                .items
                .iter()
                .map(|c| (c.text.clone(), c.kind, c.syllables.clone()))
                .collect::<Vec<_>>()
        );
        assert!(
            saved
                .candidates
                .items
                .iter()
                .any(|c| c.aux_hint.as_deref() != Some("法[ds]"))
        );
    }
}

#[test]
fn an_unaligned_earlier_word_does_not_shift_the_target_to_the_wrong_character() {
    let mut e = engine();
    e.set_dictionary(Dictionary::parse("花儿\thua\t1000\n开\tkai\t1000\n").unwrap());
    e.set_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("花\trc\n儿\tpv\n开\tac\n").unwrap(),
    )]);
    e.set_input("hwkl");
    menu(&mut e);
    for key in "p2a".chars() {
        e.positioned_aux_text(key);
    }
    let q = e.query().unwrap();
    let sentence = q
        .candidates
        .items
        .iter()
        .find(|c| c.text == "花儿开")
        .unwrap();
    assert_eq!(sentence.aux_hint.as_deref(), Some("开[ac]"));
    assert_eq!(window(&e).0, "hua'kai[a]");
    e.clear_aux();
    e.set_input("hw");
    menu(&mut e);
    e.positioned_aux_text('p');
    e.positioned_aux_text('1');
    e.positioned_aux_enter();
    let q = e.query().unwrap();
    let word = q
        .candidates
        .items
        .iter()
        .find(|c| c.text == "花儿")
        .unwrap();
    assert!(word.aux_code.is_none() && word.aux_hint.is_none());
}

#[test]
fn selected_dual_reading_keeps_the_focus_and_traditional_hints_hide_original_glyphs() {
    let mut e = engine();
    let layout = ShuangpinScheme::Ziranma
        .layout()
        .clone()
        .with_flykeys(crate::shuangpin::MOQI_ZIRANMA_FLYKEYS)
        .unwrap()
        .with_equivalences(crate::shuangpin::MOQI_ZIRANMA_EQUIVALENCES)
        .unwrap();
    e.set_shuangpin_layout(Some(Arc::new(layout)));
    e.set_dictionary(Dictionary::parse("教育\tjiao yu\t1000\n居于\tju yu\t900\n").unwrap());
    e.set_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("教\tlw\n居\tuc\n育\tbo\n").unwrap(),
    )]);
    e.set_input("jvyv");
    menu(&mut e);
    for key in "p1l".chars() {
        e.positioned_aux_text(key);
    }
    let q = e.query().unwrap();
    let c = q
        .candidates
        .items
        .iter()
        .find(|c| c.text == "教育")
        .unwrap();
    let (segments, cursor) = e.positioned_aux_preedit(Some(c)).unwrap();
    assert_eq!(
        segments.iter().map(|s| s.text.as_str()).collect::<String>(),
        "jiao[l]'yu"
    );
    assert_eq!(cursor, 6);
    e.clear();
    e.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    e.set_dictionary(Dictionary::parse("开发\tkai fa\t1000\n").unwrap());
    e.set_aux_codes(vec![Arc::new(AuxCodeTable::parse("发\tnv\n").unwrap())]);
    e.set_input("klfa");
    e.set_traditional_mode(true);
    menu(&mut e);
    for key in "p2n".chars() {
        e.positioned_aux_text(key);
    }
    let q = e.query().unwrap();
    let c = q
        .candidates
        .items
        .iter()
        .find(|c| c.text == "開發")
        .unwrap();
    assert_eq!(c.aux_code.as_deref(), Some("nv"));
    assert!(c.aux_hint.is_none());
}
