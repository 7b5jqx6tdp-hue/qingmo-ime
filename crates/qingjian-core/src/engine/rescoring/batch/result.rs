//! 与原请求逐项对应的分数；空分数表示这组模型无法判断。

use crate::engine::rescoring::batch::ScoreBatch;

pub(crate) struct ScoredBatch {
    pub request: ScoreBatch,

    pub scores: Vec<f64>,
}
