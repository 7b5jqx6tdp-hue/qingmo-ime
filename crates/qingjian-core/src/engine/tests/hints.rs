//! 拆字显示只更改注记；筛选、候选次序与上屏语义复用辅码链路。

use std::sync::Arc;

use qingjian_dictionary::{AuxCodeTable, AuxHintedTable, Dictionary};

use crate::{AuxHintMode, Candidate, Engine, ShuangpinScheme};

fn engine() -> Engine {
    let mut table =
        AuxHintedTable::new(AuxCodeTable::parse("章\tlu\n章\tzz\n张\tgi\n树\tmc\n").unwrap());
    table
        .set_hints("章\tlu\t立十\t立日十\n树\tmc\t木寸\t木又寸\n")
        .unwrap();
    let mut engine =
        Engine::new(Dictionary::parse("章\tzhang\t100\n张\tzhang\t200\n树\tshu\t100\n").unwrap())
            .with_aux_codes(vec![Arc::new(table)]);
    engine.set_aux_enabled(true);
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine.set_input("vh");
    engine
}

fn candidates(engine: &Engine) -> Vec<Candidate> {
    engine.query().unwrap().candidates.items
}

#[test]
fn display_modes_preserve_order_text_and_commit() {
    let mut engine = engine();
    let original = candidates(&engine);
    assert!(original.iter().all(|c| c.aux_hint.is_none()));
    for (mode, expected) in [
        (AuxHintMode::FirstLast, "立十"),
        (AuxHintMode::Full, "立日十"),
    ] {
        engine.set_aux_hint_mode(mode);
        let shown = candidates(&engine);
        assert_eq!(
            shown.iter().map(|c| &c.text).collect::<Vec<_>>(),
            original.iter().map(|c| &c.text).collect::<Vec<_>>()
        );
        let chapter = shown.iter().find(|c| c.text == "章").unwrap();
        assert_eq!(chapter.aux_code.as_deref(), Some("lu"));
        assert_eq!(chapter.aux_hint.as_deref(), Some(expected));
        assert!(
            shown
                .iter()
                .filter(|c| c.text != "章")
                .all(|c| c.aux_hint.is_none())
        );
    }
    let chapter = candidates(&engine)
        .into_iter()
        .find(|c| c.text == "章")
        .unwrap();
    assert_eq!(engine.commit(&chapter), "章");
}

#[test]
fn filter_and_switch_do_not_reuse_another_code_or_schemes_hint() {
    let mut engine = engine();
    engine.set_aux_hint_mode(AuxHintMode::Full);
    engine.enter_aux();
    engine.push_aux_code('z');
    let filtered = candidates(&engine);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].text, "章");
    assert_eq!(filtered[0].aux_code.as_deref(), Some("zz"));
    assert_eq!(filtered[0].aux_hint, None);
    engine.clear_aux();
    assert!(candidates(&engine).iter().any(|c| c.aux_hint.is_some()));
    engine.set_aux_codes(vec![Arc::new(AuxCodeTable::parse("章\tlu\n").unwrap())]);
    assert!(candidates(&engine).iter().all(|c| c.aux_hint.is_none()));
    engine.set_aux_enabled(false);
    assert!(
        candidates(&engine)
            .iter()
            .all(|c| c.aux_code.is_none() && c.aux_hint.is_none())
    );
}

#[test]
fn no_hint_is_borrowed_from_a_later_table_with_the_same_code() {
    let mut engine = engine();
    let later = engine.aux_codes()[0].clone();
    engine.set_aux_codes(vec![
        Arc::new(AuxCodeTable::parse("章\tlu\n").unwrap()),
        later,
    ]);
    engine.set_aux_hint_mode(AuxHintMode::Full);
    let chapter = candidates(&engine)
        .into_iter()
        .find(|c| c.text == "章")
        .unwrap();
    assert_eq!(chapter.aux_code.as_deref(), Some("lu"));
    assert_eq!(chapter.aux_hint, None);
    engine.set_aux_hint_mode(AuxHintMode::Off);
    assert!(candidates(&engine).iter().all(|c| c.aux_hint.is_none()));
}

#[test]
fn converted_glyph_does_not_keep_the_original_glyphs_decomposition() {
    let mut engine = engine();
    engine.set_aux_hint_mode(AuxHintMode::Full);
    engine.set_input("uu");
    assert!(
        candidates(&engine)
            .iter()
            .any(|c| c.text == "树" && c.aux_hint.as_deref() == Some("木又寸"))
    );
    engine.set_traditional_mode(true);
    let tree = candidates(&engine)
        .into_iter()
        .find(|c| c.text == "樹")
        .unwrap();
    assert_eq!(tree.aux_hint, None);
    assert_eq!(engine.commit(&tree), "樹");
}
