//! 实验性双路召回：词库路径保底，辅助搜索仅补充供字符模型重排的路径。

mod boundary;
mod evidence;
mod model;
mod paths;
mod replacements;
mod words;

#[cfg(test)]
mod tests;

pub use evidence::SearchEvidence;
pub(in crate::engine) use model::SearchModel;
pub(in crate::engine) use paths::SearchPaths;

use crate::candidate::{Candidate, CandidateKind};
use crate::engine::{Engine, Learner, RESCORE_PATHS};
use crate::sentence::{self, LanguageModel};
use qingjian_dictionary::SyllablePattern;

impl Engine {
    /// 补充召回只影响后续查询，已经显示的候选仍可按原凭据确认。
    pub fn set_search_model(
        &mut self,
        model: Option<Box<dyn LanguageModel>>,
        source: impl Into<String>,
    ) {
        self.search_model = model.map(|model| SearchModel {
            model,
            source: source.into(),
        });
        self.invalidate_rescoring_decisions();
    }

    /// 仅从当前词库补充同音词及相邻分词，不要求辅助词序资源。
    pub fn set_dictionary_sentence_search(&mut self, enabled: bool) {
        if self.dictionary_sentence_search == enabled {
            return;
        }
        self.dictionary_sentence_search = enabled;
        self.invalidate_rescoring_decisions();
    }

    pub fn dictionary_sentence_search_enabled(&self) -> bool {
        self.dictionary_sentence_search
    }

    pub fn has_search_model(&self) -> bool {
        self.search_model.is_some()
    }

    pub(in crate::engine) fn collect_sentence_paths(
        &self,
        patterns: &[SyllablePattern<'_>],
        typos: bool,
        want: usize,
    ) -> SearchPaths {
        let mut paths = SearchPaths::new(self.raw_sentence_paths(patterns, typos, false, want));
        if !self.dictionary_sentence_search && self.search_model.is_none() {
            return paths;
        }
        if paths.paths.is_empty()
            || want < 2
            || self.neural_weight == 0.0
            || !self.has_sentence_scorer()
            || patterns.iter().any(|pattern| !pattern.complete)
        {
            return paths;
        }
        if let Some(search) = &self.search_model {
            let expanded = self.expand_positions(patterns, typos);
            let positions = expanded.positions();
            let position_filter = crate::engine::aux_code::positioned::PositionFilter::new(self);
            let proposals = sentence::convert_paths_constrained(
                &self.all_dictionaries(),
                &positions,
                false,
                RESCORE_PATHS,
                &*search.model,
                self.personal(),
                |text, pinyin| self.learner.dynamic_weight(text, pinyin),
                |index, syllable| expanded.cost(index, syllable),
                &mut self.span_cache.borrow_mut(),
                self.has_positioned_aux()
                    .then_some(&position_filter as &dyn sentence::SpanConstraint),
            );
            for mut proposed in proposals {
                if proposed.has_placeholder()
                    || !self.scorer_supports_text(&proposed.text)
                    || proposed.altered()
                    || proposed.word_count() < 2
                    || proposed.syllables.len() != patterns.len()
                    || positions
                        .iter()
                        .zip(&proposed.syllables)
                        .any(|(forms, syllable)| !forms.iter().any(|p| p.accepts(syllable)))
                    || paths.paths.iter().any(|path| {
                        path.text == proposed.text && path.syllables == proposed.syllables
                    })
                {
                    continue;
                }
                let search_score = proposed.score;
                if !search.rebase(&mut proposed, &*self.language_model, self.personal()) {
                    continue;
                }
                if let Some(snapshot) = self.last_query.borrow_mut().as_mut() {
                    snapshot.search.push(SearchEvidence {
                        source: search.source.clone(),
                        text: proposed.text.clone(),
                        syllables: proposed.syllables.clone(),
                        search_score,
                        baseline_score: proposed.score,
                    });
                }
                paths.push_added(proposed);
            }
        }
        for proposed in self.boundary_sentence_paths(&paths.paths) {
            if let Some(snapshot) = self.last_query.borrow_mut().as_mut() {
                snapshot.search.push(SearchEvidence {
                    source: "相邻词边界补充".into(),
                    text: proposed.text.clone(),
                    syllables: proposed.syllables.clone(),
                    search_score: proposed.score,
                    baseline_score: proposed.score,
                });
            }
            paths.push_added(proposed);
        }
        for proposed in self.replacement_sentence_paths(&paths.paths) {
            if let Some(snapshot) = self.last_query.borrow_mut().as_mut() {
                snapshot.search.push(SearchEvidence {
                    source: "同音词替换补充".into(),
                    text: proposed.text.clone(),
                    syllables: proposed.syllables.clone(),
                    search_score: proposed.score,
                    baseline_score: proposed.score,
                });
            }
            paths.push_replacement(proposed);
        }
        paths
    }

    pub fn sentence_search_evidence(&self, candidate: &Candidate) -> Option<SearchEvidence> {
        if candidate.kind != CandidateKind::Sentence {
            return None;
        }
        let snapshot = self.last_query.borrow();
        let snapshot = snapshot.as_ref()?;
        if snapshot.scope != self.composition.scope()
            || snapshot.revision != self.query_revision.get()
        {
            return None;
        }
        snapshot
            .search
            .iter()
            .find(|path| path.text == candidate.text && path.syllables == candidate.syllables)
            .cloned()
    }
}
