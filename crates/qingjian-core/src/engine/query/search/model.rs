//! 单独的召回模型，不参与词级首选或原始读法的最终比较。

use crate::ranking::dynamics::GRAMMAR_FALLBACK;
use crate::sentence::{Context, Conversion, LanguageModel, Personal, transition_log_prob};

pub(in crate::engine) struct SearchModel {
    pub source: String,

    pub model: Box<dyn LanguageModel>,
}

impl SearchModel {
    pub fn rebase(
        &self,
        path: &mut Conversion,
        primary: &dyn LanguageModel,
        personal: Personal<'_>,
    ) -> bool {
        let mut previous = None;
        let mut earlier = None;
        let mut delta = 0.0;
        let mut static_delta = 0.0;
        for word in &path.words {
            let context = Context { previous, earlier };
            delta += transition_log_prob(primary, personal, context, &word.text, GRAMMAR_FALLBACK)
                - transition_log_prob(
                    &*self.model,
                    personal,
                    context,
                    &word.text,
                    GRAMMAR_FALLBACK,
                );
            static_delta += primary
                .log_prob(previous, &word.text)
                .unwrap_or(GRAMMAR_FALLBACK)
                - self
                    .model
                    .log_prob(previous, &word.text)
                    .unwrap_or(GRAMMAR_FALLBACK);
            earlier = previous;
            previous = Some(word.text.as_str());
        }
        path.score += delta;
        path.static_score += static_delta;
        path.score.is_finite() && path.static_score.is_finite()
    }
}
