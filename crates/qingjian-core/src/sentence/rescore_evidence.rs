//! 本次实际用于排序的模型意见；不保存应用前文的内容。

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct RescoreEvidence {
    pub model: String,

    pub weight: f64,

    /// 本条路径实际使用的拼音条件；包含明确选取的合法派生，不记录应用前文。
    pub keys: String,

    pub log_probability: f64,

    pub combined_score: f64,

    pub context_chars: usize,
}
