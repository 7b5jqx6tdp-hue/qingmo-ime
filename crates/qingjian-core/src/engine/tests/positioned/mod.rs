//! 句中定位辅码回归：新召回、锚点生命周期与事务边界。
mod async_model;
mod combinations;
mod display;
mod input;
mod lifecycle;
mod query;
mod scorer;

use super::{Arc, AuxCodeLookup, Engine, Scheme};
use qingjian_dictionary::{AuxCodeTable, Dictionary};

fn engine() -> Engine {
    let dictionary = Dictionary::parse("开\tkai\t10000\n发\tfa\t1000\n法\tfa\t100\n发展\tfa zhan\t6000\n展\tzhan\t2000\n站\tzhan\t1000\n开发\tkai fa\t9000\n开发站\tkai fa zhan\t5000\n").unwrap();
    let codes: Arc<dyn AuxCodeLookup> = Arc::new(
        AuxCodeTable::from_pairs([
            ("开".into(), "ac".into()),
            ("发".into(), "nv".into()),
            ("法".into(), "ds".into()),
            ("展".into(), "uc".into()),
            ("站".into(), "ly".into()),
        ])
        .unwrap(),
    );
    let mut engine = Engine::new(dictionary).with_aux_codes(vec![codes]);
    engine.set_shuangpin(Some(Scheme::Ziranma));
    engine.set_aux_enabled(true);
    engine.set_positioned_aux(true);
    engine.set_input("klfavj");
    engine
}

fn texts(engine: &Engine) -> Vec<String> {
    engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .map(|c| c.text)
        .collect()
}

fn menu(engine: &mut Engine) {
    assert!(engine.aux_trigger(';'));
    engine.enter_aux();
    assert!(engine.positioned_aux_text(';'));
}
