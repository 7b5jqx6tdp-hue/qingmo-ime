//! 原生弹出菜单只记录选中项，避免在 AppKit 嵌套菜单循环中借用 Host。
use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::NSMenuItem;
use objc2_foundation::{NSObject, NSObjectProtocol};
use std::cell::Cell;

define_class!(
    // SAFETY: NSObject 允许子类化，无 Drop；所有访问在主线程。
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Cell<u32>]
    pub struct CandidateMenuTarget;
    impl CandidateMenuTarget {
        #[unsafe(method(chooseCandidateAction:))]
        fn choose(&self, sender: &NSMenuItem) { self.ivars().set(sender.tag() as u32); }
    }
    unsafe impl NSObjectProtocol for CandidateMenuTarget {}
);
impl CandidateMenuTarget {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(Cell::new(0));
        unsafe { msg_send![super(this), init] }
    }
    pub fn selected(&self) -> u32 {
        self.ivars().get()
    }
}
