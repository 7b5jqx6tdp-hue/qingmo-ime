//! 两键物理间隔大于窗口，哪怕同一瞬间处理，也必须分成串击。
use super::from_timestamp;
use qingjian_core::chord::{Action, TimedComposer};
use qingjian_core::shuangpin::Scheme;
use std::time::{Duration, Instant};

#[test]
fn queued_events_keep_their_original_spacing() {
    let now = Instant::now();
    let a = from_timestamp(100.0, 100.5, now);
    let b = from_timestamp(100.12, 100.5, now);
    let mut collector = TimedComposer::default();
    assert_eq!(
        collector.press(38, 'j', false, a, Duration::from_millis(40)),
        Action::Pending
    );
    assert_eq!(collector.before_press(34, false, b).unwrap().raw, "j");
    assert_eq!(
        collector.press(34, 'i', false, b, Duration::from_millis(40)),
        Action::Pending
    );
    assert_eq!(collector.finish().unwrap().raw, "i");
}

#[test]
fn genuine_chord_still_fits_window_after_queue_delay() {
    let now = Instant::now();
    let a = from_timestamp(100.0, 100.5, now);
    let b = from_timestamp(100.02, 100.5, now);
    let mut collector = TimedComposer::default();
    collector.press(38, 'j', false, a, Duration::from_millis(40));
    assert!(collector.before_press(34, false, b).is_none());
    collector.press(34, 'i', false, b, Duration::from_millis(40));
    assert_eq!(
        collector.finish().unwrap().mapped(Scheme::Ziranma.layout()),
        Some("e".into())
    );
}

#[test]
fn invalid_or_synthetic_timestamps_fall_back_without_panicking() {
    let now = Instant::now();
    for (timestamp, uptime) in [
        (0.0, 100.0),
        (-1.0, 100.0),
        (f64::NAN, 100.0),
        (f64::INFINITY, 100.0),
        (101.0, 100.0),
        (1.0, f64::NAN),
        (1.0, f64::INFINITY),
        (1.0, f64::MAX),
    ] {
        assert_eq!(from_timestamp(timestamp, uptime, now), now);
    }
    assert_eq!(from_timestamp(100.0, 100.0, now), now);
    let age = now.duration_since(from_timestamp(99.5, 100.0, now));
    assert_eq!(age, Duration::from_millis(500));
}
