//! 新选项对旧配置保持兼容，反馈与输入功能的开关分别保存。

use qingjian_platform::Config;

#[test]
fn feedback_and_tab_shortcuts_round_trip_without_enabling_input_features() {
    let mut config: Config = toml::from_str("[general]\nscheme='ziranma'\n").unwrap();
    assert!(!config.general.moqi_flykeys);
    assert!(config.general.flykey_feedback);
    assert!(!config.general.moqi_short_words);
    assert!(!config.general.moqi_super_two);
    assert!(!config.general.moqi_super_three);
    assert!(!config.general.moqi_super_four);
    assert!(config.general.short_code_hints);
    config.general.flykey_feedback = false;
    config.general.chord_feedback = true;
    config.general.moqi_short_words = true;
    config.general.moqi_super_two = true;
    config.general.moqi_super_three = true;
    config.general.moqi_super_four = true;
    config.general.short_code_hints = false;
    let saved: Config = toml::from_str(&toml::to_string(&config).unwrap()).unwrap();
    assert!(!saved.general.flykey_feedback);
    assert!(saved.general.chord_feedback);
    assert!(saved.general.moqi_short_words);
    assert!(saved.general.moqi_super_two);
    assert!(saved.general.moqi_super_three);
    assert!(saved.general.moqi_super_four);
    assert!(!saved.general.short_code_hints);
    assert!(!saved.general.moqi_flykeys);
    assert!(!saved.general.chord_enabled);
}
