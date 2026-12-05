//! 辅助搜索只影响召回，保留其原分数与回到主评分尺度后的分数。

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SearchEvidence {
    pub source: String,

    pub text: String,

    pub syllables: Vec<String>,

    pub search_score: f64,

    pub baseline_score: f64,
}
