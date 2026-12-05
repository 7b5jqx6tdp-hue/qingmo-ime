//! 同一引擎反复热切换：实际读法、初始反馈、确认反馈和原始按键一起改变。

use qingjian_core::{Engine, dictionary::Dictionary};
use qingjian_platform::{Config, SchemeSlot};

#[test]
fn switching_off_removes_both_alternative_readings_and_resolved_feedback() {
    let mut config: Config =
        toml::from_str("[general]\nscheme='ziranma'\nmoqi_flykeys=true\n").unwrap();
    let mut slot = SchemeSlot::default();
    let mut engine = Engine::new(Dictionary::parse("居\tju\t1000\n教\tjiao\t1000\n").unwrap());
    engine.set_input("jv");
    for enabled in [true, false, true, false] {
        config.general.moqi_ambiguous_flykeys = enabled;
        slot.apply(&mut engine, &config, None, None);
        assert_eq!(engine.composition().text(), "jv");
        assert_eq!(engine.shuangpin().unwrap().has_equivalences(), enabled);
        assert_eq!(
            engine.completed_flykey().unwrap().pinyin,
            if enabled { "ju／jiao" } else { "ju" }
        );
        let query = engine.query().unwrap();
        assert_eq!(
            query.candidates.items.iter().any(|c| c.text == "教"),
            enabled
        );
        let primary = query
            .candidates
            .items
            .iter()
            .find(|c| c.text == "居")
            .unwrap();
        let resolved = engine.resolved_flykey_feedback(primary);
        assert_eq!(!resolved.is_empty(), enabled);
        if enabled {
            assert_eq!(resolved[0].pinyin, "ju");
        }
        assert_eq!(
            engine.candidate_equivalent_preedit(primary).is_some(),
            enabled
        );
    }
}

#[test]
fn disabling_the_parent_keeps_the_builtin_ju_alias_but_clears_dual_reading() {
    let mut config: Config = toml::from_str(
        "[general]\nscheme='ziranma'\nmoqi_flykeys=true\nmoqi_ambiguous_flykeys=true\n",
    )
    .unwrap();
    let mut engine = Engine::new(Dictionary::parse("居\tju\t1000\n教\tjiao\t1000\n").unwrap());
    let mut slot = SchemeSlot::default();
    slot.apply(&mut engine, &config, None, None);
    engine.set_input("jv");
    let old = engine
        .query()
        .unwrap()
        .candidates
        .items
        .into_iter()
        .find(|c| c.text == "教")
        .unwrap();
    config.general.moqi_flykeys = false;
    slot.apply(&mut engine, &config, None, None);
    assert_eq!(engine.completed_flykey().unwrap().pinyin, "ju");
    assert!(engine.resolved_flykey_feedback(&old).is_empty());
    assert!(engine.candidate_equivalent_preedit(&old).is_none());
    assert_eq!(engine.commit(&old), "");
    assert_eq!(engine.composition().text(), "jv");
}
