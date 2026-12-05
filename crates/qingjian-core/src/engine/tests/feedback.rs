//! 成功反馈只依据实际解码单元，不按字符串末两位猜测。

use std::sync::Arc;

use crate::shuangpin::MOQI_ZIRANMA_FLYKEYS;
use crate::{Engine, FlykeyFeedback, ShuangpinScheme, chord::Stroke, dictionary::Dictionary};

mod builtin;

fn engine() -> Engine {
    let mut engine = Engine::new(Dictionary::default());
    let layout = ShuangpinScheme::Ziranma
        .layout()
        .clone()
        .with_flykeys(MOQI_ZIRANMA_FLYKEYS)
        .unwrap();
    engine.set_shuangpin_layout(Some(Arc::new(layout)));
    engine
}

#[test]
fn reports_only_newly_completed_aliases_and_keeps_raw_keys() {
    let mut engine = engine();
    assert_eq!(engine.push_with_feedback('y'), None);
    assert_eq!(
        engine.push_with_feedback('q'),
        Some(FlykeyFeedback {
            keys: "yq".into(),
            pinyin: "yan".into()
        })
    );
    assert_eq!(engine.composition().text(), "yq");
    assert_eq!(engine.push_with_feedback('g'), None);
    assert_eq!(engine.push_with_feedback('n').unwrap().pinyin, "gao");
    assert_eq!(engine.push_with_feedback('\''), None);
    assert_eq!(engine.push_with_feedback('y'), None);
    assert_eq!(engine.push_with_feedback('j'), None);
    engine.set_input("qy");
    assert_eq!(engine.push_with_feedback('q'), None, "yq 跨过音节边界");
    engine.set_input("ni'y");
    assert_eq!(engine.push_with_feedback('q').unwrap().keys, "yq");
}

#[test]
fn editor_modes_and_disabled_layout_do_not_generate_feedback() {
    let mut engine = engine();
    engine.set_input("yq");
    engine.backspace();
    assert_eq!(engine.completed_flykey(), None);
    engine.set_input("yn");
    engine.move_cursor_left();
    assert_eq!(engine.push_with_feedback('q'), None);
    engine.clear();
    engine.set_english_mode(true);
    engine.push_with_feedback('y');
    assert_eq!(engine.push_with_feedback('q'), None);
    engine.set_english_mode(false);
    engine.set_input("yq");
    engine.set_aux_enabled(true);
    engine.enter_aux();
    assert_eq!(engine.completed_flykey(), None);
    engine.clear();
    engine.set_input("foo-y");
    assert_eq!(engine.push_with_feedback('q'), None);
    engine.clear();
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine.push_with_feedback('y');
    assert_eq!(engine.push_with_feedback('q'), None);
}

#[test]
fn chord_feedback_uses_the_same_decoder_after_successful_mapping() {
    let mut engine = engine();
    assert!(engine.push_chord(&Stroke { raw: "atjp".into() }));
    assert_eq!(engine.completed_flykey().unwrap().keys, "yq");
    assert_eq!(engine.completed_flykey().unwrap().pinyin, "yan");
    engine.clear();
    assert!(engine.push_chord(&Stroke { raw: "ji".into() }));
    assert_eq!(engine.completed_flykey(), None);
}
