//! 真实学习器的双读撤销与落盘：不以mock旧选择表代替实际动态词条验证。

use qingjian_core::shuangpin::{MOQI_ZIRANMA_EQUIVALENCES, MOQI_ZIRANMA_FLYKEYS};
use qingjian_core::{Candidate, Engine, ShuangpinScheme};
use qingjian_dictionary::Dictionary;
use qingjian_learning::FrequencyLearner;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

fn pick(e: &Engine, text: &str) -> Candidate {
    e.query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == text)
        .unwrap()
}

#[test]
fn actual_dynamic_entries_are_retracted_in_memory_and_after_reload() {
    for (case, split, held) in [(0, false, false), (1, true, false), (2, true, true)] {
        let root = std::env::temp_dir().join(format!(
            "qingmo-equivalent-learning-{}-{case}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("user.tsv");
        std::fs::write(&path, "").unwrap();
        let learner = FrequencyLearner::from_path(&path).unwrap();
        let mut e = Engine::new(
            Dictionary::parse(
                "教\tjiao\t5000\n育\tyu\t5000\n教育\tjiao yu\t9000\n居于\tju yu\t8000\n",
            )
            .unwrap(),
        )
        .with_learner(Box::new(learner));
        let layout = ShuangpinScheme::Ziranma
            .layout()
            .clone()
            .with_flykeys(MOQI_ZIRANMA_FLYKEYS)
            .unwrap()
            .with_equivalences(MOQI_ZIRANMA_EQUIVALENCES)
            .unwrap();
        e.set_shuangpin_layout(Some(Arc::new(layout)));
        e.set_hold_selections(held);
        e.set_input("jvyv");
        if split {
            e.commit(&pick(&e, "教"));
            e.commit(&pick(&e, "育"));
        } else {
            e.commit(&pick(&e, "教育"));
        }
        assert!(e.learner().dynamic_weight("教育", "jiao yu").is_some());
        e.note_backspace();
        e.note_backspace();
        e.set_input("jvyv");
        e.commit(&pick(&e, "居于"));
        assert!(
            e.learner().dynamic_weight("教育", "jiao yu").is_none(),
            "case {case}"
        );
        if split {
            assert!(e.learner().dynamic_weight("教", "jiao").is_none());
            assert!(e.learner().dynamic_weight("育", "yu").is_none());
        }
        assert!(e.learner().dynamic_weight("居于", "ju yu").is_some());
        e.flush_learning();
        drop(e);
        let reloaded = FrequencyLearner::from_path(&path).unwrap();
        use qingjian_core::Learner;
        assert!(reloaded.dynamic_weight("教育", "jiao yu").is_none());
        assert!(reloaded.dynamic_weight("居于", "ju yu").is_some());
        drop(reloaded);
        std::fs::remove_dir_all(root).unwrap();
    }
}
