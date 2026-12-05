//! 无定时器的并击状态机。已消费的按下与松开成对记账，首键结算后仍记住旧的按住键。

use super::{Action, FinishMode, Stroke, mapping};
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct Composer {
    held: BTreeMap<u16, char>,

    /// 本组独立于仍按住的旧组，避免滚动衔接时旧松键结束新组。
    group: Vec<(u16, char)>,

    finish: FinishMode,
}

impl Composer {
    pub fn press(&mut self, id: u16, character: char, finish: FinishMode) -> Action {
        if self.held.contains_key(&id) {
            return Action::Consumed;
        }
        if !mapping::accepts(character) {
            return Action::Pass;
        }
        if self.group.is_empty() {
            self.finish = finish;
        }
        self.held.insert(id, character);
        self.group.push((id, character));
        Action::Pending
    }

    pub fn release(&mut self, id: u16) -> Action {
        if self.held.remove(&id).is_none() {
            return Action::Pass;
        }
        let in_group = self.group.iter().any(|(key, _)| *key == id);
        let finished = match self.finish {
            FinishMode::AllReleased => self.held.is_empty(),
            FinishMode::FirstReleased => in_group,
        };
        if finished && let Some(stroke) = self.flush() {
            return Action::Emit(stroke);
        }
        Action::Consumed
    }

    /// 取走本组；保留已消费按下的键，随后到达的松开仍须消费。
    pub fn flush(&mut self) -> Option<Stroke> {
        if self.group.is_empty() {
            return None;
        }
        Some(Stroke {
            raw: self.group.drain(..).map(|(_, c)| c).collect(),
        })
    }

    /// Esc／退格取消暂存组，不改已经进入引擎的拼音。
    pub fn cancel(&mut self) -> bool {
        self.flush().is_some()
    }

    pub fn reset(&mut self) {
        self.group.clear();
        self.held.clear();
    }

    pub fn owns(&self, id: u16) -> bool {
        self.held.contains_key(&id)
    }

    pub fn pending(&self) -> bool {
        !self.group.is_empty()
    }

    pub fn tracking(&self) -> bool {
        !self.held.is_empty()
    }

    /// 尚未结算的原始按键，供平台建立临时预编辑。
    pub fn raw(&self) -> String {
        self.group.iter().map(|(_, c)| c).collect()
    }

    pub fn preview(&self) -> String {
        self.group
            .iter()
            .map(|(_, c)| c.to_string())
            .collect::<Vec<_>>()
            .join(" + ")
    }
}
