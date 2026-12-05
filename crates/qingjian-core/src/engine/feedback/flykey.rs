//! 已完成飞键的原始编码与读音；不改变预编辑或提交行为。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlykeyFeedback {
    pub keys: String,

    /// 仅用于显示的读音标签；歧义未确认时用「／」列出两读，不参与解码或学习。
    pub pinyin: String,
}
