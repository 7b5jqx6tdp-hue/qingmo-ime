//! 无松键事件的兼容收集：首键固定期限，结算与取消同时清除按住记录。

use std::time::{Duration, Instant};

use super::{Action, Composer, FinishMode, Stroke, mapping};
use crate::chord::groups;

#[derive(Debug, Default)]
pub struct TimedComposer {
    composer: Composer,

    deadline: Option<Instant>,
}

impl TimedComposer {
    /// 普通标点保持直出；分号只在已有暂存字母时参与镜像组合。
    pub fn takes(&self, character: char) -> bool {
        character.is_ascii_lowercase() || (character == ';' && self.pending())
    }

    /// 在处理新 KeyDown 前结束过期组；同键重新按下也分成两组，长按连发除外。
    pub fn before_press(&mut self, id: u16, repeat: bool, now: Instant) -> Option<Stroke> {
        if !repeat && (self.composer.owns(id) || self.deadline.is_some_and(|end| now >= end)) {
            self.finish()
        } else {
            None
        }
    }

    pub fn press(
        &mut self,
        id: u16,
        character: char,
        repeat: bool,
        now: Instant,
        delay: Duration,
    ) -> Action {
        if !self.takes(character) {
            return Action::Pass;
        }
        if repeat {
            return if mapping::accepts(character) {
                Action::Consumed
            } else {
                Action::Pass
            };
        }
        let action = self.composer.press(id, character, FinishMode::AllReleased);
        if action == Action::Pending {
            // 仅在不可能补成任何镜像组时提前回退，不能把 ge 等潜在三键组截断。
            if !groups::can_complete(&self.composer.raw())
                && let Some(stroke) = self.finish()
            {
                return Action::Emit(stroke);
            }
            if self.deadline.is_none() {
                self.deadline = Some(now + delay);
            }
        }
        action
    }

    /// 超时回调可能晚到或早到；只结算已经到期的当前组。
    pub fn expire(&mut self, now: Instant) -> Option<Stroke> {
        self.deadline.filter(|end| now >= *end)?;
        self.finish()
    }

    /// 空格／回车等边界可以提前结束本组；不能保留永远等不到松键的 held。
    pub fn finish(&mut self) -> Option<Stroke> {
        let stroke = self.composer.flush();
        self.composer.reset();
        self.deadline = None;
        stroke
    }

    pub fn cancel(&mut self) -> bool {
        self.finish().is_some()
    }

    pub fn pending(&self) -> bool {
        self.composer.pending()
    }

    pub fn raw(&self) -> String {
        self.composer.raw()
    }

    pub fn preview(&self) -> String {
        self.composer.preview()
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.deadline
    }
}

#[cfg(test)]
mod tests;
