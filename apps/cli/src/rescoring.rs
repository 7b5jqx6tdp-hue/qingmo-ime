//! 异步重打分在 CLI 里的等法：壳是停顿后请求、定时器轮询，这里没有停顿，查询完直接请求并阻塞等结果，再查一次。

use std::time::{Duration, Instant};

use qingjian_core::Engine;

/// 有整句路径还没拿到神经分就请求并等到分回来；返回是否等到了（等到了调用方该重新查询）。
pub fn settle(engine: &mut Engine) -> bool {
    let started = Instant::now();
    let mut updated = false;
    // 新分数可能使纠错/切分分支发现另一批待评分路径，须在同一总时限内收敛。
    while (engine.rescoring_pending() || engine.rescoring_inflight())
        && (engine.request_rescoring() || engine.rescoring_inflight())
    {
        while !engine.poll_rescoring() {
            if started.elapsed() > engine.max_rescore_delay() {
                tracing::warn!("等重打分超时");
                return updated;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        updated = true;
        if engine.prepare_rescoring().is_err() || started.elapsed() > engine.max_rescore_delay() {
            break;
        }
    }
    updated
}

#[cfg(test)]
mod tests {
    use super::settle;
    use qingjian_core::{Engine, sentence::SentenceScorer};
    use qingjian_dictionary::Dictionary;
    use std::time::{Duration, Instant};

    struct Opinion(bool);

    impl SentenceScorer for Opinion {
        fn score(&self, _: &str, _: &str, texts: &[&str]) -> Vec<f64> {
            if !self.0 {
                return Vec::new();
            }
            texts
                .iter()
                .map(|text| if *text == "窝去" { -1.0 } else { -100.0 })
                .collect()
        }
    }

    fn engine(valid: bool) -> Engine {
        let mut engine = Engine::new(
            Dictionary::parse("我\two\t1000000\n窝\two\t500000\n去\tqu\t1000000\n趣\tqu\t100\n")
                .unwrap(),
        )
        .with_async_sentence_scorer(Box::new(Opinion(valid)), Some(1.0), None, None);
        engine.configure_neural(1.0, false, Duration::from_millis(50));
        engine.set_input("woqu");
        engine
    }

    #[test]
    fn settling_preserves_the_visible_evidence_until_the_caller_requeries() {
        let mut engine = engine(true);
        let old = engine.query().unwrap().candidates.items[0].clone();
        let evidence = engine.sentence_evidence(&old).unwrap();
        assert!(settle(&mut engine));
        assert_eq!(engine.sentence_evidence(&old), Some(evidence));
        assert_eq!(engine.query().unwrap().candidates.items[0].text, "窝去");
        assert!(!engine.rescoring_pending());
        assert!(!settle(&mut engine));
    }

    #[test]
    fn an_unusable_model_stops_at_the_total_deadline_and_keeps_the_original_choice() {
        let mut engine = engine(false);
        let old = engine.query().unwrap().candidates.items[0].clone();
        let start = Instant::now();
        assert!(!settle(&mut engine));
        assert!(start.elapsed() < Duration::from_secs(2));
        assert_eq!(engine.query().unwrap().candidates.items[0].text, old.text);
    }
}
