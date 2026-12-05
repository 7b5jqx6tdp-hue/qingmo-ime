//! 候选窗专用的定位显示；不修改真实拼音光标，也不用于应用内 marked text。

use super::PositionedStage;
use crate::engine::{Engine, MarkedKind, MarkedSegment, decoded::EngineDecoded};
use crate::{Candidate, CandidateKind};

impl Engine {
    pub fn positioned_aux_preedit(
        &self,
        candidate: Option<&Candidate>,
    ) -> Option<(Vec<MarkedSegment>, usize)> {
        if !self.positioned_enabled
            || (self.positioned.saved.is_empty()
                && !matches!(self.positioned.stage, Some(PositionedStage::Edit { .. })))
            || self.english_mode
            || self.raw_mode()
            || self.question_mode()
            || self.expression_mode()
            || self.code.is_some()
            || !self.phonetic
            || self.zhuyin
        {
            return None;
        }
        let input = self.composition.text();
        let reading = candidate
            .filter(|c| matches!(c.kind, CandidateKind::Chinese | CandidateKind::Sentence))
            .map_or(&[][..], |c| c.syllables.as_slice());
        let EngineDecoded::Shuangpin(decoded) = self.decoded_for_reading(input, reading)? else {
            return None;
        };
        let mut segments = Vec::new();
        let held = self.held_text();
        let mut length = held.chars().count();
        if !held.is_empty() {
            segments.push(MarkedSegment::new(held, MarkedKind::Typed));
        }
        let mut cursor = length;
        let mut focused = None;
        let mut offset = 0;
        let mut first = true;
        for unit in decoded.units() {
            let span = offset..offset + unit.keys.len();
            offset = span.end;
            if unit.is_separator() {
                continue;
            }
            if !first {
                segments.push(MarkedSegment::new("'", MarkedKind::Typed));
                length += 1;
            }
            first = false;
            let start = length;
            length += unit.pinyin.chars().count();
            segments.push(MarkedSegment::new(unit.pinyin.clone(), MarkedKind::Typed));
            let raw_cursor = self.composition.cursor();
            if raw_cursor >= span.end {
                cursor = length;
            } else if raw_cursor > span.start {
                let cut = raw_cursor - span.start;
                let before = self
                    .decode(&unit.keys[..cut])
                    .map(|d| d.marked())
                    .unwrap_or_default();
                cursor = start + before.chars().count().min(unit.pinyin.chars().count());
            }
            let draft = match &self.positioned.stage {
                Some(PositionedStage::Edit { span: target, .. }) if *target == span => {
                    Some(self.aux_code())
                }
                _ => None,
            };
            let saved = self
                .positioned
                .saved
                .iter()
                .find(|c| c.input_span == span)
                .map(|c| c.prefix.as_str());
            if let Some(code) = draft.or(saved) {
                if draft.is_some() {
                    focused = Some(length + 1 + code.chars().count());
                }
                let marker = format!("[{code}]");
                length += marker.chars().count();
                segments.push(MarkedSegment::new(marker, MarkedKind::AuxCode));
                if raw_cursor >= span.end {
                    cursor = length;
                }
            }
        }
        if !decoded.tail().is_empty() {
            let tail = if first {
                decoded.tail().to_owned()
            } else {
                format!("'{}", decoded.tail())
            };
            length += tail.chars().count();
            segments.push(MarkedSegment::new(tail, MarkedKind::Typed));
            if self.composition.cursor() == input.len() {
                cursor = length;
            }
        }
        if let Some(aux) = self.aux_segment() {
            // 普通辅码的光标中间编辑继续使用原有分段，避免将码画到剩余拼音之后。
            if self.composition.cursor() != input.len() {
                return None;
            }
            let text = format!("{}{}", aux.trigger, aux.code);
            length += text.chars().count();
            segments.push(MarkedSegment::new(text, MarkedKind::AuxCode));
            cursor = length;
        }
        Some((segments, focused.unwrap_or(cursor)))
    }
}
