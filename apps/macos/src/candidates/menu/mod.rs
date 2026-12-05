//! 候选管理使用原生 NSMenu；显示前释放视图和 Host 借用，关闭后再更改数据。
mod request;
mod target;
use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{NSEvent, NSMenu, NSMenuItem, NSView};
use objc2_foundation::NSString;
use qingjian_platform::candidate_menu::CandidateAction;
pub use request::MenuRequest;
use target::CandidateMenuTarget;

pub fn show(mtm: MainThreadMarker, view: &NSView, event: &NSEvent, request: MenuRequest) {
    let menu = NSMenu::new(mtm);
    menu.setAutoenablesItems(false);
    let target = CandidateMenuTarget::new(mtm);
    for action in request.actions {
        // SAFETY: target 在原生菜单循环结束前存活，选择器签名匹配。
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                mtm.alloc(),
                &NSString::from_str(action.label()),
                Some(sel!(chooseCandidateAction:)),
                &NSString::new(),
            )
        };
        item.setTag(action.id() as isize);
        unsafe { item.setTarget(Some(&target)) };
        menu.addItem(&item);
    }
    NSMenu::popUpContextMenu_withEvent_forView(&menu, event, view);
    if let Some(action) = CandidateAction::from_id(target.selected()) {
        (request.perform)(action);
    }
}
