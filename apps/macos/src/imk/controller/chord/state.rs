//! 每个 IMK 会话独立的时间窗口及一次性定时器；取消时一并释放目标引用。

use objc2::rc::Retained;
use objc2_foundation::NSTimer;
use qingjian_core::chord::{Stroke, TimedComposer};

#[derive(Default)]
pub struct ChordState {
    pub window: TimedComposer,

    pub timer: Option<Retained<NSTimer>>,
}

impl ChordState {
    pub fn stop_timer(&mut self) {
        if let Some(timer) = self.timer.take() {
            timer.invalidate();
        }
    }

    pub fn finish(&mut self) -> Option<Stroke> {
        self.stop_timer();
        self.window.finish()
    }

    pub fn cancel(&mut self) -> bool {
        self.stop_timer();
        self.window.cancel()
    }
}

impl Drop for ChordState {
    fn drop(&mut self) {
        self.stop_timer();
    }
}
