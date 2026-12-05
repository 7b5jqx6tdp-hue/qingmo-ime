//! 候选窗口及跨平台帧共用的定位状态，不携带应用正文。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PositionedAuxView {
    pub prompt: String,

    pub draft: Option<String>,

    pub target: Option<usize>,

    pub summary: String,
}
