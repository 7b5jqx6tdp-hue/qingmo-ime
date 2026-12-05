//! 一组已经结算的按键：保留按下顺序，映射失败时可无损回退串击。

use super::mapping;
use crate::shuangpin::Layout;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stroke {
    pub raw: String,
}

impl Stroke {
    /// 单键沿用原处理；多键只合成一个完整双拼音节或一个可继续的声母／元音键。
    pub fn mapped(&self, layout: &Layout) -> Option<String> {
        if self.raw.len() < 2 {
            return None;
        }
        let keys = mapping::translate(&self.raw)?;
        let decoded = layout.decode(&keys);
        ((keys.len() == 2 && decoded.is_complete())
            || (keys.len() == 1 && !decoded.pinyin().is_empty()))
        .then_some(keys)
    }
}
