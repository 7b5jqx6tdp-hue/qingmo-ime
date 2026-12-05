use super::InputSpelling;
use crate::sentence::Context;

/// 连续上屏的链：记住最近上屏的两个中文词，下一个词上屏时就能记一条带前二词的转移（个人 n-gram 的三元）。
///
/// 标点、透传、回车上屏拼音、英文词等都打断链（下一个词按句首记）。
#[derive(Debug, Default, Clone)]
pub struct CommitChain {
    /// 上一个上屏的中文词及其音节；`None` 表示下一个词在句首。
    previous: Option<(String, Vec<String>)>,

    /// 上一个词之前的那个词；`None` 表示上一个词在句首。
    earlier: Option<String>,

    /// 上一个词上屏后缓冲区里还留着拼音：下一个词若紧接着从同一段拼音里选出，两个词本来是一起打的。
    same_buffer: bool,

    /// 当前这段拼音里已经上屏的词（文本与音节），整段选完时看要不要合成一个词。
    buffer_words: Vec<(String, Vec<String>)>,

    /// 这段拼音整段的学习键（按输入串记选择用的全部字母），第一个词上屏前记下。
    buffer_key: String,

    /// 每次分段确认实际消耗的规范学习键；双读按最终选择拼接，不猜原主读法。
    selected_key: String,

    /// 本段实际采用过合法派生；之后切换布局也不把已选读音学习成旧主读法。
    derived: bool,

    spelling: Option<InputSpelling>,

    first_commit: Option<u64>,

    /// 本段是否发生过显式选词；默认确认的分段不自动造词。
    buffer_explicit: bool,
}

impl CommitChain {
    /// 上一个词（若有）。
    pub fn previous(&self) -> Option<&str> {
        self.previous.as_ref().map(|(text, _)| text.as_str())
    }

    /// 下一个词的上文：前一个词与再前一个词。
    pub fn context(&self) -> Context<'_> {
        Context {
            previous: self.previous(),
            earlier: self.earlier.as_deref(),
        }
    }

    /// 链上是否有这个词（作为前一个或再前一个）。
    pub fn mentions(&self, text: &str) -> bool {
        self.previous() == Some(text) || self.earlier.as_deref() == Some(text)
    }

    /// 下一个词是否与上一个词出自同一段拼音。
    pub fn same_buffer(&self) -> bool {
        self.same_buffer
    }

    /// 记下刚上屏的词；`buffer_left` 是上屏后缓冲区里是否还有拼音。
    pub fn advance(&mut self, text: &str, syllables: &[String], buffer_left: bool) {
        self.earlier = self.previous.take().map(|(text, _)| text);
        self.previous = Some((text.to_owned(), syllables.to_vec()));
        self.same_buffer = buffer_left;
        self.buffer_words
            .push((text.to_owned(), syllables.to_vec()));
    }

    /// 一段新拼音里的第一个词要上屏了：记下整段的学习键，上一段的词清掉。
    pub fn begin_buffer(&mut self, key: String) {
        self.buffer_words.clear();
        self.buffer_key = key;
        self.selected_key.clear();
        self.derived = false;
        self.spelling = None;
        self.first_commit = None;
        self.buffer_explicit = false;
    }

    pub fn note_explicit(&mut self) {
        self.buffer_explicit = true;
    }

    pub fn buffer_explicit(&self) -> bool {
        self.buffer_explicit
    }

    /// 当前这段拼音里已上屏的词，按顺序。
    pub fn buffer_words(&self) -> &[(String, Vec<String>)] {
        &self.buffer_words
    }

    /// 当前这段拼音整段的学习键。
    pub fn buffer_key(&self) -> &str {
        &self.buffer_key
    }

    pub fn derived_key(&self) -> Option<&str> {
        self.derived.then_some(self.selected_key.as_str())
    }

    pub fn record_choice_key(&mut self, key: &str, derived: bool, spelling: Option<InputSpelling>) {
        self.spelling = if self.selected_key.is_empty() {
            spelling
        } else {
            match (self.spelling.take(), spelling) {
                (Some(mut previous), Some(next)) => {
                    if previous.append(next) {
                        Some(previous)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        };
        self.selected_key.push_str(key);
        self.derived |= derived;
    }

    pub fn spelling(&self) -> Option<&InputSpelling> {
        self.spelling.as_ref()
    }

    pub fn note_commit(&mut self, id: u64) {
        self.first_commit.get_or_insert(id);
    }

    pub fn first_commit(&self) -> Option<u64> {
        self.first_commit
    }

    pub fn set_buffer_key(&mut self, key: String) {
        self.buffer_key = key;
    }

    /// 打断链。
    pub fn reset(&mut self) {
        self.spelling = None;
        self.first_commit = None;
        self.selected_key.clear();
        self.derived = false;
        self.previous = None;
        self.earlier = None;
        self.same_buffer = false;
        self.buffer_words.clear();
        self.buffer_explicit = false;
    }

    /// 缓冲区被清空或整段被别的东西吃掉：链不断，但下一个词不算同一段拼音。
    pub fn leave_buffer(&mut self) {
        self.spelling = None;
        self.first_commit = None;
        self.selected_key.clear();
        self.derived = false;
        self.same_buffer = false;
        self.buffer_words.clear();
        self.buffer_explicit = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_last_two_words_as_context() {
        let mut chain = CommitChain::default();
        assert_eq!(chain.context(), Context::START);
        chain.advance("我", &["wo".into()], true);
        assert_eq!(chain.context(), Context::after("我"));
        chain.advance("想", &["xiang".into()], false);
        assert_eq!(chain.context(), Context::after_two("我", "想"));
        chain.advance("去", &["qu".into()], false);
        assert_eq!(chain.context(), Context::after_two("想", "去"));
        assert!(chain.mentions("想") && chain.mentions("去") && !chain.mentions("我"));
        chain.reset();
        assert_eq!(chain.context(), Context::START);
    }
}
