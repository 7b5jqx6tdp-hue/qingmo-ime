//! 一次有截止时间的后台模型请求。

use crate::engine::rescoring::batch::ScoreBatch;

pub(super) struct Job {
    pub(super) id: u64,

    pub(super) context: String,

    pub(super) batches: Vec<ScoreBatch>,

    /// 要生成整句的那段按键（整段作用域）；`None` 就只打分。
    pub(super) generate: Option<String>,

    pub(super) submitted: std::time::Instant,

    pub(super) max_delay: std::time::Duration,
}
