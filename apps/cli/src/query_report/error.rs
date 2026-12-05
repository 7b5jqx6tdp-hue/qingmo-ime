//! 诊断报告写入失败时中断，不覆盖旧报告。

#[derive(Debug, thiserror::Error)]
pub enum ReportError {
    #[error("invalid positioned auxiliary constraint: {0}")]
    PositionedAux(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),
}
