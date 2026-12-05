//! 候选右键与 Control 点按；使用当前会话提供的原生菜单请求。
use super::CandidateView;
use crate::candidates::menu::{self, MenuRequest};
use objc2::{DefinedClass, MainThreadMarker};
use objc2_app_kit::NSEvent;
use qingjian_render::HitTarget;
pub type ContextHandler = Box<dyn Fn(usize) -> Option<MenuRequest>>;
impl CandidateView {
    pub fn set_context_handler(&self, handler: ContextHandler) {
        *self.ivars().on_context.borrow_mut() = Some(handler);
    }
    pub(super) fn right_clicked(&self, event: &NSEvent) {
        if self.ivars().frame.borrow().is_panel() {
            return;
        }
        let target = self.hit_candidate(event);
        let offset = match target {
            Some(
                HitTarget::Candidate(offset)
                | HitTarget::Translation {
                    candidate: offset, ..
                },
            ) => offset,
            None => return,
        };
        let request = self
            .ivars()
            .on_context
            .borrow()
            .as_ref()
            .and_then(|handler| handler(offset));
        if let Some(request) = request {
            menu::show(MainThreadMarker::from(self), self, event, request);
        }
    }
}
