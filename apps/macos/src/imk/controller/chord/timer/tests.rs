//! 实际运行 Foundation run loop，确认没有 KeyUp 时计时回调仍到达、取消后不再回调。

use std::cell::Cell;
use std::time::Duration;

use objc2::{AnyThread, DefinedClass, define_class, msg_send, rc::Retained};
use objc2_foundation::{NSDate, NSObject, NSObjectProtocol, NSRange, NSRunLoop, NSString, NSTimer};

use super::schedule;

define_class!(
    // SAFETY: NSObject 允许子类化；所有读写均在创建本探针的线程中。
    #[unsafe(super(NSObject))]
    #[ivars = Cell<u32>]
    struct TimerProbe;

    impl TimerProbe {
        #[unsafe(method(chordTimeout:))]
        fn fired(&self, _timer: Option<&NSTimer>) { self.ivars().set(self.ivars().get() + 1); }

        #[unsafe(method(setMarkedText:selectionRange:replacementRange:))]
        fn marked(&self, _text: &NSString, _selection: NSRange, _replacement: NSRange) {
            // 同步 IMK 客户端调用可能服务嵌套 run loop，模拟应用迟迟回话。
            NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.03));
        }
    }
    unsafe impl NSObjectProtocol for TimerProbe {}
);

impl TimerProbe {
    fn new() -> Retained<Self> {
        let object = Self::alloc().set_ivars(Cell::new(0));
        // SAFETY: NSObject 的指定初始化。
        unsafe { msg_send![super(object), init] }
    }
}

#[test]
fn run_loop_delivers_one_timeout_and_respects_invalidation() {
    let target = TimerProbe::new();
    let cancelled = schedule(&target, Duration::from_millis(2));
    cancelled.invalidate();
    let timer = schedule(&target, Duration::from_millis(5));
    NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.04));
    assert_eq!(target.ivars().get(), 1);
    assert!(!timer.isValid());
    NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.02));
    assert_eq!(target.ivars().get(), 1);
}

#[test]
fn pending_client_roundtrip_cannot_reenter_chord_timeout() {
    use crate::imk::{
        TextClient,
        controller::chord::{ChordState, preedit},
    };
    use std::cell::RefCell;
    let target = TimerProbe::new();
    let state = RefCell::new(ChordState::default());
    state.borrow_mut().timer = Some(schedule(&target, Duration::from_millis(2)));
    preedit::pending(&state, TextClient::new(&target), "", "j");
    assert_eq!(
        target.ivars().get(),
        0,
        "原生预编辑写入尚未返回，不允许并击计时器重入结算"
    );
    let timer = schedule(&target, Duration::from_millis(2));
    NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.03));
    assert_eq!(target.ivars().get(), 1);
    assert!(!timer.isValid());
}
