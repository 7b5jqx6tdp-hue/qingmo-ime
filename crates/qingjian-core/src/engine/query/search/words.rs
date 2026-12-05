//! 补充路径复用同一份精确词查询和静态/个人路径评分。

use crate::engine::{Engine, Learner};
use crate::ranking::{EntryScore, dynamics::GRAMMAR_FALLBACK};
use crate::sentence::{Context, Conversion, SentenceWord, transition_log_prob};
use qingjian_dictionary::SyllablePattern;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub(super) type Words = HashMap<Vec<String>, Rc<Vec<(SentenceWord, EntryScore)>>>;

impl Engine {
    pub(super) fn exact_sentence_words(
        &self,
        syllables: &[String],
        cache: &mut Words,
    ) -> Rc<Vec<(SentenceWord, EntryScore)>> {
        cache
            .entry(syllables.to_vec())
            .or_insert_with(|| {
                let positions: Vec<_> = syllables
                    .iter()
                    .map(|s| vec![SyllablePattern::complete(s)])
                    .collect();
                let mut words: Vec<_> = self
                    .lookup_exact_all(&positions)
                    .into_iter()
                    .filter_map(|(_, hit)| {
                        let entry = EntryScore::new(
                            hit.frequency,
                            self.learner.dynamic_weight(hit.text, hit.pinyin),
                        );
                        (hit.frequency > 0 || entry.user.is_some()).then(|| {
                            (
                                SentenceWord {
                                    text: hit.text.to_owned(),
                                    syllables: syllables.to_vec(),
                                    placeholder: false,
                                },
                                entry,
                            )
                        })
                    })
                    .collect();
                words.sort_by(|a, b| b.1.value().total_cmp(&a.1.value()));
                let mut seen = HashSet::new();
                words.retain(|(word, _)| seen.insert(word.text.clone()));
                Rc::new(words)
            })
            .clone()
    }

    pub(super) fn score_exact_sentence_path(
        &self,
        path: &mut Conversion,
        cache: &mut Words,
    ) -> bool {
        if self.has_positioned_aux() && !self.positioned_path(path) {
            return false;
        }
        let mut score = 0.0;
        let mut prior = 0.0;
        let mut previous = None;
        let mut earlier = None;
        for word in &path.words {
            let hits = self.exact_sentence_words(&word.syllables, cache);
            let Some((_, entry)) = hits.iter().find(|(hit, _)| hit.text == word.text) else {
                return false;
            };
            score += entry.value()
                + transition_log_prob(
                    &*self.language_model,
                    self.personal(),
                    Context { previous, earlier },
                    &word.text,
                    GRAMMAR_FALLBACK,
                );
            prior += entry.system
                + self
                    .language_model
                    .log_prob(previous, &word.text)
                    .unwrap_or(GRAMMAR_FALLBACK);
            earlier = previous;
            previous = Some(word.text.as_str());
        }
        path.score = score;
        path.static_score = prior;
        path.penalty = 0.0;
        score.is_finite() && prior.is_finite()
    }
}
