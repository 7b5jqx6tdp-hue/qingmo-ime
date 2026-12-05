//! 同输入的新轮次、删改重打和会话切换不能复用旧的自动提交凭据。

use super::{displayed, engine, input};
use crate::{EngineSession, FuzzyRules, ShuangpinScheme};
use qingjian_dictionary::AuxCodeTable;
use std::sync::Arc;

#[test]
fn retyped_aux_code_needs_a_new_display_even_when_the_text_is_identical() {
    let mut e = engine();
    e.set_aux_commit_rules(false, true);
    input(&mut e, "ac");
    let first = displayed(&e);
    e.backspace();
    e.push_aux_code('c');
    assert!(e.commit_aux_top(&first, 'f').is_none());
    let fresh = displayed(&e);
    assert_eq!(e.commit_aux_top(&fresh, 'f').as_deref(), Some("开"));
}

#[test]
fn same_input_new_round_scheme_and_session_changes_invalidate_old_receipts() {
    let mut e = engine();
    e.set_aux_commit_rules(false, true);
    input(&mut e, "ac");
    let first = displayed(&e);
    input(&mut e, "ac");
    assert!(e.commit_aux_top(&first, 'f').is_none());
    let first = displayed(&e);
    let mut session = EngineSession::default();
    e.swap_session(&mut session);
    e.swap_session(&mut session);
    assert!(e.commit_aux_top(&first, 'f').is_none());
    let first = displayed(&e);
    e.set_shuangpin(Some(ShuangpinScheme::Microsoft));
    assert!(e.commit_aux_top(&first, 'f').is_none());
}

#[test]
fn multi_syllables_partial_input_fuzzy_and_positioned_constraints_remain_manual() {
    let mut e = engine();
    e.set_aux_commit_rules(true, true);
    for raw in ["k", "klfa", "kl'", "'kl"] {
        e.clear();
        e.set_input(raw);
        e.enter_aux();
        e.push_aux_code('a');
        e.push_aux_code('c');
        assert!(e.commit_unique_aux().is_none(), "{raw}");
    }
    input(&mut e, "ac");
    e.set_fuzzy(FuzzyRules::ALL);
    assert!(e.commit_unique_aux().is_none());
    e.set_fuzzy(FuzzyRules::default());
    e.set_positioned_aux(true);
    e.apply_positioned_aux_at(1, "ac").unwrap();
    assert!(e.commit_unique_aux().is_none());
    assert_eq!(e.composition().text(), "kl");
}

#[test]
fn changing_table_cannot_reuse_the_previous_visible_candidate() {
    let mut e = engine();
    e.set_aux_commit_rules(false, true);
    input(&mut e, "ac");
    let first = displayed(&e);
    e.set_aux_codes(vec![Arc::new(AuxCodeTable::parse("凯\tac\n").unwrap())]);
    e.enter_aux();
    e.push_aux_code('a');
    e.push_aux_code('c');
    assert!(e.commit_aux_top(&first, 'f').is_none());
    assert_eq!(displayed(&e).text, "凯");
}

#[test]
fn fixed_phrases_and_ambiguous_units_remain_manual() {
    let mut e = engine();
    e.set_aux_commit_rules(true, false);
    e.set_custom_phrases(vec![crate::CustomPhrase {
        code: "kl".into(),
        text: "个人短语".into(),
        position: 1,
        enabled: true,
    }])
    .unwrap();
    input(&mut e, "ac");
    assert!(e.commit_unique_aux().is_none());
    e.set_custom_phrases(Vec::new()).unwrap();
    let layout = ShuangpinScheme::Ziranma
        .layout()
        .clone()
        .with_flykeys(crate::shuangpin::MOQI_ZIRANMA_FLYKEYS)
        .unwrap()
        .with_equivalences(crate::shuangpin::MOQI_ZIRANMA_EQUIVALENCES)
        .unwrap();
    e.set_shuangpin_layout(Some(Arc::new(layout)));
    e.set_dictionary(
        qingjian_dictionary::Dictionary::parse("居\tju\t100\n教\tjiao\t100\n").unwrap(),
    );
    e.set_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("居\tac\n教\tjj\n").unwrap(),
    )]);
    e.set_input("jv");
    e.enter_aux();
    e.push_aux_code('a');
    e.push_aux_code('c');
    assert_eq!(displayed(&e).text, "居");
    assert!(e.commit_unique_aux().is_none());
}

#[test]
fn committed_single_character_cancels_the_previous_cloud_round() {
    use crate::Prediction;
    use crate::engine::tests::EchoPredictor;
    let mut e = engine().with_predictor(Box::new(EchoPredictor {
        submitted: std::rc::Rc::default(),
        replies: vec![Prediction {
            sequence: 1,
            words: Vec::new(),
            sentence: Some("开会".into()),
        }],
        sentence: true,
    }));
    e.set_aux_commit_rules(true, false);
    e.set_input("kl");
    assert!(e.request_prediction(None, &[]).is_some());
    e.enter_aux();
    e.push_aux_code('a');
    e.push_aux_code('c');
    assert_eq!(e.commit_unique_aux().as_deref(), Some("开"));
    e.set_input("kl");
    assert!(e.poll_prediction().is_none());
    e.query().unwrap();
    assert_eq!(e.composition().text(), "kl");
}
