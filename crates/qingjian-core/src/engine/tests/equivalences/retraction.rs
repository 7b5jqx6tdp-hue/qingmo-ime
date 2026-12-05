//! 同码换读音仍是一次换选；新应用中的相同字母不撤销旧应用的学习。

use super::{engine, pick};

#[test]
fn erasing_a_choice_and_selecting_the_other_reading_retracts_the_wrong_choice() {
    for (old, old_key, new, new_key) in [
        ("教育", "jiaoyu", "居于", "juyu"),
        ("居于", "juyu", "教育", "jiaoyu"),
    ] {
        let mut e = engine();
        e.set_input("jvyv");
        assert_eq!(e.commit(&pick(&e, old)), old);
        assert_eq!(e.learner().choice_weight(old_key, old), 1);
        e.note_backspace();
        e.note_backspace();
        e.set_input("jvyv");
        assert_eq!(e.commit(&pick(&e, new)), new);
        assert_eq!(e.learner().choice_weight(old_key, old), 0, "{old} -> {new}");
        assert_eq!(e.learner().choice_weight(new_key, new), 1);
    }
}

#[test]
fn another_application_does_not_retract_a_different_reading_from_the_same_keys() {
    let mut e = engine();
    e.set_application(Some("qa.first".into()));
    e.set_input("jvyv");
    e.commit(&pick(&e, "教育"));
    e.note_backspace();
    e.note_backspace();
    e.set_application(Some("qa.second".into()));
    e.set_input("jvyv");
    e.commit(&pick(&e, "居于"));
    assert_eq!(e.learner().choice_weight("jiaoyu", "教育"), 1);
}

#[test]
fn replacing_a_split_phrase_retracts_all_of_its_selected_segments() {
    for held in [false, true] {
        let mut e = engine();
        e.set_hold_selections(held);
        e.set_input("jvyv");
        e.commit(&pick(&e, "教"));
        e.commit(&pick(&e, "育"));
        assert_eq!(e.learner().choice_weight("jiaoyu", "教育"), 1);
        e.note_backspace();
        e.note_backspace();
        let before = format!("{held}: {:?}", e.recent_commits);
        e.set_input("jvyv");
        e.commit(&pick(&e, "居于"));
        assert_eq!(e.learner().choice_weight("jiaoyu", "教育"), 0, "{before}");
        assert_eq!(e.learner().choice_weight("jiao", "教"), 0, "{before}");
        assert_eq!(e.learner().choice_weight("yu", "育"), 0, "{before}");
    }
}

#[test]
fn removed_group_end_does_not_turn_a_later_choice_into_an_old_group_member() {
    let mut e = engine();
    e.set_input("jvyv");
    e.commit(&pick(&e, "教"));
    e.commit(&pick(&e, "育"));
    e.note_backspace();
    e.set_input("yv");
    e.commit(&pick(&e, "于"));
    assert_eq!(e.learner().choice_weight("jiaoyu", "教育"), 0);
    e.note_backspace();
    e.note_backspace();
    e.set_input("jvyv");
    e.commit(&pick(&e, "居于"));
    assert_eq!(e.learner().choice_weight("yu", "于"), 1);
}
