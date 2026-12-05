use std::collections::{BTreeMap, HashMap};

use crate::engine::rescoring::batch::{ScoreBatch, ScoredBatch};

/// 神经分缓存：一组条件（前文 + 用户按键）下各整句文本的神经分。
///
/// 一次查询里整句转换会跑好几遍（纠错变体、中英混输比分……），同一段前文下同一条文本只该问模型一次；
/// 异步打分时查询先把「还没分的文本」攒在 `wanted` 里，壳在停顿后一次送去后台，结果回来按文本填进来，
/// 再查一次就都在缓存里了。前文一变整张表作废。
#[derive(Debug, Default)]
pub(crate) struct NeuralCache {
    /// 这些分数对应的前文。
    context: String,

    /// 这些分数对应的用户按键（P2C 的条件；字级模型用不到，但两者一起构成缓存身份）。
    keys: String,

    /// 原始输入作用域；同一查询中的内部拼音条件不能互相取消。
    scope: String,

    /// 同一前文内按输入片段分组，纠错/混输比较暂时换片段时不丢已完成的分数。
    scores: HashMap<String, HashMap<String, f64>>,

    /// 还没有分、等着送去后台的文本（不重复）。
    wanted: BTreeMap<String, Vec<String>>,

    expected: BTreeMap<String, Vec<String>>,

    request_id: Option<u64>,

    generating: bool,

    /// 模型不经词图、直接按按键生成的整句，连同生成时用的那段按键。
    ///
    /// 这段按键与打分用的 `keys` 不是一回事：打分的条件是某一批路径覆盖的那段（英文尾巴那条只覆盖头段），
    /// 生成的条件永远是整段作用域。所以自带一份键，不跟着 [`Self::ensure_condition`] 作废。
    /// 前文不参与：P2C 只认按键。
    generated: Option<(String, Vec<String>)>,

    /// 还没生成、等着送去后台的那段按键。
    generation_wanted: Option<String>,

    /// 已请求或正在等待的生成条件，发送任务后也保留，用于拒绝旧轮次。
    generation_expected: Option<String>,
}

/// 缓存最多留多少条文本：前文不变时一次组句里的候选也就几十条，超过说明有别的东西在刷。
const MAX_ENTRIES: usize = 1024;

impl NeuralCache {
    /// 输入变了取消待发和在途请求，已算出的纯分数仍可按条件复用。
    pub fn begin_scope(&mut self, scope: &str) {
        if self.scope == scope {
            return;
        }
        self.scope = scope.to_owned();
        self.cancel_pending();
    }

    /// 显式清空或切换会话也会开始新一轮，即使随后重打了相同的字符串。
    pub fn cancel_pending(&mut self) {
        self.wanted.clear();
        self.expected.clear();
        self.request_id = None;
        self.generating = false;
        self.generation_wanted = None;
        self.generation_expected = None;
    }

    /// 前文变了清评分；同一作用域切换拼音条件只切换分组，不丢其他组的请求。
    pub fn ensure_condition(&mut self, context: &str, keys: &str) {
        if self.context != context {
            self.context.clear();
            self.context.push_str(context);
            self.scores.clear();
            self.wanted.clear();
            self.expected.clear();
            if !self.generating {
                self.request_id = None;
            }
        }
        if self.keys != keys {
            self.keys.clear();
            self.keys.push_str(keys);
        }
        if self.scores.values().map(HashMap::len).sum::<usize>() > MAX_ENTRIES {
            self.scores.clear();
        }
    }

    pub fn context(&self) -> &str {
        &self.context
    }

    pub fn get(&self, text: &str) -> Option<f64> {
        self.scores.get(&self.keys)?.get(text).copied()
    }

    pub fn insert(&mut self, text: &str, score: f64) {
        self.scores
            .entry(self.keys.clone())
            .or_default()
            .insert(text.to_owned(), score);
    }

    /// 记下一条要分的文本；已经有分或已经在等的不重复记。
    pub fn want(&mut self, text: &str) {
        if self.get(text).is_some()
            || self
                .expected
                .get(&self.keys)
                .is_some_and(|texts| texts.iter().any(|s| s == text))
            || self.wanted.values().map(Vec::len).sum::<usize>() >= MAX_ENTRIES
        {
            return;
        }
        let texts = self.wanted.entry(self.keys.clone()).or_default();
        if !texts.iter().any(|s| s == text) {
            texts.push(text.to_owned());
        }
    }

