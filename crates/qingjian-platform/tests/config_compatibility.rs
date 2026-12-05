//! 公开旧配置与青墨定制配置必须在扩展方案功能后继续可读取。
use qingjian_platform::Config;

#[test]
fn aux_match_modes_preserve_old_defaults_and_round_trip() {
    use qingjian_core::AuxMatchMode;
    let old: Config = toml::from_str("[aux_code]\nenabled=true\nscheme='aux-moqi'\n").unwrap();
    assert_eq!(old.aux_code.match_mode, AuxMatchMode::Word);
    for mode in AuxMatchMode::ALL {
        let config: Config =
            toml::from_str(&format!("[aux_code]\nmatch_mode='{}'\n", mode.key())).unwrap();
        let saved: Config = toml::from_str(&toml::to_string(&config).unwrap()).unwrap();
        assert_eq!(saved.aux_code.match_mode, mode);
        let mut changed = old.aux_code.clone();
        changed.match_mode = mode;
        assert!(changed.same_tables(&old.aux_code));
        changed.scheme = "other".into();
        assert!(!changed.same_tables(&old.aux_code));
    }
    assert!(toml::from_str::<Config>("[aux_code]\nmatch_mode='typo'\n").is_err());
}

#[test]
fn decomposition_display_is_opt_in_and_round_trips() {
    use qingjian_core::AuxHintMode;
    let old: Config = toml::from_str("[general]\nscheme='ziranma'\n").unwrap();
    assert_eq!(old.general.aux_hint, AuxHintMode::Off);
    for mode in AuxHintMode::ALL {
        let config: Config =
            toml::from_str(&format!("[general]\naux_hint='{}'\n", mode.key())).unwrap();
        let saved: Config = toml::from_str(&toml::to_string(&config).unwrap()).unwrap();
        assert_eq!(saved.general.aux_hint, mode);
    }
}
#[test]
fn existing_configuration_templates_still_load() {
    for source in [
        include_str!("config_history/v0.2.1-macos.toml"),
        include_str!("config_history/v0.2.1-windows.toml"),
        include_str!("config_history/v0.2.1-linux.toml"),
        include_str!("config_history/qingmo-before-schemes.toml"),
    ] {
        let config: Config = toml::from_str(source).unwrap();
        assert!(config.custom_phrases.iter().all(|p| p.position > 0));
    }
}
#[test]
fn malformed_phrase_does_not_reset_other_settings() {
    let source = "[general]\nscheme='ziranma'\npage_size=7\n[[custom_phrases]]\ncode='ok'\ntext='正常'\nposition=1\n[[custom_phrases]]\ncode='bad'\ntext='坏位置'\nposition=100\n[[custom_phrases]]\ncode='type'\ntext=123\nposition=2\n";
    let config: Config = toml::from_str(source).unwrap();
    assert_eq!(config.general.page_size, 7);
    assert_eq!(config.general.scheme, "ziranma");
    assert_eq!(config.custom_phrases.len(), 1);
}

#[test]
fn chords_are_opt_in_and_finish_mode_round_trips() {
    use qingjian_core::chord::FinishMode;
    let old: Config = toml::from_str("[general]\nscheme='ziranma'\n").unwrap();
    assert!(!old.general.chord_enabled);
    assert_eq!(old.general.chord_finish, FinishMode::AllReleased);
    for mode in FinishMode::ALL {
        let source = format!(
            "[general]\nchord_enabled=true\nchord_finish='{}'\n",
            mode.key()
        );
        let config: Config = toml::from_str(&source).unwrap();
        assert!(config.general.chord_enabled);
        assert_eq!(config.general.chord_finish, mode);
        let saved: Config = toml::from_str(&toml::to_string(&config).unwrap()).unwrap();
        assert_eq!(saved.general.chord_finish, mode);
    }
}

#[test]
fn compatibility_chord_window_defaults_without_rewriting_the_old_mode() {
    let config: Config = toml::from_str("[general]\nchord_finish='first_released'\n").unwrap();
    assert_eq!(config.general.chord_window_ms(), 30);
    for (value, expected) in [
        (0, 15),
        (15, 15),
        (20, 20),
        (30, 30),
        (40, 40),
        (60, 60),
        (100, 100),
        (150, 150),
        (1000, 250),
    ] {
        let source = format!("[general]\nchord_window_ms={value}\n");
        let config: Config = toml::from_str(&source).unwrap();
        assert_eq!(config.general.chord_window_ms(), expected);
    }
}

#[test]
fn new_interaction_options_preserve_legacy_defaults() {
    let old: qingjian_platform::Config = toml::from_str("[general]\ntraditional = true\n").unwrap();
    assert!(!old.general.hold_selections);
    assert_eq!(old.general.key_hint_size, 100);
    assert_eq!(old.general.key_hint_opacity, 100);
    assert_eq!(
        old.general.traditional_variant(),
        qingjian_core::TraditionalVariant::Taiwan
    );
    assert!(old.shortcut.request_prediction.is_none());
    let new: qingjian_platform::Config = toml::from_str("[general]\ntraditional_variant = 'hongkong'\nhold_selections = true\n[shortcut]\nrequest_prediction = 'control+option+p'\n").unwrap();
    assert_eq!(
        new.general.traditional_variant(),
        qingjian_core::TraditionalVariant::Hongkong
    );
    assert!(new.general.hold_selections);
    assert!(new.shortcut.prediction_keys().is_some());
}

#[test]
fn management_shortcuts_preserve_existing_actions_on_conflict() {
    let old = qingjian_platform::ShortcutConfig::default();
    let mut keys = old;
    keys.toggle_punctuation = old.toggle_appearance;
    assert!(keys.punctuation_keys().is_none());
    assert_eq!(keys.appearance_keys(), old.appearance_keys());
    keys.toggle_punctuation = Some("control+.".parse().unwrap());
    keys.request_prediction = keys.toggle_punctuation;
    assert!(keys.punctuation_keys().is_some());
    assert!(keys.prediction_keys().is_none());
}

#[test]
fn obsolete_serial_first_flag_is_ignored_without_disabling_chords_or_changing_window() {
    for old in [true, false] {
        let source = format!(
            "[general]\nchord_enabled=true\nchord_serial_first={old}\nchord_window_ms=30\n"
        );
        let config: Config = toml::from_str(&source).unwrap();
        assert!(config.general.chord_enabled);
        assert_eq!(config.general.chord_window_ms(), 30);
        let saved = toml::to_string(&config).unwrap();
        assert!(!saved.contains("chord_serial_first"));
        let restored: Config = toml::from_str(&saved).unwrap();
        assert!(restored.general.chord_enabled);
        assert_eq!(restored.general.chord_window_ms(), 30);
    }
}

#[test]
fn chord_feedback_defaults_and_duration_are_independent_of_recognition() {
    let old: Config =
        toml::from_str("[general]\nchord_enabled=true\nchord_window_ms=30\n").unwrap();
    assert!(old.general.chord_feedback);
    assert_eq!(old.general.chord_feedback_ms(), 650);
    for (value, expected) in [(0, 300), (400, 400), (650, 650), (900, 900), (65535, 1200)] {
        let source = format!(
            "[general]\nchord_feedback=false\nchord_feedback_ms={value}\nchord_window_ms=20\n"
        );
        let config: Config = toml::from_str(&source).unwrap();
        assert!(!config.general.chord_feedback);
        assert_eq!(config.general.chord_feedback_ms(), expected);
        assert_eq!(config.general.chord_window_ms(), 20);
    }
}
