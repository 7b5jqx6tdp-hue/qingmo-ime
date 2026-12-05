//! 原样拼音换音节边界后确认，不能训练成两次误敲。

use qingjian_core::Engine;
use qingjian_dictionary::Dictionary;
use qingjian_learning::FrequencyLearner;

#[test]
fn a_legitimate_boundary_change_does_not_learn_a_typo_pair() {
    let dictionary = Dictionary::parse(
        "的\tde\t100000\n内容\tnei rong\t100000\n扽\tden\t100\n欸\tei\t100\n容\trong\t100\n",
    )
    .unwrap();
    let mut engine = Engine::new(dictionary).with_learner(Box::new(FrequencyLearner::default()));
    engine.set_input("deneirong");
    let candidate = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(candidate.text, "的内容");
    assert_eq!(engine.commit(&candidate), "的内容");
    assert!(engine.composition().is_empty());
    assert_eq!(engine.learner().typo_count("den", "de"), 0);
    assert_eq!(engine.learner().typo_count("ei", "nei"), 0);
    assert!(
        engine
            .learner()
            .dynamic_weight("的内容", "de nei rong")
            .is_some()
    );
}
