//! 字音对齐与词图过滤；带约束的字必须一字一音节，不能任意字命中。
use super::LocalAuxConstraint;
use crate::candidate::{Candidate, CandidateKind};
use crate::engine::Engine;
use crate::sentence::Conversion;
use std::ops::Range;

impl Engine {
    pub(in crate::engine) fn positioned_units(&self) -> Vec<Range<usize>> {
        let Some(crate::engine::decoded::EngineDecoded::Shuangpin(decoded)) =
            self.decode(self.composition.text())
        else {
            return Vec::new();
        };
        let mut offset = 0;
        decoded
            .units()
            .iter()
            .filter_map(|unit| {
                let span = offset..offset + unit.keys.len();
                offset = span.end;
                (!unit.is_separator()).then_some(span)
            })
            .collect()
    }

    pub fn positioned_aux_constraints(&self) -> Vec<LocalAuxConstraint> {
        if !self.positioned_enabled {
            return Vec::new();
        }
        let mut saved = self.positioned.saved.clone();
        if let Some(super::PositionedStage::Edit { span, .. }) = &self.positioned.stage {
            saved.retain(|c| c.input_span != *span);
            if !self.aux_code().is_empty() {
                saved.push(LocalAuxConstraint {
                    input_span: span.clone(),
                    prefix: self.aux_code().into(),
                });
            }
        }
        saved.retain(|c| c.input_span.end <= self.composition.scope().len());
        saved.sort_by_key(|c| c.input_span.start);
        saved
    }

    pub(in crate::engine) fn has_positioned_aux(&self) -> bool {
        if !self.positioned_enabled {
            return false;
        }
        let end = self.composition.scope().len();
        self.positioned
            .saved
            .iter()
            .any(|c| c.input_span.end <= end)
            || match &self.positioned.stage {
                Some(super::PositionedStage::Edit { span, .. }) => {
                    span.end <= end && !self.aux_code().is_empty()
                }
                _ => false,
            }
    }

    pub(in crate::engine) fn positioned_word(
        &self,
        start: usize,
        text: &str,
        syllables: usize,
    ) -> bool {
        if !self.has_positioned_aux() {
            return true;
        }
        super::PositionFilter::new(self).word(start, text, syllables)
    }

    pub(in crate::engine) fn positioned_path(&self, path: &Conversion) -> bool {
        let filter = super::PositionFilter::new(self);
        let mut start = 0;
        filter.covers(path.syllables.len())
            && path.words.iter().all(|word| {
                let ok = !word.placeholder && filter.word(start, &word.text, word.syllables.len());
                start += word.syllables.len();
                ok
            })
    }

    pub(in crate::engine) fn positioned_candidate(&self, candidate: &Candidate) -> bool {
        let filter = super::PositionFilter::new(self);
        self.positioned_candidate_with(&filter, candidate)
    }

    pub(in crate::engine) fn positioned_candidate_with(
        &self,
        filter: &super::PositionFilter<'_>,
        candidate: &Candidate,
    ) -> bool {
        if !self.has_positioned_aux() {
            return true;
        }
        if !matches!(
            candidate.kind,
            CandidateKind::Chinese | CandidateKind::Sentence
        ) {
            return false;
        }
        let mapped = self.traditional_map.borrow();
        let text = mapped
            .get(&candidate.text)
            .map_or(candidate.text.as_str(), String::as_str);
        if candidate.kind == CandidateKind::Sentence {
            let snapshot = self.last_query.borrow();
            return snapshot
                .as_ref()
                .and_then(|s| {
                    s.paths
                        .iter()
                        .find(|p| p.text == text && p.syllables == candidate.syllables)
                })
                .is_some_and(|p| self.positioned_path(p));
        }
        filter.covers(candidate.syllables.len()) && filter.word(0, text, candidate.syllables.len())
    }

    pub(in crate::engine) fn positioned_receipt_valid(&self, candidate: &Candidate) -> bool {
        if !self.has_positioned_aux() {
            return true;
        }
        let snapshot = self.last_query.borrow();
        snapshot.as_ref().is_some_and(|s| {
            s.scope == self.composition.scope()
                && s.positioned_version == self.positioned_version
                && s.positioned_aux == self.positioned_aux_constraints()
                && s.complete
                && match candidate.kind {
                    CandidateKind::Chinese => {
                        let mapped = self.traditional_map.borrow();
                        let text = mapped.get(&candidate.text).unwrap_or(&candidate.text);
                        s.words
                            .iter()
                            .any(|w| &w.text == text && w.reading == candidate.syllables.join(" "))
                    }
                    CandidateKind::Sentence => true,
                    _ => false,
                }
        }) && self.positioned_candidate(candidate)
    }
}
