//! 将事件发生时间换成并击使用的单调时间，排队后不能改用回调处理时间。

use objc2_app_kit::NSEvent;
use objc2_foundation::NSProcessInfo;
use std::cell::Cell;
use std::time::{Duration, Instant};

pub(super) fn occurred(event: &NSEvent) -> Instant {
    let now = Instant::now();
    let occurred = from_timestamp(
        event.timestamp(),
        NSProcessInfo::processInfo().systemUptime(),
        now,
    );
    note_queue_age(now.saturating_duration_since(occurred), now);
    occurred
}

fn note_queue_age(age: Duration, now: Instant) {
    // 一次阻塞可能积压很多按键，最多每秒记一条，诊断本身不能拖慢队列。
    thread_local! { static LAST_WARNING: Cell<Option<Instant>> = const { Cell::new(None) }; }
    if age < Duration::from_millis(100) {
        return;
    }
    LAST_WARNING.with(|last| {
        if last.get().is_none_or(|previous| {
            now.saturating_duration_since(previous) >= Duration::from_secs(1)
        }) {
            last.set(Some(now));
            tracing::warn!(ms = age.as_millis(), "输入事件排队延迟");
        }
    });
}

fn from_timestamp(timestamp: f64, uptime: f64, now: Instant) -> Instant {
    // NSEvent 与 systemUptime 都以系统启动为零点；排队后的回调时间不是按键时间。
    // 合成事件可能不带有效时间戳，保留原来即时处理的回退。
    if !timestamp.is_finite() || timestamp <= 0.0 || !uptime.is_finite() {
        return now;
    }
    let Ok(age) = Duration::try_from_secs_f64(uptime - timestamp) else {
        return now;
    };
    now.checked_sub(age).unwrap_or(now)
}

#[cfg(test)]
mod tests;
