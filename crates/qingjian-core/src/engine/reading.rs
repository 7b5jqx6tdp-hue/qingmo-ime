//! 拼音行随高亮候选的读音分段；不重新查询、不改变候选或真实按键。
use super::{Engine, MarkedKind, MarkedSegment};
use crate::{Candidate, CandidateKind};
impl Engine {
    pub fn candidate_preedit(&self, candidate: &Candidate) -> Option<(Vec<MarkedSegment>, usize)> {
        if !matches!(
            candidate.kind,
            CandidateKind::Chinese | CandidateKind::Sentence | CandidateKind::Cloud
        ) || candidate.syllables.is_empty()
            || self.raw_mode()
            || self.question_mode()
        {
            return None;
        }
        let (consumed, _) = self.consumed_by(candidate);
        if consumed == 0 {
            return None;
        }
        let mut active = candidate.syllables.join("'");
        let remaining = self.marked_rest(&self.composition.scope()[consumed..]);
        if !remaining.is_empty() {
            active.push('\'');
            active.push_str(&remaining);
        }
        Some(self.preedit_with_reading(active))
    }

    /// 只让完整的合法双读单元跟随当前候选，不补写残缺音节或候选的未输入部分。
    pub fn candidate_equivalent_preedit(
        &self,
        candidate: &Candidate,
    ) -> Option<(Vec<MarkedSegment>, usize)> {
        if !self.phonetic
            || self.code_scheme().is_some()
            || self.english_mode()
            || self.is_zhuyin_mode()
            || self.raw_mode()
            || self.question_mode()
            || !matches!(
                candidate.kind,
                CandidateKind::Chinese | CandidateKind::Sentence
            )
        {
            return None;
        }
        let layout = self
            .shuangpin()
            .filter(|layout| layout.has_equivalences())?;
        let scope = self.composition.scope();
        let decoded = layout.decode_fuzzy(scope, self.fuzzy);
        if !decoded
            .units()
            .iter()
            .any(|unit| unit.complete && layout.equivalent_pinyin(&unit.keys).is_some())
            || !self.candidate_consumes_input(candidate)
        {
            return None;
        }
        let display = self
            .decoded_for_reading(scope, &candidate.syllables)?
            .marked();
        Some(self.preedit_with_reading(display))
    }

    fn preedit_with_reading(&self, active: String) -> (Vec<MarkedSegment>, usize) {
        let held = self.held_text();
        let mut segments = Vec::new();
        if !held.is_empty() {
            segments.push(MarkedSegment::new(held.clone(), MarkedKind::Typed));
        }
        segments.push(MarkedSegment::new(active, MarkedKind::Typed));
        if let Some(aux) = self.aux_segment() {
            segments.push(MarkedSegment::new(
                aux.trigger.to_string(),
                MarkedKind::Typed,
            ));
            if !aux.code.is_empty() {
                segments.push(MarkedSegment::new(aux.code, MarkedKind::AuxCode));
            }
        }
        let cursor = if self.composition.cursor() == 0 {
            held.chars().count()
        } else {
            segments.iter().map(|s| s.text.chars().count()).sum()
        };
        let rest = self.marked_rest(self.composition.rest());
        if !rest.is_empty() {
            segments.push(MarkedSegment::new(format!("'{rest}"), MarkedKind::Rest));
        }
        (segments, cursor)
    }
}
