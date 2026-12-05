//! 分段选择暂存在 Core，确认时使用选择当时的证据提交；撤回和取消不写学习、日志或统计。

mod selection;

pub(super) use selection::HeldSelection;

use super::{CommitIntent, Engine, choice_key};
use crate::candidate::{Candidate, CandidateKind};

impl Engine {
    /// 尚未确认的输入既包括剩余按键，也包括已选但未交给应用的文字。
    pub fn is_composing(&self) -> bool {
        !self.composition.is_empty() || !self.held.is_empty()
    }

    /// 开关只改变之后的选择；关掉时已有暂存仍会在确认时一起提交。
    pub fn set_hold_selections(&mut self, enabled: bool) {
        self.hold_selections = enabled;
    }

    pub fn held_text(&self) -> String {
        self.held
            .iter()
            .map(|item| item.candidate.text.as_str())
            .collect()
    }

    pub(super) fn hold_candidate(&mut self, candidate: &Candidate, intent: CommitIntent) -> bool {
        if !self.hold_selections
            || self.english_mode
            || !self.phonetic
            || !matches!(
                candidate.kind,
                CandidateKind::Chinese | CandidateKind::Sentence | CandidateKind::Cloud
            )
        {
            return false;
        }
        let (consumed, _) = self.consumed_by(candidate);
        if consumed == 0 || consumed >= self.composition.text().len() {
            return false;
        }
        let before = self.composition.clone();
        let keys = before.prefix(consumed);
        let chain = self.chain.clone();
        let snapshot = self.last_query.borrow().clone();
        let correction = self.correction_cache.borrow().clone();
        let positioned = self.positioned.clone();
        let aux = self.aux_code.take();
        let displayed = self.displayed.clone();
        if self.held.is_empty() {
            let (_, key) = self.whole_scope();
            self.chain.begin_buffer(key);
        }
        self.positioned_rebase(0..consumed, 0);
        self.composition.drain_prefix(consumed);
        self.chain
            .advance(&candidate.text, &candidate.syllables, true);
        self.held.push(HeldSelection {
            candidate: candidate.clone(),
            intent,
            shuangpin: self.shuangpin.clone(),
            zhuyin: self.zhuyin,
            phonetic: self.phonetic,
            traditional: self.traditional,
            stored_text: self.traditional_map.borrow().get(&candidate.text).cloned(),
            keys,
            before,
            chain,
            snapshot,
            correction,
            aux,
            positioned,
            displayed,
        });
        self.forget_span_cache();
        true
    }

    /// 确认已选部分，未选拼音继续保留。学习使用当时的候选与路径，不再查询猜测来源。
    pub fn take_held(&mut self) -> String {
        if self.held.is_empty() {
            return String::new();
        }
        let input: String = self
            .held
            .iter()
            .map(|item| item.keys.text())
            .chain(std::iter::once(self.composition.text()))
            .collect();
        let key = choice_key(&input, input.len());
        let remaining = self.composition.clone();
        let active_mode = (
            self.shuangpin.clone(),
            self.zhuyin,
            self.phonetic,
            self.english_mode,
            self.traditional,
        );
        let active_traditional_map = std::mem::take(&mut *self.traditional_map.borrow_mut());
        let active_snapshot = self.last_query.borrow().clone();
        let active_correction = self.correction_cache.borrow().clone();
        let active_aux = self.aux_code.take();
        let active_positioned = self.positioned.clone();
        let active_positioned_version = self.positioned_version;
        let displayed = std::mem::take(&mut self.displayed);
        let selections = std::mem::take(&mut self.held);
        self.chain = selections[0].chain.clone();
        let mut text = String::new();
        for selection in selections {
            self.composition = selection.before;
            self.shuangpin = selection.shuangpin;
            self.zhuyin = selection.zhuyin;
            self.phonetic = selection.phonetic;
            self.english_mode = false;
            self.traditional = selection.traditional;
            self.traditional_map.borrow_mut().clear();
            if let Some(stored) = selection.stored_text {
                self.traditional_map
                    .borrow_mut()
                    .insert(selection.candidate.text.clone(), stored);
            }
            self.aux_code = selection.aux;
            self.positioned = selection.positioned;
            if let Some(snapshot) = &selection.snapshot {
                self.positioned_version = snapshot.positioned_version;
            }
            self.displayed = selection.displayed;
            let mut snapshot = selection.snapshot;
            if let Some(snapshot) = &mut snapshot {
                // 这是已由用户选择的历史证据；前一段确认导致的缓存版本变化不使它失效。
                snapshot.revision = self.query_revision.get();
            }
            *self.last_query.borrow_mut() = snapshot;
            *self.correction_cache.borrow_mut() = selection.correction;
            text.push_str(&self.commit_immediate(&selection.candidate, selection.intent));
            self.chain.set_buffer_key(key.clone());
        }
        self.composition = remaining;
        (
            self.shuangpin,
            self.zhuyin,
            self.phonetic,
            self.english_mode,
            self.traditional,
        ) = active_mode;
        *self.traditional_map.borrow_mut() = active_traditional_map;
        self.aux_code = active_aux;
        self.positioned = active_positioned;
        self.positioned_version = active_positioned_version;
        self.displayed = displayed;
        let mut active_snapshot = active_snapshot;
        if let Some(snapshot) = &mut active_snapshot {
            snapshot.revision = self.query_revision.get();
        }
        *self.last_query.borrow_mut() = active_snapshot;
        *self.correction_cache.borrow_mut() = active_correction;
        text
    }

    pub(super) fn undo_selection(&mut self) -> bool {
        let Some(selection) = self.held.pop() else {
            return false;
        };
        self.composition.prepend(&selection.keys);
        self.chain = selection.chain;
        self.aux_code = selection.aux;
        if self.positioned_enabled
            && selection.positioned.configuration == self.positioned_configuration
        {
            self.positioned = selection.positioned;
        } else {
            if selection.positioned.stage.is_some() {
                self.aux_code = None;
            }
            self.positioned = Default::default();
        }
        self.positioned_changed();
        self.forget_span_cache();
        *self.last_query.borrow_mut() = None;
        true
    }

    pub(super) fn discard_held(&mut self) {
        if let Some(first) = self.held.first() {
            self.chain = first.chain.clone();
        }
        self.held.clear();
    }
}
