//! 确认候选的意图：默认确认不作为拼音调频或自动造词的依据。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommitIntent {
    /// 数字、点击、移动高亮、辅码筛选或专用选词操作。
    Explicit,

    /// 没有主动选择的空格或标点确认。
    Implicit,
}
