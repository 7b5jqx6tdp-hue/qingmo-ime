//! 候选管理操作，保持固定位置短语与显式降权各自独立。
use super::{Engine, Learner};
use crate::{Candidate, CandidateKind};

impl Engine {
    fn stored_candidate_text(&self, candidate: &Candidate) -> String {
        self.traditional_map
            .borrow()
            .get(&candidate.text)
            .cloned()
            .unwrap_or_else(|| candidate.text.clone())
    }

    pub fn pin_target(&self, candidate: &Candidate) -> Option<(String, String)> {
        let code = self.composition.scope();
        (!self.private && !self.english_mode && crate::custom_phrase::valid_code(code))
            .then(|| (code.into(), self.stored_candidate_text(candidate)))
    }

    pub fn demotable(&self, candidate: &Candidate) -> bool {
        !self.private
            && !self.composition.scope().is_empty()
            && !matches!(
                candidate.kind,
                CandidateKind::Custom(_)
                    | CandidateKind::Shortcut
                    | CandidateKind::Emoji
                    | CandidateKind::Kaomoji
                    | CandidateKind::Symbol
            )
    }

    pub fn demote(&mut self, candidate: &Candidate) {
        if self.demotable(candidate) {
            self.learner.demote(
                self.composition.scope(),
                &self.stored_candidate_text(candidate),
            );
        }
    }

    pub fn undemote(&mut self, candidate: &Candidate) -> bool {
        self.demotable(candidate)
            && self.learner.undemote(
                self.composition.scope(),
                &self.stored_candidate_text(candidate),
            )
    }

    pub fn demotion(&self, candidate: &Candidate) -> u32 {
        self.learner.demotion(
            self.composition.scope(),
            &self.stored_candidate_text(candidate),
        )
    }

    pub(super) fn apply_demotions(&self, items: &mut Vec<Candidate>) {
        if !items.iter().any(|candidate| {
            self.learner
                .demotion(self.composition.scope(), &candidate.text)
                > 0
        }) {
            return;
        }
        let mut indexed: Vec<_> = items
            .drain(..)
            .enumerate()
            .map(|(index, candidate)| {
                let amount = self
                    .learner
                    .demotion(self.composition.scope(), &candidate.text)
                    as usize;
                ((index.saturating_add(amount), amount > 0), candidate)
            })
            .collect();
        indexed.sort_by_key(|item| item.0);
        items.extend(indexed.into_iter().map(|item| item.1));
    }
}
