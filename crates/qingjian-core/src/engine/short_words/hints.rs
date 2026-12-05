//! 只提示当前实际可用、比已输入编码更短的写法；尊重个人覆盖、方案开关和字形设置。

use super::table;
use crate::{Candidate, CandidateKind, Engine};

impl Engine {
    pub fn short_code_hint(&self, candidate: &Candidate) -> Option<String> {
        if !self.short_code_hints
            || !self.short_word_context()
            || !matches!(
                candidate.kind,
                CandidateKind::Chinese | CandidateKind::Sentence | CandidateKind::Custom(_)
            )
        {
            return None;
        }
        let original = self
            .traditional_map
            .borrow()
            .get(&candidate.text)
            .cloned()
            .unwrap_or_else(|| candidate.text.clone());
        let mut codes = Vec::new();
        if self.moqi_short_words {
            codes.extend_from_slice(table::one().codes(&original));
        }
        if self.moqi_super_two {
            codes.extend_from_slice(table::two().codes(&original));
        }
        if self.moqi_super_three {
            codes.extend_from_slice(table::three().codes(&original));
        }
        if self.moqi_super_four {
            codes.extend_from_slice(table::four().codes(&original));
        }
        codes.extend(
            self.custom_phrases
                .iter()
                .filter(|phrase| phrase.enabled && phrase.text == candidate.text)
                .map(|phrase| phrase.code.as_str()),
        );
        codes.retain(|code| {
            self.short_word_length(code.len()) && code.len() < self.composition.text().len()
        });
        codes.sort_unstable_by_key(|code| (code.len(), *code));
        codes.dedup();
        codes
            .into_iter()
            .find(|code| {
                self.resolve_short_word(code)
                    .is_some_and(|resolved| resolved.text == candidate.text)
            })
            .map(str::to_owned)
    }
}