    pub fn has_wanted(&self) -> bool {
        !self.wanted.is_empty()
    }

    /// 取走等着送去后台的文本。
    pub fn take_wanted(&mut self) -> Vec<ScoreBatch> {
        let mut wanted = std::mem::take(&mut self.wanted);
        self.expected = wanted.clone();
        let preferred = wanted.remove(&self.keys).map(|texts| ScoreBatch {
            keys: self.keys.clone(),
            texts,
        });
        preferred
            .into_iter()
            .chain(
                wanted
                    .into_iter()
                    .map(|(keys, texts)| ScoreBatch { keys, texts }),
            )
            .collect()
    }

    pub fn request_id(&self) -> Option<u64> {
        self.request_id
    }

    pub fn bind_request(&mut self, id: u64, generating: bool) {
        self.request_id = Some(id);
        self.generating = generating;
    }

    pub fn finish_request(&mut self, id: u64) {
        if self.request_id == Some(id) {
            self.request_id = None;
            self.generating = false;
            self.expected.clear();
        }
    }

    pub fn accept_scores(&mut self, batch: ScoredBatch) -> bool {
        if batch.scores.len() != batch.request.texts.len()
            || batch.scores.iter().any(|s| !s.is_finite())
        {
            return false;
        }
        let Some(expected) = self.expected.get(&batch.request.keys) else {
            return false;
        };
        let scores = self.scores.entry(batch.request.keys).or_default();
        let mut updated = false;
        for (text, score) in batch.request.texts.into_iter().zip(batch.scores) {
            if expected.contains(&text) {
                scores.insert(text, score);
                updated = true;
            }
        }
        updated
    }

    /// 这段按键上生成好的整句；还没生成过返回 `None`。
    pub fn generated(&self, keys: &str) -> Option<&[String]> {
        self.generated
            .as_ref()
            .filter(|(cached, _)| cached == keys)
            .map(|(_, texts)| texts.as_slice())
    }

    pub fn insert_generated(&mut self, keys: &str, texts: Vec<String>) {
        self.generation_expected = Some(keys.to_owned());
        self.generation_wanted = None;
        self.generated = Some((keys.to_owned(), texts));
    }

    /// 记下要给这段按键生成；已经生成过的不重复记。
    pub fn want_generation(&mut self, keys: &str) {
        if self.generated(keys).is_none() {
            self.generation_expected = Some(keys.to_owned());
            self.generation_wanted = Some(keys.to_owned());
        }
    }

    pub fn wanted_generation(&self) -> Option<&str> {
        self.generation_wanted.as_deref()
    }

    pub fn accept_generated(&mut self, keys: &str, texts: Vec<String>) -> bool {
        if self.generation_expected.as_deref() != Some(keys) {
            return false;
        }
        self.insert_generated(keys, texts);
        true
    }

    /// 取走等着送去后台生成的按键。
    pub fn take_wanted_generation(&mut self) -> Option<String> {
        self.generation_wanted.take()
    }
}

#[cfg(test)]
mod tests {
    use super::NeuralCache;

    #[test]
    fn the_entry_limit_applies_across_input_fragments() {
        let mut cache = NeuralCache::default();
        for index in 0..=super::MAX_ENTRIES {
            cache.ensure_condition("前文", &index.to_string());
            cache.insert("词", -1.0);
        }
        cache.ensure_condition("前文", "0");
        assert_eq!(cache.get("词"), None);
        assert!(cache.scores.is_empty());
    }

    #[test]
    fn comparison_reads_do_not_erase_completed_scores_for_the_displayed_keys() {
        let mut cache = NeuralCache::default();
        cache.ensure_condition("前文", "yuqi");
        cache.insert("预期", -3.0);
        cache.ensure_condition("前文", "yuq");
        assert_eq!(cache.get("预期"), None);
        cache.insert("预期", -7.0);
        cache.want("余曲");
        cache.ensure_condition("前文", "yuqi");
        assert_eq!(cache.get("预期"), Some(-3.0));
        assert!(cache.has_wanted());
        let queued = cache.take_wanted();
        assert_eq!(queued.len(), 1);
        assert_eq!(queued[0].keys, "yuq");
        cache.ensure_condition("新的前文", "yuqi");
        assert_eq!(cache.get("预期"), None);
        cache.ensure_condition("前文", "yuq");
        assert_eq!(cache.get("预期"), None);
    }
}
