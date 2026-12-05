//! 旧配置兼容、模型选择和试点参数的边界。

use super::{CandidateSearchSource, LocalModelConfig, LocalModelKind};

#[test]
fn old_config_keeps_conservative_defaults() {
    let config: LocalModelConfig = toml::from_str("enabled = true").unwrap();
    assert!(config.enabled);
    assert_eq!(config.kind, LocalModelKind::Auto);
    assert_eq!(config.strength, 50);
    assert_eq!(config.context_chars, 64);
    assert!(!config.generation);
    assert!(!config.candidate_search);
    assert_eq!(
        config.candidate_search_source,
        CandidateSearchSource::DictionaryAndOrder
    );
    assert_eq!(config.max_delay_ms, 500);
}

#[test]
fn invalid_settings_are_reported_instead_of_silently_clamped() {
    for text in [
        "strength = 101",
        "strength = -1",
        "context_chars = 65",
        "context_chars = -1",
        "max_delay_ms = 0",
        "max_delay_ms = 2001",
        "kind = 'unknown'",
        "candidate_search_source = 'unknown'",
    ] {
        assert!(toml::from_str::<LocalModelConfig>(text).is_err(), "{text}");
    }
    let text = "enabled = true\nkind = 'zhiwei'\nstrength = 75\ncontext_chars = 32\ngeneration = false\ncandidate_search = true\nmax_delay_ms = 250";
    let config: LocalModelConfig = toml::from_str(text).unwrap();
    assert_eq!(config.weight(), 0.75);
    assert!(config.candidate_search);
    assert_eq!(config.context_chars, 32);
    assert_eq!(
        toml::from_str::<LocalModelConfig>(&toml::to_string(&config).unwrap()).unwrap(),
        config
    );
}

#[test]
fn context_can_be_disabled_without_disabling_model_scoring() {
    let config: LocalModelConfig =
        toml::from_str("enabled = true\nstrength = 75\ncontext_chars = 0").unwrap();
    assert_eq!(config.context_chars, 0);
    assert!(config.enabled);
    assert_eq!(config.weight(), 0.75);
}

#[test]
fn explicit_model_choice_does_not_fall_back_to_another_model() {
    assert_eq!(
        LocalModelKind::Auto.select(Some("p2c"), Some("char")),
        Some((LocalModelKind::Tongbian, "p2c"))
    );
    assert_eq!(
        LocalModelKind::Zhiwei.select(Some("p2c"), Some("char")),
        Some((LocalModelKind::Zhiwei, "char"))
    );
    assert_eq!(LocalModelKind::Zhiwei.select(Some("p2c"), None), None);
    assert_eq!(LocalModelKind::Tongbian.select(None, Some("char")), None);
}

#[test]
fn dictionary_source_is_explicit_and_round_trips() {
    let config: LocalModelConfig =
        toml::from_str("candidate_search = true\ncandidate_search_source = 'dictionary'").unwrap();
    assert_eq!(
        config.candidate_search_source,
        CandidateSearchSource::Dictionary
    );
    assert!(!config.candidate_search_source.uses_order());
    assert_eq!(
        toml::from_str::<LocalModelConfig>(&toml::to_string(&config).unwrap()).unwrap(),
        config
    );
}
