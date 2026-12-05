//! 双拼方案、飞键双读、原码分隔及约束展示凭据。
use super::*;
use crate::shuangpin::{MOQI_ZIRANMA_EQUIVALENCES, MOQI_ZIRANMA_FLYKEYS};

#[test]
fn shape_constraint_selects_actual_reading_of_dual_flykey() {
    let mut e = engine();
    e.set_dictionary(
        Dictionary::parse("居于\tju yu\t9000\n教育\tjiao yu\t8000\n教\tjiao\t1000\n育\tyu\t1000\n")
            .unwrap(),
    );
    let layout = Scheme::Ziranma
        .layout()
        .clone()
        .with_flykeys(MOQI_ZIRANMA_FLYKEYS)
        .unwrap()
        .with_equivalences(MOQI_ZIRANMA_EQUIVALENCES)
        .unwrap();
    e.set_shuangpin_layout(Some(Arc::new(layout)));
    e.set_aux_codes(vec![Arc::new(
        AuxCodeTable::from_pairs([
            ("居".into(), "uc".into()),
            ("教".into(), "lw".into()),
            ("育".into(), "bo".into()),
        ])
        .unwrap(),
    )]);
    e.set_input("jvyv");
    e.apply_positioned_aux_at(1, "l").unwrap();
    let query = e.query().unwrap();
    let target = query
        .candidates
        .items
        .iter()
        .find(|c| c.text == "教育")
        .unwrap();
    assert_eq!(target.syllables, ["jiao", "yu"]);
    assert!(!query.candidates.items.iter().any(|c| c.text == "居于"));
    let proof = e.positioned_aux_evidence(target).unwrap();
    assert_eq!(proof[0].character, '教');
    assert_eq!(proof[0].input_span, 0..2);
    assert_eq!(e.commit(target), "教育");
}

#[test]
fn other_layout_and_configured_menu_keys() {
    let mut e = engine();
    e.set_shuangpin(Some(Scheme::Xiaohe));
    e.set_input("kdfavj");
    e.apply_positioned_aux_at(3, "u").unwrap();
    assert!(texts(&e).contains(&"开发展".into()));
    e.set_positioned_aux_keys(crate::PositionedAuxKeys {
        locate: 'a',
        remove: 'b',
        clear: 'z',
    })
    .unwrap();
    menu(&mut e);
    e.positioned_aux_text('z');
    assert!(e.positioned_aux_constraints().is_empty());
    assert!(
        e.set_positioned_aux_keys(crate::PositionedAuxKeys {
            locate: 'a',
            remove: 'a',
            clear: 'z'
        })
        .is_err()
    );
}

#[test]
fn moving_scope_does_not_drop_later_constraints() {
    let mut e = engine();
    e.apply_positioned_aux_at(3, "u").unwrap();
    e.move_cursor_home();
    e.move_cursor_right();
    e.move_cursor_right();
    assert!(e.positioned_aux_constraints().is_empty());
    assert!(texts(&e).contains(&"开".into()));
    e.move_cursor_end();
    assert_eq!(e.positioned_aux_constraints().len(), 1);
}

#[test]
fn traditional_display_uses_original_character_for_constraint_evidence() {
    let mut e = engine();
    e.set_traditional_mode(true);
    e.apply_positioned_aux_at(3, "u").unwrap();
    let query = e.query().unwrap();
    let candidate = query
        .candidates
        .items
        .iter()
        .find(|c| c.text == "開發展")
        .unwrap();
    let proof = e.positioned_aux_evidence(candidate).unwrap();
    assert_eq!(proof[0].character, '展');
    assert_eq!(e.commit(candidate), "開發展");
}
