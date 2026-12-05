//! 字根的原始轮廓与裁切区域。

use tiny_skia::{Path, Rect};

#[derive(Debug)]
pub(super) struct Outline {
    /// 原样留着，比较两帧是否相同用。
    pub(super) source: String,

    pub(super) path: Path,

    /// 露出区域；`None` 是整字，按字面方块画。
    pub(super) frame: Option<Rect>,
}
