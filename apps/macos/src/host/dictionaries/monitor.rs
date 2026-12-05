//! 偏好设置在前台时独立轮询词库重组结果，不依赖输入法激活状态。

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_foundation::{NSObject, NSObjectProtocol, NSTimer};

pub struct DictionaryMonitor {
    timer: Option<Retained<NSTimer>>,

    mtm: MainThreadMarker,
}

impl DictionaryMonitor {
    pub fn new(mtm: MainThreadMarker) -> Self {
        Self { timer: None, mtm }
    }

    pub fn start(&mut self) {
        if self.timer.is_some() {
            return;
        }
        let target = DictionaryTick::new(self.mtm);
        self.timer = Some(unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                0.2,
                &target,
                sel!(tick:),
                None,
                true,
            )
        });
    }

    pub fn stop(&mut self) {
        if let Some(timer) = self.timer.take() {
            timer.invalidate();
        }
    }
}

define_class!(
    // SAFETY: NSObject 没有子类化要求；回调只在主线程运行。
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = ()]
    struct DictionaryTick;

    impl DictionaryTick {
        #[unsafe(method(tick:))]
        fn tick(&self, _timer: Option<&AnyObject>) {
            let _ = crate::imk::catch_panic("词库加载", || {
                crate::host::with(|host| host.poll_dictionary_load())
            });
        }
    }

    unsafe impl NSObjectProtocol for DictionaryTick {}
);

impl DictionaryTick {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}
