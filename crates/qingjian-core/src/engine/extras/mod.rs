//! 附加候选：快捷项、英文混输和符号；各自保持独立的插入规则。

mod abbreviations;
mod english;

use super::{EMOJI_PER_WORD, EMOJI_SCAN, Engine, KAOMOJI_PER_WORD};
use crate::candidate::{Candidate, CandidateKind};
use crate::emoji::EmojiTable;
use crate::shortcut;

impl Engine {
    /// 精确匹配自定义输入码时，数字键应选择候选。
    pub(super) fn has_custom_phrase(&self) -> bool {
        !self.english_mode
            && self
                .custom_phrases
                .iter()
                .any(|p| p.enabled && p.code == self.composition.scope())
    }

    /// 所有普通候选完成排序后按输入码固定位置。
    pub(super) fn insert_custom_phrases(&self, items: &mut Vec<Candidate>) {
        if self.english_mode {
            return;
        }
        let mut phrases: Vec<_> = self
            .custom_phrases
            .iter()
            .filter(|p| p.enabled && p.code == self.composition.scope())
            .collect();
        phrases.sort_by_key(|p| p.position);
        for phrase in phrases {
            items.insert(
                (phrase.position - 1).min(items.len()),
                Candidate {
                    text: phrase.text.clone(),
                    kind: CandidateKind::Custom(phrase.position),
                    syllables: Vec::new(),
                    reading: None,
                    translation: None,
                    aux_code: None,
                    aux_hint: None,
                },
            );
        }
    }

    /// 日期 / 时间 / 星期这类快捷候选插在本地首选之后：`rq` 首选仍是词库里的词，快捷写法紧随其后。
    pub(super) fn insert_shortcuts(&self, items: &mut Vec<Candidate>, scope: &str) {
        let expression_char =
            if self.zhuyin && crate::zhuyin::layout::map_key(self.modes().expression).is_some() {
                '\0'
            } else {
                self.modes().expression
            };
        // 嗯 的标准音 ng 不是拼音音节（音节表不收叹词写法）；整段正好是 ng 时按快捷候选给它，排第一。
        // 只认全拼：双拼与注音里这两个键是别的音
        if scope == "ng" && self.shuangpin.is_none() && !self.zhuyin {
            items.insert(
                0,
                Candidate {
                    text: "嗯".to_owned(),
                    kind: CandidateKind::Shortcut,
                    syllables: Vec::new(),
                    reading: None,
                    translation: None,
                    aux_code: None,
                    aux_hint: None,
                },
            );
        }
        let shortcuts = shortcut::candidates(scope, expression_char, &jiff::Zoned::now());
        if shortcuts.is_empty() {
            return;
        }
        let position = items.len().min(1);
        items.splice(position..position, shortcuts);
    }

    /// emoji、颜文字、符号候选：前几个中文候选里有配的，紧跟在那个词后面，右侧标注它对应的词。
    /// 同一个词后面按 emoji、颜文字、符号的顺序排，三样各有各的名额；前面已经有的（CLDR 也配了的符号）不重复出。
    pub(super) fn insert_emoji(&self, items: &mut Vec<Candidate>) {
        if let Some(table) = self.emoji.as_ref() {
            insert_following(
                items,
                table,
                CandidateKind::Emoji,
                EMOJI_PER_WORD,
                self.emoji_limit,
            );
        }
        if let Some(table) = self.kaomoji {
            insert_following(
                items,
                table,
                CandidateKind::Kaomoji,
                KAOMOJI_PER_WORD,
                self.kaomoji_limit,
            );
        }
        if let Some(table) = self.symbols {
            insert_following(
                items,
                table,
                CandidateKind::Symbol,
                EMOJI_PER_WORD,
                self.symbol_limit,
            );
        }
    }
}

/// 给前 [`EMOJI_SCAN`] 个词配 `table` 里的条目，插在词（以及紧挨着它的英文词、已经配上的条目）后面。
/// 词后面紧挨着的英文词候选（中文优先时 `key` → 可以、key）不被挤开，配的条目排在它之后。
fn insert_following(
    items: &mut Vec<Candidate>,
    table: &EmojiTable,
    kind: CandidateKind,
    per_word: usize,
    limit: usize,
) {
    let mut inserted = 0;
    let mut index = 0;
    let mut scanned = 0;
    while index < items.len() && scanned < EMOJI_SCAN && inserted < limit {
        let item = &items[index];
        index += 1;
        if !matches!(
            item.kind,
            CandidateKind::Chinese | CandidateKind::Sentence | CandidateKind::English
        ) {
            continue;
        }
        scanned += 1;
        // 英文词按小写查英文表（smile → 😀）
        let key = if item.kind == CandidateKind::English {
            item.text.to_lowercase()
        } else {
            item.text.clone()
        };
        let fresh: Vec<String> = table
            .lookup(&key)
            .iter()
            .filter(|entry| !items.iter().any(|c| &c.text == *entry))
            .take(per_word)
            .cloned()
            .collect();
        if fresh.is_empty() {
            continue;
        }
        let word = items[index - 1].text.clone();
        let syllables = items[index - 1].syllables.clone();
        let own_kind = items[index - 1].kind;
        while items.get(index).is_some_and(|next| {
            (own_kind != CandidateKind::English && next.kind == CandidateKind::English)
                || (next.kind.follows_word() && next.reading.as_deref() == Some(word.as_str()))
        }) {
            index += 1;
        }
        for entry in fresh {
            if inserted >= limit {
                break;
            }
            items.insert(
                index,
                Candidate {
                    text: entry,
                    kind,
                    syllables: syllables.clone(),
                    reading: Some(word.clone()),
                    translation: None,
                    aux_code: None,
                    aux_hint: None,
                },
            );
            index += 1;
            inserted += 1;
        }
    }
}
