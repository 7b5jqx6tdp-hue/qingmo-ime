//! 新交互选项的配置落盘与校验，继续使用统一热加载。
use super::Host;
use super::init::string_array;
use crate::preferences::{Setting, SettingValue};
use qingjian_core::TraditionalVariant;
use qingjian_platform::{HighlightKeys, KeyCombo};
impl Host {
    pub(super) fn change_extended_setting(
        &mut self,
        setting: Setting,
        value: &SettingValue,
    ) -> bool {
        if setting == Setting::PreferencesHelp {
            match crate::app::paths::resource("manuals/05-设置与新功能.md") {
                Ok(path) => {
                    let _ = std::process::Command::new("open").arg(path).spawn();
                }
                Err(_) => self
                    .preferences
                    .set_status("使用说明暂不可用，请查看项目 docs/user/settings/preferences.md"),
            }
            return true;
        }
        let handled = matches!(
            setting,
            Setting::HoldSelections
                | Setting::KeyHintSize
                | Setting::KeyHintOpacity
                | Setting::TranslationPos
                | Setting::PreeditFollowsCandidate
                | Setting::HighlightKeys
                | Setting::TogglePunctuationKeys
                | Setting::ExtraPageBrackets
                | Setting::ExtraPageComma
                | Setting::ExtraPageMinus
                | Setting::PredictAutomatic
                | Setting::PredictRequestKeys
                | Setting::TraditionalVariant
                | Setting::Traditional
        );
        if !handled {
            return false;
        }
        let config = self.settings.config().clone();
        let result: Result<(), String> = (|| {
            match (setting, value) {
                (
                    Setting::HoldSelections
                    | Setting::TranslationPos
                    | Setting::PreeditFollowsCandidate,
                    SettingValue::Bool(on),
                ) => {
                    let key = match setting {
                        Setting::HoldSelections => "hold_selections",
                        Setting::TranslationPos => "translation_pos",
                        _ => "preedit_follows_candidate",
                    };
                    self.settings.set_bool("general", key, *on);
                }
                (Setting::KeyHintSize | Setting::KeyHintOpacity, SettingValue::Text(text)) => {
                    let (key, min, max) = if setting == Setting::KeyHintSize {
                        ("key_hint_size", 60, 150)
                    } else {
                        ("key_hint_opacity", 30, 100)
                    };
                    let value = text
                        .parse::<i64>()
                        .map_err(|_| "请输入有效的百分比")?
                        .clamp(min, max);
                    self.settings.set_value("general", key, value);
                }
                (Setting::HighlightKeys, SettingValue::Index(index)) => {
                    let key = HighlightKeys::ALL.get(*index).ok_or("没有这一组高亮键")?;
                    self.preedit_focus = false;
                    self.settings
                        .set_value("shortcut", "highlight_keys", key.key());
                }
                (
                    Setting::ExtraPageBrackets | Setting::ExtraPageComma | Setting::ExtraPageMinus,
                    SettingValue::Bool(on),
                ) => {
                    let pair = match setting {
                        Setting::ExtraPageBrackets => "[]",
                        Setting::ExtraPageComma => ",.",
                        _ => "-=",
                    };
                    let pairs: Vec<String> = config.shortcut.extra_page_keys.with(pair, *on).into();
                    self.settings
                        .set_value("shortcut", "extra_page_keys", string_array(&pairs));
                }
                (Setting::PredictAutomatic, SettingValue::Bool(on)) => {
                    self.settings.set_bool("predict", "automatic", *on);
                }
                (
                    Setting::TogglePunctuationKeys | Setting::PredictRequestKeys,
                    SettingValue::Text(text),
                ) => {
                    let combo = if text.trim().is_empty() {
                        None
                    } else {
                        Some(text.parse::<KeyCombo>()?)
                    };
                    let mut shortcuts = config.shortcut;
                    let key = if setting == Setting::TogglePunctuationKeys {
                        shortcuts.toggle_punctuation = combo;
                        "toggle_punctuation"
                    } else {
                        shortcuts.request_prediction = combo;
                        "request_prediction"
                    };
                    let accepted = if setting == Setting::TogglePunctuationKeys {
                        shortcuts.punctuation_keys()
                    } else {
                        shortcuts.prediction_keys()
                    };
                    if combo.is_some() && accepted.is_none() {
                        return Err("这组按键已用于其他操作，请换一组".into());
                    }
                    self.settings.set_value(
                        "shortcut",
                        key,
                        combo.map(|c| c.key_string()).unwrap_or_default(),
                    );
                }
                (Setting::TraditionalVariant, SettingValue::Index(index)) => {
                    let variant = TraditionalVariant::ALL
                        .get(*index)
                        .ok_or("没有这个字形选项")?;
                    self.settings
                        .set_value("general", "traditional_variant", variant.key());
                    self.settings.set_bool(
                        "general",
                        "traditional",
                        *variant != TraditionalVariant::Off,
                    );
                }
                (Setting::Traditional, SettingValue::Bool(on)) => {
                    self.settings.set_bool("general", "traditional", *on);
                    self.settings.set_value(
                        "general",
                        "traditional_variant",
                        if *on { "taiwan" } else { "off" },
                    );
                }
                _ => return Err("控件值不匹配，请重新打开设置".into()),
            }
            Ok(())
        })();
        self.apply_config(false);
        if let Err(error) = result {
            self.preferences.set_error(&error);
        }
        true
    }
}
