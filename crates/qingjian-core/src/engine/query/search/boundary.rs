//! 从已有路径的相邻两个词移动边界，只提出字典确实存在的同读音组合。

use std::collections::HashSet;

use super::words::Words;

use crate::engine::Engine;
use crate::sentence::{Conversion, MAX_WORD_SYLLABLES};

const MAX_PROPOSALS: usize = 4;

impl Engine {
    pub(super) fn boundary_sentence_paths(&self, paths: &[Conversion]) -> Vec<Conversion> {
        let mut seen: HashSet<_> = paths
            .iter()
            .map(|p| (p.text.clone(), p.syllables.clone()))
            .collect();
        let mut cache = Words::new();
        let mut proposals = Vec::new();
        for path in paths
            .iter()
            .take(2)
            .filter(|p| !p.altered() && !p.has_placeholder())
        {
            for index in 0..path.words.len().saturating_sub(1) {
                let left = &path.words[index];
                let right = &path.words[index + 1];
                let syllables: Vec<_> = left
                    .syllables
                    .iter()
                    .chain(&right.syllables)
                    .cloned()
                    .collect();
                for split in 1..syllables.len() {
                    if split == left.syllables.len()
                        || split > MAX_WORD_SYLLABLES
                        || syllables.len() - split > MAX_WORD_SYLLABLES
                    {
                        continue;
                    }
                    let lefts = self.exact_sentence_words(&syllables[..split], &mut cache);
                    let rights = self.exact_sentence_words(&syllables[split..], &mut cache);
                    let start: usize = path.words[..index].iter().map(|w| w.syllables.len()).sum();
                    for (left, _) in lefts
                        .iter()
                        .filter(|(w, _)| self.positioned_word(start, &w.text, w.syllables.len()))
                        .take(2)
                    {
                        for (right, _) in rights
                            .iter()
                            .filter(|(w, _)| {
                                self.positioned_word(start + split, &w.text, w.syllables.len())
                            })
                            .take(2)
                        {
                            let mut proposed = path.clone();
                            proposed
                                .words
                                .splice(index..index + 2, [left.clone(), right.clone()]);
                            proposed.text =
                                proposed.words.iter().map(|w| w.text.as_str()).collect();
                            proposed.rescore = None;
                            if !self.scorer_supports_text(&proposed.text)
                                || seen
                                    .contains(&(proposed.text.clone(), proposed.syllables.clone()))
                            {
                                continue;
                            }
                            if self.score_exact_sentence_path(&mut proposed, &mut cache) {
                                proposals.push(proposed);
                            }
                        }
                    }
                }
            }
        }
        proposals.sort_by(|a, b| b.score.total_cmp(&a.score));
        proposals.retain(|path| seen.insert((path.text.clone(), path.syllables.clone())));
        proposals.truncate(MAX_PROPOSALS);
        proposals
    }
}
