//! 主词库切换清除旧候选缓存，同时保留输入与个人词频。

use super::*;

#[test]
fn replacing_dictionary_preserves_learning_and_requeries_the_same_input() {
    let mut engine = Engine::new(Dictionary::parse("星港\txing gang\t100\n").unwrap())
        .with_learner(Box::new(CountingLearner(HashMap::new())));
    engine.set_input("xinggang");
    let candidate = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(candidate.text, "星港");
    engine.commit(&candidate);
    engine.set_input("xinggang");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "星港");

    engine.set_dictionary(Dictionary::parse("新港\txing gang\t100\n").unwrap());
    let query = engine.query().unwrap();
    assert_eq!(query.candidates.items[0].text, "新港");
    assert!(
        query
            .candidates
            .items
            .iter()
            .all(|item| item.text != "星港")
    );
    assert_eq!(engine.learner().weight("星港"), 1);
    engine.set_dictionary(Dictionary::default());
    assert!(
        engine
            .query()
            .unwrap()
            .candidates
            .items
            .iter()
            .all(|item| item.text != "新港")
    );
}
