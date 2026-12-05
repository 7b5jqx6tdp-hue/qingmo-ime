//! macOS 兼容并击：仅依赖 KeyDown，以短时间窗口结算，映射和候选继续交给 Core。

mod keys;
mod preedit;
mod state;
mod timer;

pub(super) use state::ChordState;

use std::time::{Duration, Instant};

use objc2::{DefinedClass, msg_send, rc::Retained, runtime::AnyObject};
use objc2_app_kit::{NSEvent, NSEventMask, NSEventModifierFlags, NSEventType};
use objc2_foundation::NSTimer;
use qingjian_core::chord::{Action, Stroke};

use super::QingjianInputController;
use crate::host;
use crate::imk::{TextClient, modifiers, secure_input};

pub(super) fn event_mask(enabled: bool) -> NSEventMask {
    if enabled {
        NSEventMask::KeyDown
            | NSEventMask::FlagsChanged
            | NSEventMask::LeftMouseDown
            | NSEventMask::RightMouseDown
            | NSEventMask::OtherMouseDown
    } else {
        NSEventMask::KeyDown
    }
}

impl QingjianInputController {
    pub(super) fn chord_enabled(&self) -> bool {
        host::with(|h| h.settings.config().general.chord_enabled).unwrap_or(false)
    }

    pub(super) fn dispatch_chord(&self, event: &NSEvent, client: TextClient<'_>) -> Option<bool> {
        let enabled = self.chord_enabled();
        if !enabled && !self.ivars().borrow().window.pending() {
            return (event.r#type() != NSEventType::KeyDown).then_some(false);
        }
        let flags = event.modifierFlags();
        let caps = flags.contains(NSEventModifierFlags::CapsLock);
        let secure = secure_input::enabled();
        if !enabled || caps || secure {
            self.cancel_chord(client);
        }
        match event.r#type() {
            NSEventType::FlagsChanged => {
                self.flush_chord(client);
                Some(false)
            }
            NSEventType::LeftMouseDown
            | NSEventType::RightMouseDown
            | NSEventType::OtherMouseDown => {
                if enabled {
                    self.flush_chord(client);
                    // 非默认事件掩码会停用 IMK 的组句外点击处理，须补回原行为。
                    if !client.point_in_marked_text(NSEvent::mouseLocation()) {
                        self.commit_raw(client);
                    }
                }
                Some(false)
            }
            NSEventType::KeyDown => {
                if !enabled {
                    return None;
                }
                let key = event.keyCode();
                let repeat = event.isARepeat();
                let occurred = crate::imk::event_time::occurred(event);
                // run loop 忙碌时计时器可能晚到；先按期限分组，同键的第二次真实按下也不能被吞。
                let previous = self
                    .ivars()
                    .borrow_mut()
                    .window
                    .before_press(key, repeat, occurred);
                if let Some(stroke) = previous {
                    self.ivars().borrow_mut().stop_timer();
                    self.emit_chord(stroke, client);
                }
                let plain = !flags.intersects(
                    NSEventModifierFlags::Command
                        | NSEventModifierFlags::Control
                        | NSEventModifierFlags::Option
                        | NSEventModifierFlags::Shift
                        | NSEventModifierFlags::Function,
                );
                let ready = !caps
                    && !secure
                    && plain
                    && host::with(|h| h.translation.is_none() && h.engine.chord_available())
                        .unwrap_or(false);
                let character = keys::character(key).filter(|c| {
                    self.ivars().borrow().window.takes(*c)
                        && event
                            .characters()
                            .is_some_and(|text| text.to_string() == c.to_string())
                });
                if ready && let Some(character) = character {
                    let delay = host::with(|h| {
                        Duration::from_millis(u64::from(
                            h.settings.config().general.chord_window_ms(),
                        ))
                    })
                    .unwrap_or(Duration::from_millis(30));
                    let action = self
                        .ivars()
                        .borrow_mut()
                        .window
                        .press(key, character, repeat, occurred, delay);
                    if action == Action::Pending {
                        host::with(|h| h.clear_notice());
                    }
                    return Some(self.apply_chord_action(action, client, occurred));
                }
                if plain && matches!(key, 51 | 53) && self.ivars().borrow().window.pending() {
                    self.cancel_chord(client);
                    return Some(true);
                }
                self.flush_chord(client);
                None
            }
            _ => Some(false),
        }
    }

    fn arm_chord_timer(&self, clock: Instant) {
        let deadline = {
            let mut state = self.ivars().borrow_mut();
            state.stop_timer();
            state.window.deadline()
        };
        if let Some(end) = deadline {
            let timer = timer::schedule(self, end.saturating_duration_since(clock));
            self.ivars().borrow_mut().timer = Some(timer);
        }
    }

