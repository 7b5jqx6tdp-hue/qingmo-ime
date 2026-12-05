//! 中间没有查询的编辑与会话往返，也不能继承旧输入的在途标识。

use super::{
    groups::{paths, settle_one},
    keys::KeyedScorer,
};
use crate::{Engine, EngineSession, ShuangpinScheme};
use std::sync::{Arc, Mutex};

fn engine() -> Engine {
    super::engine().with_async_sentence_scorer(
        Box::new(KeyedScorer(Arc::new(Mutex::new(Vec::new())))),
        None,
        None,
        None,
    )
}

fn start(engine: &mut Engine) -> u64 {
    engine.set_input("kaifa");
    engine.query().unwrap();
    engine.rescore_paths(&mut paths(), "kaifa");
    assert!(engine.request_rescoring());
    engine.neural_cache.borrow().request_id().unwrap()
}

#[test]
fn edits_that_return_to_same_text_without_query_cancel_the_old_round() {
    let mut engine = engine();
    let before = start(&mut engine);
    engine.push('x');
    engine.backspace();
    engine.query().unwrap();
    engine.rescore_paths(&mut paths(), "kaifa");
    assert!(engine.request_rescoring());
    assert_ne!(engine.neural_cache.borrow().request_id(), Some(before));
    settle_one(&mut engine);
}

#[test]
fn session_round_trip_without_query_starts_a_new_request() {
    let mut engine = engine();
    let before = start(&mut engine);
    let mut session = EngineSession::default();
    engine.swap_session(&mut session);
    engine.swap_session(&mut session);
    engine.query().unwrap();
    engine.rescore_paths(&mut paths(), "kaifa");
    assert!(engine.request_rescoring());
    assert_ne!(engine.neural_cache.borrow().request_id(), Some(before));
    settle_one(&mut engine);
}

#[test]
fn interpretation_mode_round_trips_do_not_inherit_old_requests() {
    for mode in 0..4 {
        let mut engine = engine();
        let before = start(&mut engine);
        match mode {
            0 => {
                engine.set_english_mode(true);
                engine.set_english_mode(false);
            }
            1 => {
                engine.set_shuangpin(Some(ShuangpinScheme::Xiaohe));
                engine.set_shuangpin(None);
            }
            2 => {
                engine.set_zhuyin_mode(true);
                engine.set_zhuyin_mode(false);
            }
            _ => {
                engine.set_phonetic(false);
                engine.set_phonetic(true);
            }
        }
        engine.query().unwrap();
        engine.rescore_paths(&mut paths(), "kaifa");
        assert!(engine.request_rescoring(), "mode {mode}");
        assert_ne!(engine.neural_cache.borrow().request_id(), Some(before));
        settle_one(&mut engine);
    }
}
