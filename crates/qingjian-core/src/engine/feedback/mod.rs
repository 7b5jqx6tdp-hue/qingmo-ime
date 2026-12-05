//! 输入时产生的成功反馈；只在输入事件结束后读取，不挂在查询和重画上。

mod flykey;

pub use flykey::FlykeyFeedback;

use super::Engine;
use crate::{Candidate, CandidateKind};

impl Engine {
    /// 确认某个候选后，将双读提示收敛为实际采用的读音（也包括原读法）。
    pub fn resolved_flykey_feedback(&self, candidate: &Candidate) -> Vec<FlykeyFeedback> {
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
            return Vec::new();
        }
        let Some(layout) = self.shuangpin().filter(|layout| layout.has_equivalences()) else {
            return Vec::new();
        };
        if !self.candidate_consumes_input(candidate) {
            return Vec::new();
        }
        let decoded = layout.decode_fuzzy(self.composition.scope(), self.fuzzy);
        decoded
            .units()
            .iter()
            .filter(|unit| !unit.is_separator())
            .zip(&candidate.syllables)
            .filter(|(unit, syllable)| {
                unit.complete
                    && layout
                        .equivalent_pinyin(&unit.keys)
                        .is_some_and(|alternative| {
                            syllable.as_str() == unit.pinyin.as_str()
                                || syllable.as_str() == alternative.as_str()
                        })
            })
            .map(|(unit, syllable)| FlykeyFeedback {
                keys: unit.keys.clone(),
                pinyin: syllable.clone(),
            })
            .collect()
    }

    /// 与 push 相同，只为末尾新追加的小写键报告刚完成的飞键。
    pub fn push_with_feedback(&mut self, key: char) -> Option<FlykeyFeedback> {
        let appended =
            key.is_ascii_lowercase() && self.composition.cursor() == self.composition.text().len();
        self.push(key);
        appended.then(|| self.completed_flykey()).flatten()
    }

    /// 当前最后一个解码单元是不是飞键。仅供成功写入按键后读取，查询/编辑不触发反馈。
    pub fn completed_flykey(&self) -> Option<FlykeyFeedback> {
        if !self.phonetic
            || self.code_scheme().is_some()
            || self.english_mode()
            || self.is_zhuyin_mode()
            || self.in_aux()
            || self.expression_mode()
            || self.question_mode()
            || self.raw_mode()
            || self.symbol_panel().is_some()
            || self.composition.cursor() != self.composition.text().len()
        {
            return None;
        }
        let layout = self.shuangpin()?;
        let decoded = layout.decode(self.composition.text());
        if !decoded.tail().is_empty() {
            return None;
        }
        let unit = decoded.units().last()?;
        if !unit.complete {
            return None;
        }
        Some(FlykeyFeedback {
            keys: unit.keys.clone(),
            pinyin: layout.feedback_pinyin(&unit.keys)?,
        })
    }
}
