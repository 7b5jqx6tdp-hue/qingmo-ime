//! 将一次性结算放到当前 run loop 的 common modes，取消的旧计时器不会结算新组。

use std::time::Duration;

use objc2::{rc::Retained, runtime::AnyObject, sel};
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};

pub(super) fn schedule(target: &AnyObject, delay: Duration) -> Retained<NSTimer> {
    // SAFETY: 生产目标是实现 chordTimeout: 的控制器，回调签名为 (NSTimer) -> void。
    let timer = unsafe {
        NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(
            delay.as_secs_f64().max(0.000_001),
            target,
            sel!(chordTimeout:),
            None,
            false,
        )
    };
    // SAFETY: 控制器回调和定时器都在同一主线程；common modes 也覆盖菜单跟踪。
    unsafe {
        NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
    }
    timer
}

#[cfg(test)]
mod tests;
