//! 同次展示查询的位置码命中证据；诊断不重新生成候选。
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PositionedAuxEvidence {
    pub position: usize,

    pub input_span: std::ops::Range<usize>,

    pub prefix: String,

    pub character: char,

    pub code: String,
}
