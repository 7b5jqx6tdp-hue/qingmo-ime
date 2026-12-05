//! 一次确认中的词项更新：完整词与附带成分共享读音键，更新强度分开。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryUpdate {
    pub text: String,

    pub pinyin: String,

    /// 1 为明确确认，0 为附带成分；负值保留给管理删除。
    pub commits: i32,

    /// 供无持久化的 Learner 实现沿用 learn_word，正式动态存储不依赖此标记。
    pub new_word: bool,
}

impl EntryUpdate {
    pub fn valid(text: &str, pinyin: &str) -> bool {
        !text.is_empty()
            && text.chars().all(crate::sentence::is_han)
            && pinyin.split(' ').count() == text.chars().count()
            && pinyin.split(' ').all(|s| {
                crate::parser::is_syllable(s) && qingjian_dictionary::canonical_syllable(s) == s
            })
    }
}
