//! 辅码筛选不能因为本地词图没有答案而调用模型另造句子。

use super::{candidates, fixture};
use crate::sentence::SentenceScorer;
use crate::{AuxMatchMode, CandidateKind};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

struct Generator(Arc<AtomicUsize>);

impl SentenceScorer for Generator {
    fn score(&self, _context: &str, _keys: &str, texts: &[&str]) -> Vec<f64> {
        vec![0.0; texts.len()]
    }

    fn generate(&self, _keys: &str, _beam: usize, _max_chars: usize) -> Vec<String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        vec!["模型生成的句子".into()]
    }
}

#[test]
fn filtering_never_invokes_direct_model_generation() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut engine = fixture(AuxMatchMode::AnyChar).with_sentence_scorer(
        Box::new(Generator(calls.clone())),
        None,
        None,
        None,
    );
    engine.set_shuangpin(None);
    engine.set_input("woxiangyongvscode");
    assert!(
        candidates(&engine)
            .iter()
            .any(|c| c.kind == CandidateKind::Generated)
    );
    let before = calls.load(Ordering::SeqCst);
    assert!(before > 0);
    // 直接设置用于覆盖不完整输入的防御路径；正常 UI 只允许完整拼音进入辅码。
    engine.enter_aux();
    engine.push_aux_code('b');
    assert!(
        candidates(&engine)
            .iter()
            .all(|c| c.kind != CandidateKind::Generated)
    );
    assert_eq!(calls.load(Ordering::SeqCst), before);
}
