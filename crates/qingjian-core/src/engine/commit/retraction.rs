//! 学习撤回：同码双读按原单元识别换选，已确认分段组按稳定提交凭据一起退回。

use super::{InputSpelling, LastCommit};
use crate::engine::input_log::{InputLogEntry, InputLogger};
use crate::engine::{Engine, Learner};

impl Engine {
    pub(in crate::engine) fn apply_retraction(
        &mut self,
        input: &str,
        text: &str,
        spelling: Option<&InputSpelling>,
    ) {
        let Some(index) = self.recent_commits.iter().rposition(|c| {
            c.is_erased()
                && (c.same_input(input)
                    || c.spelling
                        .as_ref()
                        .is_some_and(|s| spelling.is_some_and(|current| s.matches(current))))
        }) else {
            if let Some(erased) = self
                .recent_commits
                .iter()
                .rev()
                .find(|c| c.is_erased() && is_retyped(&c.input, input))
            {
                self.logger.record(InputLogEntry::Retype {
                    before: erased.input.clone(),
                    after: input.to_owned(),
                    of: erased.log_id,
                });
            }
            self.recent_commits.retain(|c| !c.is_erased());
            return;
        };
        // 相同首词保留后续片段，继续按后续换选决定是否撤回旧组合。
        if self.recent_commits[index].text == text {
            self.recent_commits.remove(index);
            return;
        }
        let end = self.recent_commits[index]
            .group_end
            .and_then(|id| {
                self.recent_commits
                    .iter()
                    .enumerate()
                    .skip(index)
                    .find(|(_, c)| c.log_id == id)
                    .map(|(i, _)| i + 1)
            })
            .filter(|end| {
                self.recent_commits[index..*end]
                    .iter()
                    .all(LastCommit::is_erased)
            })
            .unwrap_or(index + 1);
        let previous: Vec<_> = self.recent_commits.drain(index..end).collect();
        for last in previous {
            self.retract_commit(last, text);
        }
    }

    fn retract_commit(&mut self, last: LastCommit, text: &str) {
        tracing::debug!(retracted = %last.text, chosen = %text, "上次选错了，撤销它的学习");
        self.logger.record(InputLogEntry::Retract {
            of: last.log_id,
            text: last.text.clone(),
            chosen: text.to_owned(),
        });
        if let Some(event) = last.dynamic_event {
            self.learner.undo_phonetic(event);
        }
        if let Some(chosen) = &last.chosen {
            self.learner.unrecord(chosen);
            self.learner.unrecord_choice(&last.input, chosen);
        }
        for transition in &last.transitions {
            self.learner.unrecord_transition(
                transition.context(),
                &transition.word,
                transition.times,
            );
        }
        for (typed, intended) in &last.typos {
            self.learner.unrecord_typo(typed, intended);
        }
        if let Some((key, phrase)) = &last.phrase {
            self.learner.unrecord_choice(key, phrase);
        }
    }
}

/// 重打后的键串都足够长、存在少量编辑差异时记为改键，而非同码换选。
fn is_retyped(before: &str, after: &str) -> bool {
    before.len() >= RETYPE_MIN_LETTERS
        && after.len() >= RETYPE_MIN_LETTERS
        && before != after
        && edit_distance(before, after) <= RETYPE_MAX_EDITS
}

/// 跨上屏重打的键串最少几个字母才算数。
const RETYPE_MIN_LETTERS: usize = 3;

/// 跨上屏重打最多差几处编辑。
const RETYPE_MAX_EDITS: usize = 2;

/// Levenshtein 编辑距离（按字节，键串都是 ASCII）。
fn edit_distance(a: &str, b: &str) -> usize {
    let a = a.as_bytes();
    let b = b.as_bytes();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0; b.len() + 1];
    for (i, &ca) in a.iter().enumerate() {
        current[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            current[j + 1] = (previous[j] + cost)
                .min(previous[j + 1] + 1)
                .min(current[j] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}
