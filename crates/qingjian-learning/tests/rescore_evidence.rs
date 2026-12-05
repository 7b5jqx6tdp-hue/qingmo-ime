//! 重排意见到达但界面因导航冻结时，原候选的确认和学习仍须读取原快照。

use qingjian_core::sentence::SentenceScorer;
use qingjian_core::{CandidateKind, Engine};
use qingjian_dictionary::Dictionary;
use qingjian_learning::FrequencyLearner;
use std::time::{Duration, Instant};

struct Opinion(&'static str);

impl SentenceScorer for Opinion {
    fn score(&self, _: &str, _: &str, texts: &[&str]) -> Vec<f64> {
        texts
            .iter()
            .map(|text| if *text == self.0 { -1.0 } else { -20.0 })
            .collect()
    }
}

fn make_engine() -> Engine {
    Engine::new(Dictionary::parse("我\two\t1000000\n窝\two\t100000\n去\tqu\t1000000\n趣\tqu\t1000\n事实\tshi shi\t500000\n实事\tshi shi\t100\n").unwrap()).with_learner(Box::new(FrequencyLearner::default()))
}

#[test]
fn an_arrived_rescore_keeps_the_displayed_sentence_commit_evidence() {
    let mut engine =
        make_engine().with_async_sentence_scorer(Box::new(Opinion("窝去")), None, None, None);
    engine.configure_neural(0.5, false, Duration::from_secs(2));
    engine.set_input("woqu");
    let candidate = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(candidate.kind, CandidateKind::Sentence);
    let before = engine.sentence_evidence(&candidate).unwrap();
    engine.prepare_rescoring().unwrap();
    assert_eq!(engine.sentence_evidence(&candidate), Some(before.clone()));
    assert!(engine.request_rescoring());
    let start = Instant::now();
    while !engine.poll_rescoring() {
        assert!(start.elapsed() < Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(1));
    }
    // 平台在用户已移动高亮后不重查、不重画；确认仍用之前可见的那一项。
    assert_eq!(engine.sentence_evidence(&candidate), Some(before));
    assert_eq!(engine.commit(&candidate), candidate.text);
    assert!(
        engine
            .learner()
            .dynamic_weight(&candidate.text, "wo qu")
            .is_some()
    );
}

#[test]
fn model_attachment_and_controls_keep_word_evidence_until_the_real_data_changes() {
    let mut engine = make_engine();
    engine.set_input("shishi");
    let candidate = engine.query().unwrap().candidates.items[0].clone();
    let before = engine.word_evidence(&candidate).unwrap();
    engine.set_async_sentence_scorer(Some(Box::new(Opinion("窝去"))));
    assert_eq!(engine.word_evidence(&candidate), Some(before.clone()));
    engine.prepare_rescoring().unwrap();
    assert_eq!(engine.word_evidence(&candidate), Some(before.clone()));
    engine.configure_neural(0.75, false, Duration::from_millis(500));
    engine.set_neural_weight(0.5);
    engine.set_rescoring_context(Some("已经显示的词由用户自己决定".into()));
    assert_eq!(engine.word_evidence(&candidate), Some(before.clone()));
    engine.set_async_sentence_scorer(None);
    assert_eq!(engine.word_evidence(&candidate), Some(before));
    engine.learner_mut();
    assert!(engine.word_evidence(&candidate).is_none());
}

#[test]
fn replacing_a_synchronous_model_does_not_reuse_the_previous_models_scores() {
    let mut engine =
        make_engine().with_sentence_scorer(Box::new(Opinion("窝去")), Some(1.0), None, None);
    engine.set_input("woqu");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "窝去");
    engine = engine.with_sentence_scorer(Box::new(Opinion("我去")), Some(1.0), None, None);
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "我去");
}

#[test]
fn displayed_model_scores_are_frozen_and_do_not_export_the_application_context() {
    let context = "不会导出到候选诊断的应用前文";
    let mut engine =
        make_engine().with_sentence_scorer(Box::new(Opinion("我去")), Some(0.5), None, None);
    engine.set_rescoring_context(Some(context.into()));
    engine.set_input("woqu");
    let candidate = engine.query().unwrap().candidates.items[0].clone();
    let before = engine.sentence_evidence(&candidate).unwrap();
    let score = before.rescore.as_ref().unwrap();
    assert_eq!(score.context_chars, context.chars().count());
    assert_eq!(score.weight, 0.5);
    assert!(!serde_json::to_string(&before).unwrap().contains(context));
    engine.set_neural_weight(0.75);
    engine.set_rescoring_context(Some("新的模型前文".into()));
    assert_eq!(engine.sentence_evidence(&candidate), Some(before));
}
