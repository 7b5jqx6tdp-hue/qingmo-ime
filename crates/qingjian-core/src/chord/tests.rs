//! 按键生命周期与墨奇映射的回归验证。

use super::{Action, Composer, FinishMode, Stroke, mapping};
use crate::shuangpin::Scheme;

const ALL: FinishMode = FinishMode::AllReleased;
const FIRST: FinishMode = FinishMode::FirstReleased;

fn emitted(action: Action) -> Stroke {
    match action {
        Action::Emit(stroke) => stroke,
        other => panic!("没有结算: {other:?}"),
    }
}

#[test]
fn mapping_follows_the_pinned_moqi_algebra_in_either_press_order() {
    for (raw, mapped) in [
        ("qfi", "pi"),
        ("acji", "me"),
        ("a;", "aa"),
        ("adkl", "kd"),
        ("avnl", "nv"),
    ] {
        assert_eq!(mapping::translate(raw).as_deref(), Some(mapped), "{raw}");
        let reverse: String = raw.chars().rev().collect();
        assert_eq!(mapping::translate(&reverse).as_deref(), Some(mapped));
    }
}

#[test]
fn all_mirrored_keys_match_the_reference_tables() {
    for (raw, key) in [
        ("at", 'y'),
        ("ar", 'u'),
        ("ae", 'i'),
        ("aw", 'o'),
        ("qf", 'p'),
        ("as", 'l'),
        ("ad", 'k'),
        ("af", 'j'),
        ("ag", 'h'),
        ("ac", 'm'),
        ("av", 'n'),
        ("jp", 'q'),
        ("jo", 'w'),
        ("ji", 'e'),
        ("ul", 'r'),
        ("yl", 't'),
        ("l;", 's'),
        ("kl", 'd'),
        ("jk", 'f'),
        ("hl", 'g'),
        ("mk", 'z'),
        ("nk", 'x'),
        ("ml", 'c'),
        ("nl", 'v'),
        ("ni", 'b'),
    ] {
        assert_eq!(mapping::translate(raw), Some(key.to_string()), "{raw}");
    }
}

#[test]
fn single_keys_and_unknown_or_invalid_groups_fall_back_unchanged() {
    for raw in [
        ";", "a", ",", "'", "a/,", "dfg", "zzq", "💧", "di", "ge", "vd", "yq",
    ] {
        let stroke = Stroke { raw: raw.into() };
        assert_eq!(stroke.mapped(Scheme::Ziranma.layout()), None, "{raw}");
        assert_eq!(stroke.raw, raw);
    }
    assert_eq!(
        Stroke { raw: "a;".into() }
            .mapped(Scheme::Ziranma.layout())
            .as_deref(),
        Some("aa")
    );
}

#[test]
fn serial_press_release_produces_one_original_key_each_time() {
    let mut c = Composer::default();
    for key in ['d', 'i', ';'] {
        assert_eq!(c.press(key as u16, key, ALL), Action::Pending);
        assert_eq!(emitted(c.release(key as u16)).raw, key.to_string());
        assert!(!c.tracking());
    }
    assert_eq!(c.release(999), Action::Pass);
}

#[test]
fn all_release_waits_for_last_owned_key_and_ignores_repeat() {
    let mut c = Composer::default();
    c.press(1, 'q', ALL);
    c.press(2, 'f', ALL);
    c.press(3, 'i', ALL);
    assert_eq!(c.press(2, 'f', ALL), Action::Consumed);
    assert_eq!(c.preview(), "q + f + i");
    assert_eq!(c.release(2), Action::Consumed);
    assert_eq!(c.release(99), Action::Pass);
    assert_eq!(c.release(1), Action::Consumed);
    assert_eq!(emitted(c.release(3)).raw, "qfi");
    assert!(!c.pending());
    assert!(!c.tracking());
}

#[test]
fn first_release_finishes_once_and_old_release_cannot_finish_next_group() {
    let mut c = Composer::default();
    c.press(1, 'd', FIRST);
    c.press(2, 'i', FIRST);
    assert_eq!(emitted(c.release(1)).raw, "di");
    assert!(c.owns(2));
    c.press(3, 'a', FIRST);
    c.press(4, ';', FIRST);
    assert_eq!(c.release(2), Action::Consumed);
    assert!(c.pending());
    assert_eq!(emitted(c.release(3)).raw, "a;");
    assert_eq!(c.release(4), Action::Consumed);
    assert!(!c.tracking());
}

#[test]
fn flush_and_cancel_preserve_consumed_down_up_pairing() {
    let mut c = Composer::default();
    c.press(1, 'a', ALL);
    c.press(2, ';', ALL);
    assert_eq!(c.flush().unwrap().raw, "a;");
    assert!(c.tracking());
    assert!(!c.pending());
    assert_eq!(c.release(1), Action::Consumed);
    assert_eq!(c.release(2), Action::Consumed);
    c.press(1, 'd', ALL);
    assert!(c.cancel());
    assert!(!c.cancel());
    assert_eq!(c.release(1), Action::Consumed);
    c.press(2, 'i', ALL);
    c.reset();
    assert_eq!(c.release(2), Action::Pass);
    assert!(c.preview().is_empty());
}

#[test]
fn release_then_repress_of_same_physical_key_can_start_next_group() {
    let mut c = Composer::default();
    c.press(1, 'd', FIRST);
    c.press(2, 'i', FIRST);
    c.release(1);
    assert_eq!(c.press(1, 'd', FIRST), Action::Pending);
    assert_eq!(c.release(2), Action::Consumed);
    assert_eq!(emitted(c.release(1)).raw, "d");
}

#[test]
fn finish_preference_is_frozen_until_group_ends() {
    let mut c = Composer::default();
    c.press(1, 'd', ALL);
    c.press(2, 'i', FIRST);
    assert_eq!(c.release(1), Action::Consumed);
    assert_eq!(emitted(c.release(2)).raw, "di");
    assert_eq!(c.press(99, '1', ALL), Action::Pass);
    assert!(!c.tracking());
}
