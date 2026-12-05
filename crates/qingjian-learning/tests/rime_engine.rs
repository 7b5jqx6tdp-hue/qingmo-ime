//! Engine 到持久化学习器的真实调用链：组句路径、确认、撤销和只读模式。

use qingjian_core::{CandidateKind, Engine, EntryUpdate};
use qingjian_dictionary::Dictionary;
use qingjian_learning::FrequencyLearner;

fn make_engine() -> Engine {
    Engine::new(Dictionary::parse("事实\tshi shi\t510349\n实事\tshi shi\t100\n是\tshi\t31422712\n我\two\t10000\n想\txiang\t9000\n游戏\tyou xi\t8000\n设计\tshe ji\t7000\n青\tqing\t10000\n墨\tmo\t10000\n").unwrap())
        .with_learner(Box::new(FrequencyLearner::default()))
}

fn pick(engine: &mut Engine, input: &str, text: &str) {
    engine.set_input(input);
    let candidate = engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == text)
        .unwrap();
    engine.commit(&candidate);
}

#[test]
fn explicit_selection_promotes_then_retraction_restores_dynamic_state() {
    let mut engine = make_engine();
    pick(&mut engine, "shishi", "实事");
    assert!(engine.learner().dynamic_weight("实事", "shi shi").is_some());
    engine.set_input("shishi");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "实事");
    engine.note_backspace();
    engine.note_backspace();
    pick(&mut engine, "shishi", "事实");
    assert!(engine.learner().dynamic_weight("实事", "shi shi").is_none());
    assert!(engine.learner().dynamic_weight("事实", "shi shi").is_some());
}

#[test]
fn sentence_uses_saved_path_and_plain_characters_get_no_component_confirmations() {
    let mut engine = make_engine();
    engine.set_input("woxiang");
    let candidate = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(candidate.kind, CandidateKind::Sentence);
    assert_eq!(candidate.text, "我想");
    engine.commit(&candidate);
    assert!(
        engine
            .learner()
            .dynamic_weight("我想", "wo xiang")
            .is_some()
    );
    assert!(engine.learner().dynamic_weight("我", "wo").is_none());
    assert!(engine.learner().dynamic_weight("想", "xiang").is_none());
    engine.set_input("youxisheji");
    let candidate = engine.query().unwrap().candidates.items[0].clone();
    assert_eq!(candidate.kind, CandidateKind::Sentence);
    engine.commit(&candidate);
    assert!(
        engine
            .learner()
            .dynamic_weight("游戏设计", "you xi she ji")
            .is_some()
    );
    let full = engine
        .learner()
        .dynamic_weight("游戏设计", "you xi she ji")
        .unwrap();
    assert!(engine.learner().dynamic_weight("游戏", "you xi").unwrap() < full);
}

#[test]
fn stale_sentence_does_not_trigger_a_second_search_or_learn_guessed_words() {
    let mut engine = make_engine();
    engine.set_input("woxiang");
    let candidate = engine.query().unwrap().candidates.items[0].clone();
    engine.learner_mut();
    engine.commit(&candidate);
    assert!(
        engine
            .learner()
            .dynamic_weight("我想", "wo xiang")
            .is_none()
    );
}

#[test]
fn private_and_disabled_preserve_reads_without_writes() {
    for private in [true, false] {
        let mut engine = make_engine();
        let before = engine.learner_mut().record_phonetic(&[EntryUpdate {
            text: "实事".into(),
            pinyin: "shi shi".into(),
            commits: 1,
            new_word: false,
        }]);
        assert!(before.is_some());
        let weight = engine.learner().dynamic_weight("实事", "shi shi");
        if private {
            engine.set_private(true);
        } else {
            engine.set_learning(false);
        }
        pick(&mut engine, "shishi", "事实");
        assert_eq!(engine.learner().dynamic_weight("实事", "shi shi"), weight);
        assert!(engine.learner().dynamic_weight("事实", "shi shi").is_none());
    }
}

#[test]
fn split_buffer_forms_word_immediately_but_independent_buffers_do_not() {
    let mut engine = make_engine();
    pick(&mut engine, "qingmo", "青");
    let candidate = engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "墨")
        .unwrap();
    engine.commit(&candidate);
    assert!(engine.learner().dynamic_weight("青墨", "qing mo").is_some());
    let mut engine = make_engine();
    for _ in 0..5 {
        pick(&mut engine, "qing", "青");
        pick(&mut engine, "mo", "墨");
    }
    assert!(engine.learner().dynamic_weight("青墨", "qing mo").is_none());
}

#[test]
fn committing_an_alternate_sentence_uses_its_own_path() {
    let dict = Dictionary::parse("我\two\t10000\n想\txiang\t9000\n游戏\tyou xi\t8000\n设计\tshe ji\t7000\n涉及\tshe ji\t6000\n").unwrap();
    let mut engine = Engine::new(dict).with_learner(Box::new(FrequencyLearner::default()));
    engine.set_input("woxiangyouxisheji");
    let query = engine.query().unwrap();
    let candidate = query
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "我想游戏涉及")
        .unwrap();
    assert_eq!(candidate.kind, CandidateKind::Sentence);
    let evidence = engine.sentence_evidence(&candidate).unwrap();
    assert!(evidence.score.is_finite());
    assert_eq!(evidence.words.last().unwrap().text, "涉及");
    engine.commit(&candidate);
    assert!(engine.learner().dynamic_weight("涉及", "she ji").is_some());
    assert!(engine.learner().dynamic_weight("设计", "she ji").is_none());
}
