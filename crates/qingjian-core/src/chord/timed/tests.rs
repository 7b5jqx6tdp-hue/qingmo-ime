//! 无 KeyUp 的输入序列必须能自动结算，并在每个输入边界恢复到可继续状态。

use std::time::{Duration, Instant};

use super::TimedComposer;
use crate::chord::Action;

const DELAY: Duration = Duration::from_millis(100);

fn at(start: Instant, ms: u64) -> Instant {
    start + Duration::from_millis(ms)
}

#[test]
fn no_key_up_still_emits_and_the_same_keys_work_again() {
    let start = Instant::now();
    let mut c = TimedComposer::default();
    for cycle in 0..3 {
        let now = at(start, cycle * 200);
        assert_eq!(c.press(2, 'd', false, now, DELAY), Action::Pending);
        c.press(34, 'i', false, at(now, 20), DELAY);
        assert!(c.expire(at(now, 99)).is_none());
        assert_eq!(c.expire(at(now, 100)).unwrap().raw, "di");
        assert!(!c.pending());
        assert!(c.deadline().is_none());
    }
}

#[test]
fn first_key_fixes_deadline_and_late_timer_splits_the_next_key() {
    let start = Instant::now();
    let mut c = TimedComposer::default();
    c.press(12, 'q', false, start, DELAY);
    c.press(3, 'f', false, at(start, 80), DELAY);
    assert_eq!(c.deadline(), Some(at(start, 100)));
    assert_eq!(
        c.press(3, 'f', true, at(start, 90), DELAY),
        Action::Consumed
    );
    assert!(c.expire(at(start, 99)).is_none());
    assert_eq!(c.before_press(34, false, at(start, 160)).unwrap().raw, "qf");
    c.press(34, 'i', false, at(start, 160), DELAY);
    assert_eq!(c.raw(), "i");
    assert!(c.expire(at(start, 259)).is_none());
    assert_eq!(c.expire(at(start, 260)).unwrap().raw, "i");
    assert!(!c.pending());
}

#[test]
fn compact_window_finishes_at_first_key_even_with_a_late_joiner() {
    let start = Instant::now();
    let mut c = TimedComposer::default();
    let delay = Duration::from_millis(30);
    c.press(5, 'g', false, start, delay);
    c.press(14, 'e', false, at(start, 25), delay);
    assert_eq!(c.raw(), "ge");
    assert!(c.expire(at(start, 29)).is_none());
    assert_eq!(c.expire(at(start, 30)).unwrap().raw, "ge");
}

#[test]
fn force_finish_and_cancel_both_allow_the_next_identical_group() {
    let start = Instant::now();
    let mut c = TimedComposer::default();
    for cancelled in [false, true, false, true] {
        c.press(2, 'd', false, start, DELAY);
        c.press(34, 'i', false, start, DELAY);
        if cancelled {
            assert!(c.cancel());
        } else {
            assert_eq!(c.finish().unwrap().raw, "di");
        }
        assert!(c.before_press(2, false, start).is_none());
        assert!(c.expire(at(start, 200)).is_none());
    }
}

#[test]
fn repeated_actual_press_of_same_key_is_two_serial_keys() {
    let start = Instant::now();
    let mut c = TimedComposer::default();
    c.press(0, 'a', false, start, DELAY);
    assert_eq!(c.before_press(0, false, at(start, 20)).unwrap().raw, "a");
    c.press(0, 'a', false, at(start, 20), DELAY);
    assert_eq!(c.expire(at(start, 120)).unwrap().raw, "a");
}

#[test]
fn late_timer_cannot_merge_a_new_group_after_the_deadline() {
    let start = Instant::now();
    let mut c = TimedComposer::default();
    c.press(2, 'd', false, start, DELAY);
    assert_eq!(c.before_press(34, false, at(start, 110)).unwrap().raw, "d");
    c.press(34, 'i', false, at(start, 110), DELAY);
    assert!(c.expire(at(start, 120)).is_none());
    assert_eq!(c.expire(at(start, 210)).unwrap().raw, "i");
}

