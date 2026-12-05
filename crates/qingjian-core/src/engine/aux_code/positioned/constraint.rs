//! 以解码单元的原始按键区间锚定单字辅码，序号只用于交互。
use serde::{Deserialize, Serialize};
use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalAuxConstraint {
    pub input_span: Range<usize>,

    pub prefix: String,
}
