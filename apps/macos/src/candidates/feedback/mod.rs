//! 并击成功后的独立视觉反馈；每次成功一条、最多两条，输入处理不等待动画。

mod place;
mod state;
mod ticker;
mod timeline;
mod toast;

use crate::candidates::bounds::ViewBounds;
use objc2::MainThreadMarker;
use objc2_app_kit::NSImage;
use objc2_foundation::NSRect;
use state::State;
use std::{cell::RefCell, rc::Rc, time::Duration};

pub(super) struct Feedback {
    state: Rc<RefCell<State>>,

    mtm: MainThreadMarker,
}

impl Feedback {
    pub fn new(mtm: MainThreadMarker) -> Self {
        Self {
            state: Rc::new(RefCell::new(State::new(mtm))),
            mtm,
        }
    }

    pub fn enabled(&self) -> bool {
        self.state.borrow().enabled
    }

    pub fn configure(&self, enabled: bool, duration_ms: u16, animations: bool) {
        let mut state = self.state.borrow_mut();
        let duration = Duration::from_millis(u64::from(duration_ms.clamp(300, 1200)));
        if (state.enabled, state.duration, state.animations) != (enabled, duration, animations) {
            state.clear();
        }
        state.enabled = enabled;
        state.duration = duration;
        state.animations = animations;
    }

    pub fn show(
        &self,
        image: &NSImage,
        bounds: ViewBounds,
        candidate: NSRect,
        caret: NSRect,
        screen: NSRect,
    ) {
        let (animate, duration) = {
            let mut state = self.state.borrow_mut();
            if !state.show(image, bounds, candidate, caret, screen) {
                return;
            }
            state.stop_timer();
            (state.animate(), state.duration)
        };
        let delay = if animate {
            Duration::from_millis(16)
        } else {
            duration
        };
        let timer = ticker::schedule(&self.state, delay, animate, self.mtm);
        self.state.borrow_mut().timer = Some(timer);
    }

    pub fn clear(&self) {
        self.state.borrow_mut().clear();
    }
}
