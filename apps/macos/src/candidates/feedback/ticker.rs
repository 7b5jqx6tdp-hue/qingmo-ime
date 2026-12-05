//! 动画计时器只弱引用显示状态；没有反馈时停止，不把浮窗生命周期挂在 IMK 上。

use super::state::State;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained, sel,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSRunLoop, NSRunLoopCommonModes, NSTimer};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
    time::{Duration, Instant},
};

define_class!(
    // SAFETY: 显示与回调都在 AppKit 主线程，目标不拥有 State。
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Weak<RefCell<State>>]
    struct FeedbackTicker;

    impl FeedbackTicker {
        #[unsafe(method(tick:))]
        fn tick(&self, _timer: Option<&NSTimer>) {
            if let Some(state) = self.ivars().upgrade()
                && crate::imk::catch_panic("并击反馈动画", || state.borrow_mut().tick(Instant::now())).is_none()
            {
                state.borrow_mut().clear();
            }
        }
    }
    unsafe impl NSObjectProtocol for FeedbackTicker {}
);

pub(super) fn schedule(
    state: &Rc<RefCell<State>>,
    delay: Duration,
    repeats: bool,
    mtm: MainThreadMarker,
) -> Retained<NSTimer> {
    let target = mtm
        .alloc::<FeedbackTicker>()
        .set_ivars(Rc::downgrade(state));
    // SAFETY: NSObject 的指定初始化，tick: 的签名与 NSTimer 一致。
    let target: Retained<FeedbackTicker> = unsafe { msg_send![super(target), init] };
    let timer = unsafe {
        NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(
            delay.as_secs_f64(),
            &target,
            sel!(tick:),
            None,
            repeats,
        )
    };
    unsafe {
        NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
    }
    timer
}
