//! 唯一性来自未裁剪的精确单字池，提交和下一键接收由同一个 Core 动作完成。

use crate::candidate::{Candidate, CandidateKind};
use crate::engine::{CommitIntent, Engine};
use qingjian_dictionary::SyllablePattern;

impl Engine {
    pub fn set_aux_commit_rules(&mut self, auto_commit: bool, top: bool) {
        if (self.aux_auto_commit, self.aux_top) != (auto_commit, top) {
            self.invalidate_aux_commit_receipt();
        }
        self.aux_auto_commit = auto_commit;
        self.aux_top = top;
    }

    pub(in crate::engine) fn invalidate_aux_commit_receipt(&mut self) {
        self.aux_commit_revision = self.aux_commit_revision.wrapping_add(1);
    }

    /// 壳只在追加普通辅码字母之后调用；查询／重排／删码不自行提交。
    pub fn commit_unique_aux(&mut self) -> Option<String> {
        if !self.aux_auto_commit {
            return None;
        }
        let (text, reading) = self.aux_single_target()?;
        let query = self.query().ok()?;
        let candidate = query.candidates.items.first()?;
        if !self.aux_commit_receipt_valid(candidate, &text, &reading) {
            return None;
        }
        self.finish_aux_commit(candidate)
    }

    /// 返回 Some 表示旧字已提交且 next 已接收；调用者不得再回放 next。
    pub fn commit_aux_top(&mut self, candidate: &Candidate, next: char) -> Option<String> {
        if !self.aux_top || !next.is_ascii_lowercase() {
            return None;
        }
        let (text, reading) = self.aux_single_target()?;
        if !self.aux_commit_receipt_valid(candidate, &text, &reading) {
            return None;
        }
        let committed = self.finish_aux_commit(candidate)?;
        self.push(next);
        Some(committed)
    }

    fn finish_aux_commit(&mut self, candidate: &Candidate) -> Option<String> {
        self.cancel_prediction();
        self.neural_cache.borrow_mut().cancel_pending();
        let text = self.commit_with_intent(candidate, CommitIntent::Explicit);
        (!text.is_empty()).then_some(text)
    }

    fn aux_commit_receipt_valid(&self, candidate: &Candidate, text: &str, reading: &str) -> bool {
        if candidate.kind != CandidateKind::Chinese || candidate.syllables != [reading] {
            return false;
        }
        let mapped = self.traditional_map.borrow();
        let original = mapped
            .get(&candidate.text)
            .map_or(candidate.text.as_str(), String::as_str);
        if original != text {
            return false;
        }
        let snapshot = self.last_query.borrow();
        snapshot.as_ref().is_some_and(|snapshot| {
            snapshot.complete
                && !snapshot.corrected
                && snapshot.scope == self.composition.scope()
                && snapshot.revision == self.query_revision.get()
                && snapshot.positioned_version == self.positioned_version
                && snapshot.aux_commit_revision == self.aux_commit_revision
                && snapshot.aux_code == self.aux_code
                && snapshot.candidates.iter().any(|shown| shown == text)
                && snapshot
                    .words
                    .iter()
                    .any(|word| word.text == text && word.reading == reading)
        })
    }

    fn aux_single_target(&self) -> Option<(String, String)> {
        let layout = self.shuangpin.as_ref()?;
        let keys = self.composition.text();
        let prefix = self.aux_code.as_deref().filter(|code| !code.is_empty())?;
        if !self.aux_enabled
            || self.aux_codes.is_empty()
            || !self.phonetic
            || self.code.is_some()
            || self.zhuyin
            || self.english_mode
            || self.fuzzy.any()
            || !self.held.is_empty()
            || self.positioned.stage.is_some()
            || !self.positioned.saved.is_empty()
            || self.composition.cursor() != keys.len()
            || self.raw_mode()
            || self.expression_mode()
            || self.question_mode()
            || self.panel.is_some()
            || self
                .custom_phrases
                .iter()
                .any(|phrase| phrase.enabled && phrase.code == keys)
        {
            return None;
        }
        let decoded = layout.decode(keys);
        let [unit] = decoded.units() else {
            return None;
        };
        if !decoded.is_complete()
            || !unit.complete
            || layout.equivalent_pinyin(&unit.keys).is_some()
        {
            return None;
        }
        let positions = [vec![SyllablePattern::complete(&unit.pinyin)]];
        let mut target = None;
        for (_, hit) in self.lookup_exact_all(&positions) {
            if hit.text.chars().count() != 1
                || !self
                    .aux_codes
                    .iter()
                    .any(|table| table.code_with_prefix(hit.text, prefix).is_some())
            {
                continue;
            }
            if target.is_some_and(|old| old != hit.text) {
                return None;
            }
            target = Some(hit.text);
        }
        let target = target?;
        let mut exact = false;
        for table in &self.aux_codes {
            for code in table.codes_of(target) {
                if code.as_ref() == prefix {
                    exact = true;
                } else if code.starts_with(prefix) {
                    // 同一个字的短码仍可能继续补成长码，不能提前截断。
                    return None;
                }
            }
        }
        exact.then(|| (target.to_owned(), unit.pinyin.clone()))
    }
}
