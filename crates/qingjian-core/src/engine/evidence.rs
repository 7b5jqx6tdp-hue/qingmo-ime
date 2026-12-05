//! 读取查询当时保存的证据，禁止重新查词猜测获选来源。

use super::Engine;
use crate::candidate::{Candidate, CandidateKind};
use crate::ranking::WordEvidence;

impl Engine {
    /// 外层 None 是没有有效展示；Some(None) 是展示时明确没有整段纠错。
    pub(super) fn displayed_correction(&self) -> Option<Option<crate::correction::Correction>> {
        let snapshot = self.last_query.borrow();
        let snapshot = snapshot.as_ref()?;
        (snapshot.complete
            && snapshot.scope == self.composition.scope()
            && snapshot.revision == self.query_revision.get())
        .then(|| snapshot.correction.clone())
    }

    pub fn word_evidence(&self, candidate: &Candidate) -> Option<WordEvidence> {
        if candidate.kind != CandidateKind::Chinese {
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
            .words
            .iter()
            .find(|e| e.text == candidate.text && e.reading == candidate.syllables.join(" "))
            .cloned()
    }

    /// 本次查询是否找到无需组句的可靠完整词；没有有效查询时返回 None。
    pub fn has_reliable_match(&self) -> Option<bool> {
        let snapshot = self.last_query.borrow();
        let snapshot = snapshot.as_ref()?;
        (snapshot.scope == self.composition.scope()
            && snapshot.revision == self.query_revision.get())
        .then_some(snapshot.reliable_match)
    }

    /// 查询实际采用的路径及重排前分数；整句上屏与 CLI 读取同一份结果。
    pub fn sentence_evidence(&self, candidate: &Candidate) -> Option<crate::sentence::Conversion> {
        let snapshot = self.last_query.borrow();
        let snapshot = snapshot.as_ref()?;
        if snapshot.scope != self.composition.scope()
            || snapshot.revision != self.query_revision.get()
        {
            return None;
        }
        snapshot
            .paths
            .iter()
            .find(|path| path.text == candidate.text && path.syllables == candidate.syllables)
            .cloned()
    }

    pub(super) fn remember_path(&self, path: &crate::sentence::Conversion) {
        if let Some(snapshot) = self.last_query.borrow_mut().as_mut() {
            snapshot.paths.push(path.clone());
        }
    }
}
