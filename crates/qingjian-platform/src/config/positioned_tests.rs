//! 旧配置缺省关闭，菜单键冲突必须显式报错。
use super::Config;
#[test]
fn defaults_roundtrip_and_reject_conflicting_keys() {
    let old: Config = toml::from_str("").unwrap();
    assert!(!old.aux_code.positioned);
    assert_eq!(old.shortcut.positioned_aux.locate, 'p');
    let value: Config = toml::from_str("[aux_code]\npositioned=true\n[shortcut]\npositioned_aux_locate='a'\npositioned_aux_remove='b'\npositioned_aux_clear='z'\n").unwrap();
    assert!(value.aux_code.positioned);
    assert_eq!(value.shortcut.positioned_aux.clear, 'z');
    let back: Config = toml::from_str(&toml::to_string(&value).unwrap()).unwrap();
    assert_eq!(back.shortcut.positioned_aux, value.shortcut.positioned_aux);
    for values in [
        "positioned_aux_locate='d'",
        "positioned_aux_locate='P'",
        "positioned_aux_locate='1'",
        "positioned_aux_clear='ab'",
    ] {
        assert!(
            toml::from_str::<Config>(&format!("[shortcut]\n{values}")).is_err(),
            "{values}"
        );
    }
}

#[test]
fn auxiliary_commit_switches_are_independent_default_off_and_roundtrip() {
    let old: Config = toml::from_str("").unwrap();
    assert!(!old.aux_code.auto_commit && !old.aux_code.top);
    let config: Config = toml::from_str("[aux_code]\nauto_commit=true\ntop=false\n").unwrap();
    assert!(config.aux_code.auto_commit && !config.aux_code.top);
    let back: Config = toml::from_str(&toml::to_string(&config).unwrap()).unwrap();
    assert!(back.aux_code.auto_commit && !back.aux_code.top);
    let config: Config = toml::from_str("[aux_code]\nauto_commit=false\ntop=true\n").unwrap();
    assert!(!config.aux_code.auto_commit && config.aux_code.top);
}
