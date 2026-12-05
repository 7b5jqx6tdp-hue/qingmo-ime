//! 未确认的定位事务；旧约束在 Enter 前保持原值，Esc 无需反向修改。
use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::engine) enum PositionedStage {
    Menu,
    Number {
        remove: bool,
        digits: String,
    },
    Edit {
        span: Range<usize>,
        ordinal: usize,
        selected: bool,
    },
}
