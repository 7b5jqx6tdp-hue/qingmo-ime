//! 顶屏的下一键由 Core 接收一次，不递归回放，也不提交当前页上的不合格候选。

use super::{displayed, engine, input};
use crate::CandidateKind;

#[test]
fn topping_is_independent_and_receives_new_key_exactly_once() {
    let mut e = engine();
    e.set_aux_commit_rules(false, true);
    input(&mut e, "ac");
    let first = displayed(&e);
    assert!(e.commit_unique_aux().is_none());
    assert_eq!(e.commit_aux_top(&first, 'f').as_deref(), Some("开"));
    assert_eq!(e.composition().text(), "f");
    assert!(!e.in_aux());
    assert!(e.commit_aux_top(&first, 'f').is_none());
    assert_eq!(e.composition().text(), "f");
    e.push('a');
    assert_eq!(displayed(&e).text, "发");
}

#[test]
fn both_switches_cannot_submit_the_same_character_twice() {
    let mut e = engine();
    e.set_aux_commit_rules(true, true);
    input(&mut e, "ac");
    let first = displayed(&e);
    assert_eq!(e.commit_unique_aux().as_deref(), Some("开"));
    assert!(e.commit_aux_top(&first, 'f').is_none());
    e.push('f');
    assert_eq!(e.composition().text(), "f");
}

#[test]
fn commands_digits_uppercase_and_foreign_sources_cannot_top() {
    let mut e = engine();
    e.set_aux_commit_rules(false, true);
    input(&mut e, "ac");
    let first = displayed(&e);
    for next in ['1', ' ', ';', 'F', '\n'] {
        assert!(e.commit_aux_top(&first, next).is_none());
    }
    for kind in [
        CandidateKind::Cloud,
        CandidateKind::Sentence,
        CandidateKind::English,
        CandidateKind::Code,
    ] {
        let mut foreign = first.clone();
        foreign.kind = kind;
        assert!(e.commit_aux_top(&foreign, 'f').is_none());
    }
    assert_eq!(e.composition().text(), "kl");
}
