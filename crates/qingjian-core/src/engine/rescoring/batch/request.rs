//! 共享同一拼音条件的一组候选。

#[derive(Debug, Clone)]
pub(crate) struct ScoreBatch {
    pub keys: String,

    pub texts: Vec<String>,
}
