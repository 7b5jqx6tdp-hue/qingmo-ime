//! 任意字筛选命中的字、实际编码与可选拆分；用于生成简洁注记。

use std::borrow::Cow;

#[derive(Clone)]
pub(super) struct MatchedChar<'a> {
    pub ch: char,

    pub code: Cow<'a, str>,

    pub hint: Option<&'a str>,
}

impl MatchedChar<'_> {
    pub fn annotation(&self) -> String {
        let mut text = format!("{}[{}]", self.ch, self.code);
        if let Some(hint) = self.hint {
            text.push('：');
            text.push_str(hint);
        }
        text
    }
}
