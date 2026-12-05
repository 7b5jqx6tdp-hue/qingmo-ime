//! 由实际排序命中留下的词级证据；词与整句的结构优先级分别解释。

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct WordEvidence {
    pub text: String,

    pub reading: String,

    pub source: String,

    pub frequency: u32,

    pub system_weight: f64,

    pub user_weight: Option<f64>,

    pub context: f64,

    pub spelling_penalty: f64,

    pub score: f64,

    pub exact: bool,

    pub corrected: bool,

    pub full_last: bool,

    pub coverage: usize,

    pub abbreviated: usize,
}
