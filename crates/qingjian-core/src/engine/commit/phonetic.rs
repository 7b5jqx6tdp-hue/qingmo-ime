//! 从实际确认的完整词和已保存的组句路径构造动态词典更新。

use crate::candidate::{Candidate, CandidateKind};
use crate::engine::{Engine, EntryUpdate};
use crate::sentence::SentenceWord;

impl Engine {
    /// 候选在已输入范围内逐单位匹配；未输入的补全尾部允许存在，不匹配旧候选不能部分消耗上屏。
    pub(in crate::engine) fn candidate_consumes_input(&self, candidate: &Candidate) -> bool {
        if !self.phonetic
            || self.shuangpin.is_none()
            || self.code_scheme().is_some()
            || self.composition.is_empty()
            || self.raw_mode()
            || self.question_mode()
            || self.expression_mode()
            || candidate.syllables.is_empty()
            || !matches!(
                candidate.kind,
                CandidateKind::Chinese | CandidateKind::Sentence
            )
        {
            return true;
        }
        let Some(decoded) =
            self.decoded_for_reading(self.composition.scope(), &candidate.syllables)
        else {
            return false;
        };
        let Some(segmentation) = decoded.segmentation() else {
            return false;
        };
        let expanded = self.fuzzy.expand(&segmentation.patterns());
        let positions = expanded.positions();
        if candidate.kind == CandidateKind::Sentence && candidate.syllables.len() > positions.len()
        {
            return false;
        }
        !positions.is_empty()
            && candidate
                .syllables
                .iter()
                .zip(&positions)
                .all(|(syllable, alternatives)| alternatives.iter().any(|p| p.accepts(syllable)))
            && self.consumed_by(candidate).0 > 0
    }

    pub(super) fn phonetic_updates(
        &self,
        candidate: &Candidate,
        words: Option<&[SentenceWord]>,
    ) -> Vec<EntryUpdate> {
        let mut updates = Vec::new();
        if let Some(words) = words
            && words.len() > 1
            && words.iter().any(|w| w.syllables.len() > 1)
        {
            for word in words {
                let pinyin = word.syllables.join(" ");
                if !word.placeholder && EntryUpdate::valid(&word.text, &pinyin) {
                    updates.push(EntryUpdate {
                        text: word.text.clone(),
                        pinyin,
                        commits: 0,
                        new_word: false,
                    });
                }
            }
        }
        let syllables = match candidate.kind {
            CandidateKind::Cloud => self.learned_syllables(candidate),
            CandidateKind::Chinese
                if self.word_evidence(candidate).is_some()
                    || self.sentence_words(candidate).is_some() =>
            {
                Some(candidate.syllables.clone())
            }
            CandidateKind::Sentence if words.is_some() => Some(candidate.syllables.clone()),
            _ => None,
        };
        if let Some(syllables) = syllables {
            let pinyin = syllables.join(" ");
            if EntryUpdate::valid(&candidate.text, &pinyin) {
                let aligned = Candidate {
                    syllables,
                    ..candidate.clone()
                };
                updates.push(EntryUpdate {
                    text: candidate.text.clone(),
                    pinyin,
                    commits: 1,
                    new_word: !self.knows_word(&aligned),
                });
            }
        }
        updates
    }
}
