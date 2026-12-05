//! 并击转换后与原串击共用候选、辅码、学习与上屏边界。

use super::{engine, xiaohe};
use crate::{CodeScheme, chord::Stroke, shuangpin::Scheme};
use qingjian_dictionary::{AuxCodeTable, CodeTable};

fn stroke(raw: &str) -> Stroke {
    Stroke { raw: raw.into() }
}

#[test]
fn mirrored_chord_and_serial_keys_produce_identical_candidates() {
    for scheme in [Scheme::Xiaohe, Scheme::Ziranma] {
        let mut chord = engine();
        chord.set_shuangpin(Some(scheme));
        // ad + kl -> kd：小鹤 kai / 自然码 kuang。
        assert!(chord.push_chord(&stroke("adkl")));
        let mut serial = engine();
        serial.set_shuangpin(Some(scheme));
        serial.set_input("kd");
        assert_eq!(chord.composition().text(), serial.composition().text());
        let a = chord.query();
        let b = serial.query();
        assert_eq!(
            a.as_ref().map(|q| q.marked_text()),
            b.as_ref().map(|q| q.marked_text())
        );
        assert_eq!(a.map(|q| q.candidates.items), b.map(|q| q.candidates.items));
        // 只送入拼音，不自动上屏。
        assert!(!chord.composition().is_empty());
    }
}

#[test]
fn complete_chords_append_and_commit_with_existing_syllable_consumption() {
    let mut e = xiaohe();
    assert!(e.push_chord(&stroke("adkl"))); // kai -> kd
    assert!(e.push_chord(&stroke("f;"))); // fa -> fa
    let q = e.query().unwrap();
    let candidate = q
        .candidates
        .items
        .iter()
        .find(|c| c.text == "开发")
        .unwrap()
        .clone();
    assert_eq!(e.commit(&candidate), "开发");
    assert!(e.composition().is_empty());
}

#[test]
fn a_partial_syllable_or_cursor_inside_input_does_not_get_repaired_by_a_chord() {
    let mut e = xiaohe();
    e.set_input("n");
    assert!(!e.push_chord(&stroke("adkl")));
    assert_eq!(e.composition().text(), "n");
    e.set_input("ni");
    e.move_cursor_left();
    assert!(!e.chord_available());
    assert!(!e.push_chord(&stroke("adkl")));
    assert_eq!(e.composition().text(), "ni");
}

#[test]
fn shape_mixed_full_pinyin_and_custom_layout_stay_serial() {
    let mut e = engine();
    assert!(!e.chord_available());
    e.set_shuangpin(Some(Scheme::Xiaohe));
    assert!(e.chord_available());
    e.set_code_scheme(Some(CodeScheme::new(
        "test",
        CodeTable::parse("一\tg\t1\n").unwrap(),
    )));
    assert!(!e.chord_available());
    e.set_code_scheme(None);
    e.set_shuangpin_layout(Some(
        Scheme::Xiaohe.layout().clone().with_key("custom").into(),
    ));
    assert!(!e.chord_available());
}

#[test]
fn auxiliary_and_other_special_segments_are_never_chorded() {
    let mut e = xiaohe();
    e.set_aux_codes(vec![std::sync::Arc::new(
        AuxCodeTable::parse("开\tkg\n").unwrap(),
    )]);
    e.set_aux_enabled(true);
    e.set_input("kd");
    e.enter_aux();
    assert!(e.in_aux());
    assert!(!e.push_chord(&stroke("kg")));
    assert!(e.push_aux_code('k'));
    for input in ["no-way", "V1+2", "U4e00"] {
        e.clear();
        e.set_input(input);
        assert!(!e.chord_available(), "{input}");
    }
    e.clear();
    e.set_english_mode(true);
    e.set_input("word");
    assert!(!e.chord_available());
}

#[test]
fn unmapped_fast_serial_groups_keep_the_original_order() {
    for scheme in [Scheme::Ziranma, Scheme::Xiaohe] {
        let mut e = engine();
        e.set_shuangpin(Some(scheme));
        for raw in ["ge", "vd", "di", "nige", "vdge", "vx"] {
            e.clear();
            assert_eq!(e.chord_keys(&stroke(raw)), None, "{scheme:?}: {raw}");
            assert!(!e.push_chord(&stroke(raw)));
            assert!(e.composition().is_empty());
            for key in raw.chars() {
                e.push(key);
            }
            assert_eq!(e.composition().text(), raw);
        }
    }
}

#[test]
fn explicit_mirrors_win_even_when_raw_keys_are_valid_shuangpin() {
    for scheme in [Scheme::Ziranma, Scheme::Xiaohe] {
        let mut e = engine();
        e.set_shuangpin(Some(scheme));
        for (raw, keys) in [
            ("ji", "e"),
            ("ij", "e"),
            ("ni", "b"),
            ("kl", "d"),
            ("nl", "v"),
            ("adkl", "kd"),
            ("afnk", "jx"),
        ] {
            e.clear();
            assert_eq!(
                e.chord_keys(&stroke(raw)).as_deref(),
                Some(keys),
                "{scheme:?}: {raw}"
            );
            // 用于提示的查询不得提前写入引擎。
            assert!(e.composition().is_empty());
            assert!(e.push_chord(&stroke(raw)));
            assert_eq!(e.composition().text(), keys);
        }
    }
}

#[test]
fn preview_requires_a_real_mapping_and_uses_the_same_context_as_emission() {
    let mut e = xiaohe();
    for raw in ["j", "g", "ge", "vd", "bx"] {
        assert_eq!(e.chord_keys(&stroke(raw)), None, "{raw}");
    }
    e.set_input("n");
    assert_eq!(e.chord_keys(&stroke("adkl")), None);
    e.set_input("ni");
    assert_eq!(e.chord_keys(&stroke("adkl")).as_deref(), Some("kd"));
    assert_eq!(e.composition().text(), "ni");
}
