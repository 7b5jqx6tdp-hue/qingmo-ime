//! 同一组原键的两个合法读音共存，并按实际选择消费和学习。

mod display;
mod lifecycle;
mod model;
mod retraction;
mod scorer;

use std::collections::HashMap;
use std::sync::Arc;

use super::CountingLearner;
use crate::dictionary::Dictionary;
use crate::shuangpin::{MOQI_ZIRANMA_EQUIVALENCES, MOQI_ZIRANMA_FLYKEYS};
use crate::{Candidate, Engine, ShuangpinScheme};

fn engine() -> Engine {
    let mut e = Engine::new(Dictionary::parse(
        "居\tju\t5000\n教\tjiao\t5000\n育\tyu\t5000\n居于\tju yu\t8000\n于\tyu\t5000\n教育\tjiao yu\t9000\n恰好\tqia hao\t8000\n切换\tqie huan\t9000\n我\two\t8000\n恰\tqia\t8000\n切\tqie\t8000\n角\tjiao\t8000\n",
    ).unwrap()).with_learner(Box::new(CountingLearner(HashMap::new())));
    let layout = ShuangpinScheme::Ziranma
        .layout()
        .clone()
        .with_flykeys(MOQI_ZIRANMA_FLYKEYS)
        .unwrap()
        .with_equivalences(MOQI_ZIRANMA_EQUIVALENCES)
        .unwrap();
    e.set_shuangpin_layout(Some(Arc::new(layout)));
    e
}

fn pick(e: &Engine, text: &str) -> Candidate {
    e.query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == text)
        .unwrap_or_else(|| panic!("missing {text}"))
}

#[test]
fn exact_alternatives_coexist_without_being_typos() {
    let mut e = engine();
    e.set_input("jvyv");
    let education = pick(&e, "教育");
    assert_eq!(education.syllables, ["jiao", "yu"]);
    assert_eq!(pick(&e, "居于").syllables, ["ju", "yu"]);
    {
        let snapshot = e.last_query.borrow();
        let snapshot = snapshot.as_ref().unwrap();
        assert!(snapshot.reliable_match);
        let evidence = snapshot.words.iter().find(|w| w.text == "教育").unwrap();
        assert!(evidence.exact && evidence.full_last && !evidence.corrected);
        assert_eq!(evidence.spelling_penalty, 0.0);
    }
    e.set_input("qwhr");
    assert_eq!(pick(&e, "切换").syllables, ["qie", "huan"]);
    e.set_input("qwhk");
    assert_eq!(pick(&e, "恰好").syllables, ["qia", "hao"]);
}

#[test]
fn selected_reading_consumes_two_keys_and_learns_its_own_pinyin() {
    let mut e = engine();
    e.set_input("jvyv");
    assert_eq!(e.commit(&pick(&e, "教育")), "教育");
    assert!(e.composition().is_empty());
    assert_eq!(e.learner().choice_weight("jiaoyu", "教育"), 1);
    assert_eq!(e.learner().choice_weight("juyu", "教育"), 0);
    assert!(e.learner().dynamic_weight("教育", "jiao yu").is_some());
    e.set_input("jvyv");
    assert_eq!(e.commit(&pick(&e, "教")), "教");
    assert_eq!(e.composition().text(), "yv");
    assert_eq!(e.learner().choice_weight("jiao", "教"), 1);
    assert_eq!(e.commit(&pick(&e, "育")), "育");
    assert_eq!(e.learner().choice_weight("jiaoyu", "教育"), 2);
    assert_eq!(e.learner().choice_weight("juyu", "教育"), 0);
}

#[test]
fn original_keys_stay_editable_and_raw_commit_does_not_expand() {
    let mut e = engine();
    e.set_shuangpin_raw_preedit(true);
    e.set_input("qw'jv");
    assert_eq!(e.shuangpin_key_preedit().unwrap().0, "qw'jv");
    e.backspace();
    assert_eq!(e.composition().text(), "qw'j");
    e.push('v');
    assert_eq!(e.take_raw(), "qw'jv");
    e.set_input("jv");
    assert_eq!(
        e.completed_flykey().unwrap().pinyin,
        "ju／jiao",
        "不能提前宣称只采用jiao"
    );
}