#[test]
fn cancel_then_old_timeout_cannot_erase_a_new_chord() {
    let start = Instant::now();
    let mut c = TimedComposer::default();
    c.press(2, 'd', false, start, DELAY);
    c.cancel();
    c.press(34, 'i', false, at(start, 30), DELAY);
    assert!(c.expire(at(start, 100)).is_none());
    assert_eq!(c.preview(), "i");
    assert_eq!(c.expire(at(start, 130)).unwrap().raw, "i");
}

#[test]
fn commands_and_single_keys_do_not_create_phantom_groups() {
    let start = Instant::now();
    let mut c = TimedComposer::default();
    assert_eq!(c.press(49, ' ', false, start, DELAY), Action::Pass);
    assert!(c.deadline().is_none());
    assert_eq!(c.press(41, ';', false, start, DELAY), Action::Pass);
    assert!(c.expire(at(start, 100)).is_none());
    assert!(c.finish().is_none());
    assert!(!c.cancel());
}

#[test]
fn standalone_punctuation_never_opens_a_chord_preview() {
    let start = Instant::now();
    let mut c = TimedComposer::default();
    for (index, ch) in ",.;'[]/，。；‘【】".chars().enumerate() {
        assert!(!c.takes(ch), "{ch}");
        assert_eq!(c.press(index as u16, ch, false, start, DELAY), Action::Pass);
        assert!(!c.pending());
        assert!(c.preview().is_empty());
        assert!(c.expire(at(start, 200)).is_none());
        assert!(!c.cancel());
    }
}

#[test]
fn semicolon_is_reserved_for_mirroring_only_after_a_pending_letter() {
    use crate::shuangpin::Scheme;
    let start = Instant::now();
    let mut c = TimedComposer::default();
    c.press(0, 'a', false, start, DELAY);
    assert!(c.takes(';'));
    assert_eq!(
        c.press(41, ';', false, at(start, 10), DELAY),
        Action::Pending
    );
    let stroke = c.expire(at(start, 110)).unwrap();
    assert_eq!(
        stroke.mapped(Scheme::Ziranma.layout()).as_deref(),
        Some("aa")
    );
    assert!(!c.takes(';'));
    assert!(!c.takes(','));
}

#[test]
fn punctuation_does_not_extend_a_pending_letter_window() {
    let start = Instant::now();
    let mut c = TimedComposer::default();
    c.press(2, 'd', false, start, DELAY);
    for ch in [',', '.', '\'', '[', ']'] {
        assert_eq!(c.press(47, ch, false, at(start, 90), DELAY), Action::Pass);
    }
    assert_eq!(c.expire(at(start, 100)).unwrap().raw, "d");
}

#[test]
fn impossible_group_is_replayed_immediately_and_leaves_no_stale_deadline() {
    let start = Instant::now();
    let mut c = TimedComposer::default();
    assert_eq!(c.press(11, 'b', false, start, DELAY), Action::Pending);
    match c.press(7, 'x', false, at(start, 10), DELAY) {
        Action::Emit(stroke) => assert_eq!(stroke.raw, "bx"),
        other => panic!("未及时回退: {other:?}"),
    }
    assert!(!c.pending());
    assert!(c.deadline().is_none());
    assert!(c.expire(at(start, 100)).is_none());
    c.press(38, 'j', false, at(start, 110), DELAY);
    c.press(34, 'i', false, at(start, 115), DELAY);
    assert_eq!(c.expire(at(start, 210)).unwrap().raw, "ji");
}

#[test]
fn unmapped_partial_group_can_still_finish_as_a_three_key_chord() {
    use crate::shuangpin::Scheme;
    let start = Instant::now();
    let mut c = TimedComposer::default();
    c.press(5, 'g', false, start, DELAY);
    assert_eq!(
        c.press(14, 'e', false, at(start, 10), DELAY),
        Action::Pending
    );
    assert_eq!(
        c.press(0, 'a', false, at(start, 15), DELAY),
        Action::Pending
    );
    let stroke = c.expire(at(start, 100)).unwrap();
    assert_eq!(stroke.raw, "gea");
    assert_eq!(
        stroke.mapped(Scheme::Ziranma.layout()).as_deref(),
        Some("ig")
    );
}
