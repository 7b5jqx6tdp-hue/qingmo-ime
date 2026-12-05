//! 本地词图整句的辅码筛选；样例整句不在词库中，由已有词组合而成。

mod filtering;
mod generator;
mod lifecycle;
mod sources;

use crate::engine::tests::CountingLearner;
use crate::{AuxMatchMode, Candidate, Engine, ShuangpinScheme};
use qingjian_dictionary::{AuxCodeTable, Dictionary};
use std::collections::HashMap;
use std::sync::Arc;

const KEYS: &str = "woxdqugsyr";

fn fixture(mode: AuxMatchMode) -> Engine {
    let dictionary = Dictionary::parse("我\two\t9000\n想\txiang\t9000\n去\tqu\t9000\n公园\tgong yuan\t8000\n工原\tgong yuan\t7900\n").unwrap();
    // 前三字使用独立测试码；公/园与工/原用于区分同音整句。
    let table =
        AuxCodeTable::parse("我\two\n想\txi\n去\tqu\n公\tbs\n园\tky\n工\taa\n原\tix\n").unwrap();
    let mut engine = Engine::new(dictionary)
        .with_aux_codes(vec![Arc::new(table)])
        .with_learner(Box::new(CountingLearner(HashMap::new())));
    engine.set_aux_enabled(true);
    engine.set_aux_show(true);
    engine.set_aux_match_mode(mode);
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine.set_input(KEYS);
    engine
}

fn candidates(engine: &Engine) -> Vec<Candidate> {
    engine.query().unwrap().candidates.items
}

fn filter(engine: &mut Engine, code: &str) -> Vec<Candidate> {
    engine.clear_aux();
    assert!(engine.aux_trigger(';'));
    engine.enter_aux();
    for key in code.chars() {
        assert!(engine.push_aux_code(key));
    }
    candidates(engine)
}
