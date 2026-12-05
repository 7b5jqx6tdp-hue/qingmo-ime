//! 上屏：高亮候选、指定候选、拼音原样。

use qingjian_core::{Candidate, CommitIntent};

use super::QingjianInputController;
use crate::host;
use crate::imk::TextClient;

impl QingjianInputController {
    pub(super) fn commit_highlighted(&self, client: TextClient<'_>) -> bool {
        let selected = host::with(|h| {
            let intent = if h.session.navigated {
                CommitIntent::Explicit
            } else {
                CommitIntent::Implicit
            };
            (
                h.session.candidate(h.session.highlighted),
                intent,
                h.session.highlighted < h.session.layout.len(),
            )
        });
        match selected {
            Some((Some(candidate), intent, _)) => {
                self.commit_candidate_with_intent(candidate, intent, client)
            }
            Some((None, _, true)) => true,
            _ => self.commit_raw(client),
        }
    }

    /// 上屏第 `index` 个候选；没有候选时上屏拼音本身。上屏后剩余拼音继续组句。
    pub(super) fn commit_index(&self, index: usize, client: TextClient<'_>) -> bool {
        let candidate = host::with(|h| h.session.candidate(index)).flatten();
        let Some(candidate) = candidate else {
            if host::with(|h| index < h.session.layout.len()).unwrap_or(false) {
                return true;
            }
            return self.commit_raw(client);
        };
        self.commit_candidate(candidate, client)
    }

    pub(super) fn commit_candidate(&self, candidate: Candidate, client: TextClient<'_>) -> bool {
        self.commit_candidate_with_intent(candidate, CommitIntent::Explicit, client)
    }

    fn commit_candidate_with_intent(
        &self,
        candidate: Candidate,
        intent: CommitIntent,
        client: TextClient<'_>,
    ) -> bool {
        let Some((text, feedback)) = host::with(|h| {
            let _latency = crate::imk::LatencySpan::new("core.commit_candidate");
            let feedback = h.engine.resolved_flykey_feedback(&candidate);
            (h.engine.commit_with_intent(&candidate, intent), feedback)
        }) else {
            return false;
        };
        tracing::debug!(%text, "commit");
        if !text.is_empty() {
            client.insert_text(&text);
        }
        self.refresh(client);
        if host::with(|h| h.settings.config().general.moqi_ambiguous_flykeys).unwrap_or(false) {
            // 浮窗最多两条，长句中重复使用派生时也不逐个重画已经看不到的旧反馈。
            for flykey in &feedback[feedback.len().saturating_sub(2)..] {
                self.show_input_feedback(None, Some(flykey));
            }
        }
        true
    }

    /// 标点等边界先确认已选部分，防止它排到标点之后。
    pub(super) fn release_held(&self, client: TextClient<'_>) {
        if let Some(text) = host::with(|h| h.engine.take_held())
            && !text.is_empty()
        {
            client.insert_text(&text);
            self.refresh(client);
        }
    }

    /// 把拼音原样上屏并清空。缓冲区为空时返回 false。
    pub(super) fn commit_raw(&self, client: TextClient<'_>) -> bool {
        let Some(raw) = host::with(|h| {
            let _latency = crate::imk::LatencySpan::new("core.commit_raw");
            h.engine.take_raw()
        }) else {
            return false;
        };
        if raw.is_empty() {
            return false;
        }
        tracing::debug!(%raw, "commit raw");
        client.insert_text(&raw);
        self.refresh(client);
        true
    }
}
