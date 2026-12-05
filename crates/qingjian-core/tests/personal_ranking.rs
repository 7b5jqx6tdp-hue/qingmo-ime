//! 所有长度共用可靠匹配保护，动态选择和旧兼容次数不重复叠加。

use qingjian_core::{Candidate, CandidateKind, DynamicEntry, Engine, Learner, ShuangpinScheme};
use qingjian_dictionary::Dictionary;

struct PreferredWord;

impl Learner for PreferredWord {
    fn record(&mut self, _: &Candidate) {}
    fn weight(&self, _: &str) -> u32 {
        10000
    }
    fn choice_weight(&self, _: &str, _: &str) -> u32 {
        10000
    }
    fn dynamic_weight(&self, text: &str, pinyin: &str) -> Option<f64> {
        if text != "实事" || pinyin != "shi shi" {
            return None;
        }
        let mut entry = DynamicEntry::seed(0, 0);
        entry.update(1, 1);
        entry.weight(2)
    }
}

#[test]
fn reliable_phrases_block_synthesis_at_every_length() {
    for (dictionary, keys, word, scheme) in [
        (
            "是\tshi\t31422712\n事实\tshi shi\t510349\n",
            "uiui",
            "事实",
            Some(ShuangpinScheme::Ziranma),
        ),
        (
            "的\tdi\t1000000\n一个\tyi ge\t1000000\n第一个\tdi yi ge\t1\n",
            "diyige",
            "第一个",
            None,
        ),
        (
            "青\tqing\t1000000\n墨\tmo\t1000000\n输入法\tshu ru fa\t1000000\n青墨输入法\tqing mo shu ru fa\t0\n",
            "qingmoshurufa",
            "青墨输入法",
            None,
        ),
    ] {
        let mut engine = Engine::new(Dictionary::parse(dictionary).unwrap());
        engine.set_shuangpin(scheme);
        engine.set_input(keys);
        let query = engine.query().unwrap();
        assert_eq!(query.candidates.items[0].text, word);
        assert_eq!(engine.has_reliable_match(), Some(true));
        assert!(
            query
                .candidates
                .items
                .iter()
                .all(|c| c.kind != CandidateKind::Sentence)
        );
    }
}

#[test]
fn confirmed_reading_has_priority_and_evidence_is_the_actual_score() {
    let mut engine =
        Engine::new(Dictionary::parse("事实\tshi shi\t510349\n实事\tshi shi\t100\n").unwrap())
            .with_learner(Box::new(PreferredWord));
    engine.set_input("shishi");
    let query = engine.query().unwrap();
    assert_eq!(query.candidates.items[0].text, "实事");
    let candidate = &query.candidates.items[0];
    let evidence = engine.word_evidence(candidate).unwrap();
    assert_eq!(
        evidence.user_weight,
        engine.learner().dynamic_weight("实事", "shi shi")
    );
    assert!(
        (evidence.score
            - (evidence.user_weight.unwrap() + evidence.context - evidence.spelling_penalty))
            .abs()
            < 1e-12
    );
    engine.learner_mut();
    assert!(
        engine.word_evidence(candidate).is_none(),
        "学习版本改变后证据失效"
    );
}

#[test]
fn full_system_match_precedes_user_completion_and_other_readings() {
    let mut engine = Engine::new(
        Dictionary::parse("实时\tshi shi\t100\n实事\tshi shi qiu shi\t1\n实事\tshi si\t1\n")
            .unwrap(),
    )
    .with_learner(Box::new(PreferredWord));
    engine.set_input("shishi");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "实时");
}
