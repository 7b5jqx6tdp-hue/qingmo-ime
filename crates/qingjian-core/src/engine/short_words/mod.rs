//! 自然码一至四码的 Tab 专用快捷词；不进入普通候选排序。

mod hints;
mod table;

use super::Engine;
use crate::{Candidate, CandidateKind};

impl Engine {
    pub fn set_moqi_short_words(&mut self, enabled: bool) {
        self.moqi_short_words = enabled;
    }

    pub fn set_moqi_super_two(&mut self, enabled: bool) {
        self.moqi_super_two = enabled;
    }

    pub fn set_moqi_super_three(&mut self, enabled: bool) {
        if enabled {
            // 大表在启用时初始化，避免首个三码按键承担索引构建。
            let _ = table::three();
        }
        self.moqi_super_three = enabled;
    }

    pub fn set_moqi_super_four(&mut self, enabled: bool) {
        if enabled {
            let _ = table::four();
        }
        self.moqi_super_four = enabled;
    }

    pub fn set_short_code_hints(&mut self, enabled: bool) {
        self.short_code_hints = enabled;
    }

    /// 一至四码分别开关；个人同码短语按其位置优先，找不到目标时保留原 Tab 行为。
    pub fn tab_short_word(&self) -> Option<Candidate> {
        let keys = self.composition.text();
        if self.has_positioned_aux()
            || !self.short_word_context()
            || !self.short_word_length(keys.len())
            || !keys.bytes().all(|key| key.is_ascii_lowercase())
        {
            return None;
        }
        self.resolve_short_word(keys)
    }

    fn short_word_length(&self, length: usize) -> bool {
        match length {
            1 => self.moqi_short_words,
            2 => self.moqi_super_two,
            3 => self.moqi_super_three,
            4 => self.moqi_super_four,
            _ => false,
        }
    }

    fn short_word_context(&self) -> bool {
        self.phonetic
            && (self.moqi_short_words
                || self.moqi_super_two
                || self.moqi_super_three
                || self.moqi_super_four)
            && self.code_scheme().is_none()
            && self
                .shuangpin()
                .is_some_and(|layout| layout.key() == "ziranma")
            && !self.english_mode()
            && !self.is_zhuyin_mode()
            && !self.in_aux()
            && !self.expression_mode()
            && !self.question_mode()
            && !self.raw_mode()
            && self.symbol_panel().is_none()
            && self.held.is_empty()
            && self.composition.cursor() == self.composition.text().len()
            && !self.composition.has_shifted()
    }

    fn resolve_short_word(&self, keys: &str) -> Option<Candidate> {
        let personal = self
            .custom_phrases
            .iter()
            .filter(|phrase| phrase.enabled && phrase.code == keys)
            .min_by_key(|phrase| phrase.position);
        let (text, kind) = if let Some(phrase) = personal {
            (phrase.text.clone(), CandidateKind::Custom(phrase.position))
        } else {
            let table = match keys.len() {
                1 => table::one(),
                2 => table::two(),
                3 => table::three(),
                4 => table::four(),
                _ => return None,
            };
            let word = table.get(keys)?;
            let text = self
                .opencc
                .as_ref()
                .map_or_else(|| word.to_owned(), |opencc| opencc.convert(word));
            (text, CandidateKind::Shortcut)
        };
        Some(Candidate {
            text,
            kind,
            syllables: Vec::new(),
            reading: None,
            translation: None,
            aux_code: None,
            aux_hint: None,
        })
    }
}
