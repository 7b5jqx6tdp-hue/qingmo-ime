//! 音形完整单字的自动提交与下一键接收，保持普通确认入口和学习语义。

mod asynchronous;
mod automatic;
mod gate;
mod lifecycle;
mod topping;

use crate::{AuxMatchMode, Candidate, Engine, ShuangpinScheme};
use qingjian_dictionary::{AuxCodeTable, Dictionary};
use std::sync::Arc;

fn engine() -> Engine {
    let mut e =
        Engine::new(Dictionary::parse("开\tkai\t1000\n凯\tkai\t500\n发\tfa\t100\n").unwrap())
            .with_aux_codes(vec![Arc::new(
                AuxCodeTable::parse("开\tac\n凯\tjj\n发\tnv\n").unwrap(),
            )]);
    e.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    e.set_aux_enabled(true);
    e
}

fn input(e: &mut Engine, code: &str) {
    e.clear();
    e.set_input("kl");
    e.enter_aux();
    for key in code.chars() {
        e.push_aux_code(key);
    }
}

fn displayed(e: &Engine) -> Candidate {
    e.query().unwrap().candidates.items[0].clone()
}

const MODES: [AuxMatchMode; 3] = [
    AuxMatchMode::Word,
    AuxMatchMode::AnyChar,
    AuxMatchMode::Difference,
];
