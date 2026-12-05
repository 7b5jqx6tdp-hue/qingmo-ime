//! 定位编辑只提示目标单字；按词段的可靠字音对齐取字，不按整句字符序号猜测。

use super::PositionedStage;
use crate::engine::Engine;
use crate::{Candidate, CandidateKind};

impl Engine {
    pub(in crate::engine) fn positioned_aux_hints(&self, candidates: &mut [Candidate]) {
        let Some(PositionedStage::Edit { ordinal, .. }) = self.positioned.stage else {
            return;
        };
        for candidate in candidates {
            candidate.aux_code = None;
            candidate.aux_hint = None;
            let Some(ch) = self.positioned_candidate_character(candidate, ordinal - 1) else {
                continue;
            };
            let mut bytes = [0; 4];
            let Some((code, hint)) =
                self.matching_code(ch.encode_utf8(&mut bytes), self.aux_code())
            else {
                continue;
            };
            if self
                .traditional_map
                .borrow()
                .get(&candidate.text)
                .is_some_and(|original| original != &candidate.text)
            {
                candidate.aux_code = Some(code.into_owned());
                continue;
            }
            let mut text = format!("{ch}[{code}]");
            if let Some(hint) = hint {
                text.push('：');
                text.push_str(hint);
            }
            candidate.aux_hint = Some(text);
        }
    }

    fn positioned_candidate_character(&self, candidate: &Candidate, index: usize) -> Option<char> {
        let snapshot = self.last_query.borrow();
        let snapshot = snapshot.as_ref()?;
        let mapped = self.traditional_map.borrow();
        let text = mapped
            .get(&candidate.text)
            .map_or(candidate.text.as_str(), String::as_str);
        if snapshot.scope != self.composition.scope()
            || snapshot.positioned_version != self.positioned_version
        {
            return None;
        }
        match candidate.kind {
            CandidateKind::Chinese => {
                if text.chars().count() != candidate.syllables.len()
                    || !snapshot
                        .words
                        .iter()
                        .any(|w| w.text == text && w.reading == candidate.syllables.join(" "))
                {
                    return None;
                }
                text.chars().nth(index)
            }
            CandidateKind::Sentence => {
                let path = snapshot
                    .paths
                    .iter()
                    .find(|p| p.text == text && p.syllables == candidate.syllables)?;
                let mut start = 0;
                for word in &path.words {
                    let end = start + word.syllables.len();
                    if (start..end).contains(&index) {
                        return (!word.placeholder
                            && word.text.chars().count() == word.syllables.len())
                        .then(|| word.text.chars().nth(index - start))
                        .flatten();
                    }
                    start = end;
                }
                None
            }
            _ => None,
        }
    }
}