    pub(super) fn chord_timer_fired(&self, fired: &NSTimer) {
        let _latency = crate::imk::LatencySpan::new("chord.timer_fired");
        {
            let mut state = self.ivars().borrow_mut();
            if !state
                .timer
                .as_deref()
                .is_some_and(|current| std::ptr::eq(current, fired))
            {
                return;
            }
            state.stop_timer();
        }
        if !self.is_active() {
            self.ivars().borrow_mut().cancel();
            return;
        }
        let ready = self.chord_enabled()
            && !modifiers::caps_lock_on()
            && !secure_input::enabled()
            && host::with(|h| h.translation.is_none() && h.engine.chord_available())
                .unwrap_or(false);
        // SAFETY: IMK 控制器提供当前会话的客户端；不跨计时器保存 sender 的借用。
        let object: Option<Retained<AnyObject>> = unsafe { msg_send![self, client] };
        let Some(object) = object else {
            self.reset_chord();
            return;
        };
        let client = TextClient::new(&object);
        if !ready {
            self.cancel_chord(client);
            return;
        }
        let stroke = self.ivars().borrow_mut().window.expire(Instant::now());
        if let Some(stroke) = stroke {
            self.emit_chord(stroke, client);
        } else {
            self.arm_chord_timer(Instant::now());
        }
    }

    fn apply_chord_action(
        &self,
        action: Action,
        client: TextClient<'_>,
        occurred: Instant,
    ) -> bool {
        match action {
            Action::Pass => false,
            Action::Consumed => true,
            Action::Pending => {
                let pending = self.ivars().borrow().window.raw();
                let deadline = self.ivars().borrow().window.deadline();
                let stable = host::with(|h| preedit::stable(h).0).unwrap_or_default();
                // 首键同步建立原生组字；Electron/RPC 编辑器才不会再把它当普通字母转发。
                preedit::pending(self.ivars(), client, &stable, &pending);
                // RPC 中可能失焦或处理了下一键，不能恢复已经取消/替换的组。
                let unchanged = {
                    let state = self.ivars().borrow();
                    state.window.raw() == pending && state.window.deadline() == deadline
                };
                if unchanged {
                    // 分组用物理时刻；唤醒保留送达预算，不立刻结算积压组。
                    self.arm_chord_timer(occurred);
                }
                true
            }
            Action::Emit(stroke) => {
                self.ivars().borrow_mut().stop_timer();
                self.emit_chord(stroke, client);
                true
            }
        }
    }

    fn emit_chord(&self, stroke: Stroke, client: TextClient<'_>) {
        let _latency = crate::imk::LatencySpan::new("chord.emit");
        self.note_application(&client);
        let Some((mapped, started, keys, flykey)) = host::with(|h| {
            let _latency = crate::imk::LatencySpan::new("core.push_chord");
            let started = !h.engine.is_composing();
            let keys = h.engine.chord_keys(&stroke);
            let mapped = h.engine.push_chord(&stroke);
            let flykey = mapped.then(|| h.engine.completed_flykey()).flatten();
            h.indicator.update();
            (mapped, started, keys, flykey)
        }) else {
            return;
        };
        if mapped {
            self.refresh_input(client, started);
            self.show_input_feedback(
                keys.as_deref().map(|keys| (stroke.raw.as_str(), keys)),
                flykey.as_ref(),
            );
        } else {
            for character in stroke.raw.chars() {
                let text = character.to_string();
                if !self.handle_text(&text, client) {
                    client.insert_text(&text);
                }
            }
            // 标点直出可能只插入正文、不触发 refresh；仍需刷新候选窗口。
            self.render(client);
        }
    }

    pub(super) fn flush_chord(&self, client: TextClient<'_>) {
        let stroke = self.ivars().borrow_mut().finish();
        if let Some(stroke) = stroke {
            self.emit_chord(stroke, client);
        }
    }

    pub(super) fn cancel_chord(&self, client: TextClient<'_>) {
        let cancelled = self.ivars().borrow_mut().cancel();
        host::with(|h| h.window.clear_input_feedback());
        if cancelled {
            if let Some((text, cursor, inline)) = host::with(|h| {
                let (text, cursor) = preedit::stable(h);
                (text, cursor, h.preedit_mode.inline())
            }) {
                preedit::restore(client, &text, cursor, inline);
            }
            self.render(client);
        }
    }

    pub(super) fn reset_chord(&self) {
        self.ivars().borrow_mut().cancel();
        host::with(|h| h.window.clear_input_feedback());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2::{ClassType, sel};

    #[test]
    fn timer_selector_is_registered_on_the_real_controller() {
        let available: bool = unsafe {
            msg_send![QingjianInputController::class(), instancesRespondToSelector: sel!(chordTimeout:)]
        };
        assert!(available);
    }

    #[test]
    fn compatibility_input_does_not_require_key_up() {
        assert_eq!(event_mask(false), NSEventMask::KeyDown);
        let mask = event_mask(true);
        assert!(!mask.contains(NSEventMask::KeyUp));
        assert!(mask.contains(NSEventMask::KeyDown | NSEventMask::FlagsChanged));
        assert!(mask.contains(
            NSEventMask::LeftMouseDown | NSEventMask::RightMouseDown | NSEventMask::OtherMouseDown
        ));
    }
}
