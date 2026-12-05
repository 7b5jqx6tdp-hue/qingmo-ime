//! 固定原有词边界，每条提案只替换一个同音词；不枚举整句的词组合。

use std::collections::HashSet;

use super::words::Words;
use crate::engine::Engine;
use crate::sentence::Conversion;

const MAX_PROPOSALS: usize = 6;
const WORD_ALTERNATIVES: usize = 2;

impl Engine {
    pub(super) fn replacement_sentence_paths(&self, paths: &[Conversion]) -> Vec<Conversion> {
        let mut seen: HashSet<_> = paths
            .iter()
            .map(|p| (p.text.clone(), p.syllables.clone()))
            .collect();
        let mut cache = Words::new();
        let mut proposals = Vec::new();
        // 逐轮取每个位置的第一、第二个同音词，避免某个位置占完补充预算。
        for rank in 0..WORD_ALTERNATIVES {
            for path in paths
                .iter()
                .take(2)
                .filter(|p| p.word_count() >= 2 && !p.altered() && !p.has_placeholder())
            {
                let mut positions: Vec<_> = (0..path.words.len()).collect();
                // 整词被静态频率压住时，优先让它获得一次重排机会。
                positions
                    .sort_by_key(|&index| std::cmp::Reverse(path.words[index].syllables.len()));
                for index in positions {
                    let word = &path.words[index];
                    let alternatives = self.exact_sentence_words(&word.syllables, &mut cache);
                    let start: usize = path.words[..index].iter().map(|w| w.syllables.len()).sum();
                    let Some((replacement, _)) = alternatives
                        .iter()
                        .filter(|(candidate, _)| {
                            candidate.text != word.text
                                && self.positioned_word(
                                    start,
                                    &candidate.text,
                                    candidate.syllables.len(),
                                )
                        })
                        .nth(rank)
                    else {
                        continue;
                    };
                    let mut proposed = path.clone();
                    proposed.words[index] = replacement.clone();
                    proposed.text = proposed.words.iter().map(|w| w.text.as_str()).collect();
                    proposed.rescore = None;
                    if !self.scorer_supports_text(&proposed.text)
                        || seen.contains(&(proposed.text.clone(), proposed.syllables.clone()))
                        || !self.score_exact_sentence_path(&mut proposed, &mut cache)
                    {
                        continue;
                    }
                    seen.insert((proposed.text.clone(), proposed.syllables.clone()));
                    proposals.push(proposed);
                    if proposals.len() >= MAX_PROPOSALS {
                        return proposals;
                    }
                }
            }
        }
        proposals
    }
}
