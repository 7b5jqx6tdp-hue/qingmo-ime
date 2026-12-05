//! 将展示时保存的约束与词段对齐结果导出给 CLI。
use super::PositionedAuxEvidence;
use crate::engine::Engine;
use crate::{Candidate, CandidateKind};

impl Engine {
    pub fn positioned_aux_evidence(
        &self,
        candidate: &Candidate,
    ) -> Option<Vec<PositionedAuxEvidence>> {
        if !self.positioned_receipt_valid(candidate) {
            return None;
        }
        let snapshot = self.last_query.borrow();
        let snapshot = snapshot.as_ref()?;
        if snapshot.scope != self.composition.scope()
            || snapshot.positioned_version != self.positioned_version
        {
            return None;
        }
        let units = self.positioned_units();
        let mapped = self.traditional_map.borrow();
        let text = mapped
            .get(&candidate.text)
            .map_or(candidate.text.as_str(), String::as_str);
        let chars: Vec<_> = if candidate.kind == CandidateKind::Sentence {
            let path = snapshot
                .paths
                .iter()
                .find(|p| p.text == text && p.syllables == candidate.syllables)?;
            // 不涉及约束的词也可能不是一字一音；按各词自身边界填位置。
            path.words
                .iter()
                .flat_map(|word| {
                    if word.text.chars().count() == word.syllables.len() {
                        word.text.chars().map(Some).collect::<Vec<_>>()
                    } else {
                        vec![None; word.syllables.len()]
                    }
                })
                .collect()
        } else {
            text.chars().map(Some).collect()
        };
        snapshot
            .positioned_aux
            .iter()
            .map(|constraint| {
                let index = units
                    .iter()
                    .position(|span| *span == constraint.input_span)?;
                let character = chars.get(index).copied().flatten()?;
                let mut buf = [0; 4];
                let (code, _) =
                    self.matching_code(character.encode_utf8(&mut buf), &constraint.prefix)?;
                Some(PositionedAuxEvidence {
                    position: index + 1,
                    input_span: constraint.input_span.clone(),
                    prefix: constraint.prefix.clone(),
                    character,
                    code: code.into_owned(),
                })
            })
            .collect()
    }
}
