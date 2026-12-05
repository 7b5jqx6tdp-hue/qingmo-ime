//! 用解码单元给原双拼添加显示分隔，原始键串和编辑位置不变。

use crate::engine::Engine;

impl Engine {
    /// 应用输入框的原双拼显示及字符光标；无需查询候选，并击等待/取消可共用。
    /// 包括已暂选文字和辅码。英文、工具模式及非原键显示返回 `None`。
    pub fn shuangpin_key_preedit(&self) -> Option<(String, usize)> {
        if !self.shuangpin_raw_preedit
            || self.english_mode
            || self.code_only()
            || self.expression_mode()
            || self.question_mode()
            || self.raw_mode()
        {
            return None;
        }
        let layout = self.shuangpin.as_ref()?;
        let source = self.composition.typed_text();
        let decoded = layout.decode(self.composition.text());
        let mut boundaries = Vec::new();
        let mut offset = 0;
        for unit in decoded.units() {
            if !unit.is_separator() && needs_separator(&source, offset) {
                boundaries.push(offset);
            }
            offset += unit.keys.len();
        }
        if !decoded.tail().is_empty() && needs_separator(&source, offset) {
            boundaries.push(offset);
        }
        let raw_cursor = self.composition.cursor().min(source.len());
        let held = self.held_text();
        let mut cursor = held.chars().count() + source[..raw_cursor].chars().count();
        let mut text = held;
        let mut boundaries = boundaries.into_iter().peekable();
        for (index, ch) in source.char_indices() {
            if boundaries.peek() == Some(&index) {
                text.push('\'');
                boundaries.next();
                // 位于两单元交界的光标停在自动分隔符之前，左右移动仍按真实按键。
                cursor += usize::from(index < raw_cursor);
            }
            text.push(ch);
        }
        if self.positioned.stage.is_none()
            && let Some(code) = &self.aux_code
        {
            text.push(self.aux_code_key);
            text.push_str(code);
            cursor = text.chars().count();
        }
        Some((text, cursor))
    }
}

fn needs_separator(source: &str, offset: usize) -> bool {
    offset > 0
        && offset < source.len()
        && source.as_bytes()[offset - 1] != b'\''
        && source.as_bytes()[offset] != b'\''
}
