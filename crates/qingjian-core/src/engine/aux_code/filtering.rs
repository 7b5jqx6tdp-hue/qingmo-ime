//! 词库与本地整句候选共用的辅码筛选；保留候选来源、音节和学习路径。

use super::{AuxMatchMode, matched_char::MatchedChar, matcher::Matcher, variants::variant_group};
use crate::candidate::{Candidate, CandidateKind};
use crate::engine::Engine;

impl Engine {
    pub(crate) fn aux_candidates(&self, mut items: Vec<Candidate>) -> Vec<Candidate> {
        if matches!(
            self.positioned.stage,
            Some(super::positioned::PositionedStage::Edit { .. })
        ) {
            return items;
        }
        let Some(prefix) = self.aux_filter() else {
            let show = self.aux_enabled
                && (self.aux_show || self.aux_hint_mode != crate::AuxHintMode::Off)
                || self.in_aux();
            let mut matcher = Matcher::new(self);
            return items
                .into_iter()
                .map(|mut candidate| {
                    if !show || !eligible(&candidate, self.aux_match_mode) {
                        return candidate;
                    }
                    if self.aux_match_mode != AuxMatchMode::Word
                        && candidate.text.chars().nth(1).is_some()
                    {
                        let mut combined = String::new();
                        let hints: Vec<_> = candidate
                            .text
                            .chars()
                            .filter_map(|ch| {
                                let (code, _) = matcher.character(ch, "")?;
                                combined.push(code.chars().next()?);
                                Some(format!("{ch}[{code}]"))
                            })
                            .collect();
                        // 组合码与后面的逐字提示共用同一条码，缺字码时不冒充完整组合。
                        candidate.aux_code =
                            (hints.len() == candidate.text.chars().count()).then_some(combined);
                        candidate.aux_hint = (!hints.is_empty()).then(|| hints.join(" "));
                        return candidate;
                    }
                    if let Some((code, hint)) = self.matching_code(&candidate.text, "") {
                        candidate.aux_code = Some(code.into_owned());
                        candidate.aux_hint = hint.map(str::to_owned);
                    }
                    candidate
                })
                .collect();
        };
        items.retain(|candidate| eligible(candidate, self.aux_match_mode));
        if self.aux_match_mode == AuxMatchMode::Word {
            let mut kept: Vec<_> = items
                .into_iter()
                .filter_map(|mut candidate| {
                    let (code, hint) = self.matching_code(&candidate.text, prefix)?;
                    let length = code.len();
                    candidate.aux_code = Some(code.into_owned());
                    candidate.aux_hint = hint.map(str::to_owned);
                    Some((candidate, length))
                })
                .collect();
            kept.sort_by(|a, b| {
                (b.1 == prefix.len())
                    .cmp(&(a.1 == prefix.len()))
                    .then_with(|| b.1.cmp(&a.1))
            });
            return kept.into_iter().map(|(candidate, _)| candidate).collect();
        }
        let words: Vec<Vec<char>> = items
            .iter()
            .map(|candidate| candidate.text.chars().collect())
            .collect();
        let mut matcher = Matcher::new(self);
        if self.aux_match_mode == AuxMatchMode::Difference
            && let Some((indices, positions)) = variant_group(&words)
        {
            let preferred: Vec<_> = indices
                .into_iter()
                .filter_map(|i| {
                    matcher
                        .matches(&words[i], prefix, Some(&positions))
                        .map(|hits| char_candidate(items[i].clone(), &hits, prefix))
                })
                .collect();
            if !preferred.is_empty() {
                return preferred;
            }
        }
        items
            .into_iter()
            .zip(&words)
            .filter_map(|(item, chars)| {
                matcher
                    .matches(chars, prefix, None)
                    .map(|hits| char_candidate(item, &hits, prefix))
            })
            .collect()
    }
}

fn eligible(candidate: &Candidate, mode: AuxMatchMode) -> bool {
    candidate.kind == CandidateKind::Chinese
        || (mode != AuxMatchMode::Word && candidate.kind == CandidateKind::Sentence)
}

fn char_candidate(mut candidate: Candidate, hits: &[MatchedChar<'_>], prefix: &str) -> Candidate {
    let code = if hits.len() == 1 {
        hits[0].code.as_ref()
    } else {
        prefix
    };
    let hint = if candidate.text.chars().nth(1).is_none() {
        hits[0].hint.map(str::to_owned)
    } else {
        Some(
            hits.iter()
                .map(MatchedChar::annotation)
                .collect::<Vec<_>>()
                .join(" · "),
        )
    };
    candidate.aux_code = Some(code.to_owned());
    candidate.aux_hint = hint;
    candidate
}
