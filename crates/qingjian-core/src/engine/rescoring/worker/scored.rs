//! 与请求条件、提交时间相对应的模型结果。

use crate::engine::rescoring::batch::ScoredBatch;

pub(crate) struct Scored {
    pub id: u64,

    pub context: String,

    pub batches: Vec<ScoredBatch>,

    /// 生成用的按键与生成出来的整句，对应任务里的 `generate`。
    pub generated: Option<(String, Vec<String>)>,

    pub submitted: std::time::Instant,

    pub max_delay: std::time::Duration,
}
