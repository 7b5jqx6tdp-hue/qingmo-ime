//! 并击只改变拼音键的产生方式；解码、候选与上屏仍经过原引擎。

use super::Engine;
use crate::chord::Stroke;

impl Engine {
    /// 墨奇镜像目前只开放已经核对过的自然码和小鹤；混输与专用输入段照常串击。
    pub fn chord_available(&self) -> bool {
        self.shuangpin()
            .is_some_and(|layout| matches!(layout.key(), "ziranma" | "xiaohe"))
            && self.code_scheme().is_none()
            && self.phonetic
            && !self.is_zhuyin_mode()
            && (!self.english_mode() || self.composition().is_empty())
            && !self.in_aux()
            && !self.expression_mode()
            && !self.question_mode()
            && !self.raw_mode()
            && self.symbol_panel().is_none()
            && self.composition().cursor() == self.composition().text().len()
    }

    /// 查询有效并击输出，供预览与结算共用；不修改组句或学习状态。
    pub fn chord_keys(&self, stroke: &Stroke) -> Option<String> {
        if !self.chord_available() {
            return None;
        }
        let layout = self.shuangpin()?;
        let keys = stroke.mapped(layout)?;
        // 已有半个音节时继续串击，不能把完整音节接到声母后错开配对。
        if keys.len() == 2 && !layout.decode(self.composition().text()).is_complete() {
            return None;
        }
        Some(keys)
    }

    /// 明确映射优先；无映射不改状态，由壳按原始按下顺序重放。
    pub fn push_chord(&mut self, stroke: &Stroke) -> bool {
        let Some(keys) = self.chord_keys(stroke) else {
            return false;
        };
        self.set_english_mode(false);
        for c in keys.chars() {
            self.push(c);
        }
        true
    }
}
