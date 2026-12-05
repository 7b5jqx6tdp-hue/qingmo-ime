//! 同一轮请求中的独立拼音条件与对应分数。

mod request;
mod result;

pub(crate) use request::ScoreBatch;
pub(crate) use result::ScoredBatch;
