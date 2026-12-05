//! 飞键开关的配置兼容、热加载及方案隔离。

use qingjian_core::{Engine, dictionary::Dictionary};
use qingjian_platform::{Config, SchemeSlot};

#[test]
fn opt_in_toggle_preserves_input_and_never_changes_other_layouts() {
    let mut config: Config = toml::from_str("[general]\nscheme='ziranma'\n").unwrap();
    assert!(!config.general.moqi_flykeys);
    let mut slot = SchemeSlot::default();
    let mut engine = Engine::new(Dictionary::default());
    slot.apply(&mut engine, &config, None, None);
    assert!(!engine.shuangpin().unwrap().decode("yq").is_complete());
    config.general.moqi_flykeys = true;
    slot.apply(&mut engine, &config, None, None);
    assert_eq!(engine.shuangpin().unwrap().decode("yq").pinyin(), "yan");
    engine.set_input("yq");
    config.general.moqi_flykeys = false;
    slot.apply(&mut engine, &config, None, None);
    assert_eq!(engine.composition().text(), "yq");
    assert!(!engine.shuangpin().unwrap().decode("yq").is_complete());
    config.general.moqi_flykeys = true;
    config.general.scheme = "xiaohe".into();
    slot.apply(&mut engine, &config, None, None);
    assert!(!engine.shuangpin().unwrap().decode("yq").is_complete());
    config.general.scheme = "ziranma".into();
    slot.apply(&mut engine, &config, None, None);
    assert_eq!(engine.shuangpin().unwrap().decode("yq").pinyin(), "yan");
    let saved: Config = toml::from_str(&toml::to_string(&config).unwrap()).unwrap();
    assert!(saved.general.moqi_flykeys);
}

#[test]
fn optional_equivalences_need_their_parent_and_preserve_primary_keys_on_toggle() {
    let mut config: Config =
        toml::from_str("[general]\nscheme='ziranma'\nmoqi_flykeys=true\n").unwrap();
    assert!(!config.general.moqi_ambiguous_flykeys);
    let mut slot = SchemeSlot::default();
    let mut engine =
        Engine::new(Dictionary::parse("教育\tjiao yu\t9000\n居于\tju yu\t8000\n").unwrap());
    let has_education = |e: &Engine| {
        e.query()
            .unwrap()
            .candidates
            .items
            .iter()
            .any(|c| c.text == "教育")
    };
    slot.apply(&mut engine, &config, None, None);
    engine.set_input("jvyv");
    assert!(!has_education(&engine));
    config.general.moqi_ambiguous_flykeys = true;
    slot.apply(&mut engine, &config, None, None);
    assert!(has_education(&engine));
    assert_eq!(engine.shuangpin().unwrap().decode("jvyv").pinyin(), "ju'yu");
    assert_eq!(engine.composition().text(), "jvyv");
    config.general.moqi_ambiguous_flykeys = false;
    slot.apply(&mut engine, &config, None, None);
    assert!(!has_education(&engine));
    config.general.moqi_ambiguous_flykeys = true;
    config.general.moqi_flykeys = false;
    slot.apply(&mut engine, &config, None, None);
    assert!(!has_education(&engine));
    config.general.moqi_flykeys = true;
    config.general.code = "unavailable-code".into();
    slot.apply(&mut engine, &config, None, None);
    assert!(!engine.shuangpin().unwrap().has_equivalences());
    config.general.code.clear();
    config.general.scheme = "xiaohe".into();
    slot.apply(&mut engine, &config, None, None);
    assert!(!engine.shuangpin().unwrap().has_equivalences());
    config.general.scheme = "ziranma".into();
    slot.apply(&mut engine, &config, None, None);
    assert!(has_education(&engine));
    let saved: Config = toml::from_str(&toml::to_string(&config).unwrap()).unwrap();
    assert!(saved.general.moqi_ambiguous_flykeys);
}
