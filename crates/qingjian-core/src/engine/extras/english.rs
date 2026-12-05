//! 中英混输的英文候选与位置规则；学习比较复用中文提交时的输入键。

use super::abbreviations::is_short;
use crate::candidate::{Candidate, CandidateKind};
use crate::engine::{ENGLISH_COMPLETIONS, Engine, Learner, MIN_COMPLETION_LETTERS};
use qingjian_dictionary::WordList;

impl Engine {
    /// 中英混输：整段输入是英文词就把它加进候选。
    /// 拼音不可靠或整段没有可靠中文整词时，精确英文优先于临时组句；明确选过的英文也参与选择次数比较。
    /// 开了中文优先（`chinese_first`）整句 / 首个中文候选已经在前，英文词排第二。没有中文候选时总在第一。
    /// 明确的短缩写稍后统一放到第五位，历史选择不会绕过该位置规则。
    pub(in crate::engine) fn insert_english(
        &self,
        items: &mut Vec<Candidate>,
        unlikely_pinyin: bool,
        reliable_chinese: bool,
    ) {
        if !self.english_in_chinese {
            return;
        }
        let lists = self.english_lists();
        if lists.is_empty() {
            return;
        }
        let text = self.composition.scope();
        if text.contains('\'') {
            return;
        }
        let english_candidate = |word: &str| Candidate {
            text: word.to_owned(),
            kind: CandidateKind::English,
            syllables: Vec::new(),
            reading: None,
            translation: None,
            aux_code: None,
            aux_hint: None,
        };
        let word = lists.iter().find_map(|words| words.get(text));
        // 这段字母下用户选中文词（`key` → 可以）比选英文词的次数多：中文词留在第一，英文让到后面；
        // 拼音再不像话也是他自己教的
        let chosen = items
            .first()
            .filter(|c| c.kind == CandidateKind::Chinese)
            .map_or(0, |candidate| {
                // 与提交时共用全拼学习键；只有覆盖整段的中文才与完整英文比较。
                let (consumed, key) = self.consumed_by(candidate);
                if consumed == text.len() {
                    self.learner.choice_weight(&key, &candidate.text)
                } else {
                    0
                }
            });
        let english_weight = word.map_or(0, |w| self.learner.weight(w));
        let short_acronym = word.is_some_and(|word| is_short(text, word, self.english.as_ref()));
        // obsidian 在自然码中可解为 ou/si/di/an，但“能拼出音节”不等于中文完整词命中。
        let exact_english = word.is_some();
        let prefer_english =
            unlikely_pinyin || (exact_english && !reliable_chinese) || english_weight > chosen;
        let english_first =
            !self.chinese_first && prefer_english && chosen <= english_weight && !short_acronym;
        let mut position = if items.is_empty() || english_first {
            0
        } else {
            1
        };
        if let Some(word) = word {
            items.insert(position, english_candidate(word));
            position += 1;
        }
        // 英文补全：拼音不像话时（`compa` 切成 co'm'pa），整段多半是在打英文词的前面几个字母，补全紧跟在精确词之后；
        // 个人词表在前，两张表里都有的只出一次。
        if unlikely_pinyin && text.len() >= MIN_COMPLETION_LETTERS {
            let mut budget = ENGLISH_COMPLETIONS;
            for words in &lists {
                for word in words.complete(text, budget) {
                    if items
                        .iter()
                        .any(|c| c.kind == CandidateKind::English && c.text == word)
                    {
                        continue;
                    }
                    items.insert(position, english_candidate(word));
                    position += 1;
                    budget -= 1;
                }
                if budget == 0 {
                    break;
                }
            }
        }
    }

    /// 给英文候选用的词表，个人的在前、随包的在后；一张都没有就是空。
    /// 整段作用域本身就是个英文词（`database`、`agent`）：用户多半在打那个词。
    pub(in crate::engine) fn scope_is_english_word(&self) -> bool {
        let scope = self.composition.scope();
        self.english_in_chinese
            && !scope.is_empty()
            && self
                .english_lists()
                .iter()
                .any(|words| words.get(scope).is_some())
    }

    pub(in crate::engine) fn english_lists(&self) -> Vec<&WordList> {
        self.learner
            .user_english()
            .into_iter()
            .chain(self.english.as_ref())
            .collect()
    }

    /// 所有普通候选生成后放置短缩写；后续的显式降权和固定短语仍有优先权。
    pub(in crate::engine) fn defer_short_english(&self, items: &mut Vec<Candidate>) {
        if self.english_mode
            || self.is_code_mode()
            || self.raw_mode()
            || !items
                .iter()
                .any(|c| matches!(c.kind, CandidateKind::Chinese | CandidateKind::Sentence))
        {
            return;
        }
        let scope = self.composition.scope();
        if !items.iter().any(|c| {
            c.kind == CandidateKind::English
                && c.text.eq_ignore_ascii_case(scope)
                && is_short(scope, &c.text, self.english.as_ref())
        }) {
            return;
        }
        // 同一短缩写的补全也随它后移，避免 API 后移后 APIs 又占据前排。
        let english: Vec<_> = items
            .extract_if(.., |c| c.kind == CandidateKind::English)
            .collect();
        // 普通候选的 emoji 会由 CandidateLayout 移到页尾，不计入前四个文字候选。
        let position = items
            .iter()
            .enumerate()
            .filter(|(_, c)| c.kind != CandidateKind::Emoji)
            .nth(3)
            .map_or(items.len(), |(index, _)| index + 1);
        items.splice(position..position, english);
    }
}
