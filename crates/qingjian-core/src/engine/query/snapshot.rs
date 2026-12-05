//! 查询摘要、排序证据与组句路径，供诊断和上屏学习共用。

/// 上一次查询留给输入日志的摘要：上屏时才知道选了什么，查询时才知道看到了什么，两头在这里接上。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuerySnapshot {
    pub aux_code: Option<String>,

    pub aux_commit_revision: u64,

    pub positioned_aux: Vec<crate::LocalAuxConstraint>,

    pub positioned_version: u64,
    /// 查询时的作用域（原始键）。
    pub scope: String,

    pub revision: u64,

    pub words: Vec<crate::ranking::WordEvidence>,

    pub paths: Vec<crate::sentence::Conversion>,

    pub search: Vec<super::SearchEvidence>,

    pub reliable_match: bool,

    /// 整段的切分（`'` 连接），纠错生效时是纠正后的。
    pub pinyin: String,

    /// 拼写纠错是否生效。
    pub corrected: bool,

    /// 当前候选实际采用的纠错，提交不能按后来模型意见重新搜索。
    pub correction: Option<crate::correction::Correction>,

    /// 查询构建期间仍需使用本轮计算缓存；完成后才能把 None 解释为“未纠错”。
    pub complete: bool,

    /// 候选文本按顺序（只留前面一段，够定位选了第几个）。
    pub candidates: Vec<String>,

    /// 候选顺序经过了神经重排。
    pub rescored: bool,
}

impl QuerySnapshot {
    /// 最多留多少条候选文本来定位「选了第几个」。
    pub const MAX_CANDIDATES: usize = 32;
}
