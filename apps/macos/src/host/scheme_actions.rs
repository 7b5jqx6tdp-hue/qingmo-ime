//! 输入方案页的动作：导入、复制和规则落盘；复用现有配置热加载入口。

use super::Host;
use crate::app::paths;
use crate::preferences::{Setting, SettingValue};
use qingjian_platform::KeyHintMode;

impl Host {
    /// 属于方案页的动作返回 true，其他动作继续由通用设置处理。
    pub(super) fn change_scheme_setting(&mut self, setting: Setting, value: &SettingValue) -> bool {
        let config = self.settings.config().clone();
        let result: Result<Option<String>, String> = (|| {
            match (setting, value) {
                (
                    Setting::Scheme | Setting::CodeScheme | Setting::AuxScheme,
                    SettingValue::Index(index),
                ) => {
                    let id = self
                        .preferences
                        .scheme_choice(setting, *index)
                        .ok_or("选项已变化，请重新打开输入方案页")?;
                    if setting == Setting::Scheme {
                        if id == "none" && config.general.code().is_none() {
                            return Err("请先启用一套形码，再关闭拼音".into());
                        }
                        self.settings.set_value("general", "scheme", id.as_str());
                    } else if setting == Setting::CodeScheme {
                        if id == "off" && !config.general.scheme().is_on() {
                            return Err("请先启用拼音，再关闭形码".into());
                        }
                        self.settings.set_value("general", "code", id.as_str());
                    } else {
                        if id == "off" {
                            self.settings.set_bool("aux_code", "enabled", false);
                        } else {
                            self.settings.set_value("aux_code", "scheme", id.as_str());
                            self.settings.set_bool("aux_code", "enabled", true);
                        }
                    }
                }
                (Setting::KeyHint, SettingValue::Index(index)) => {
                    let mode = KeyHintMode::ALL.get(*index).ok_or("没有这个键位提示选项")?;
                    self.settings.set_value("general", "key_hint", mode.key());
                }
                (Setting::AuxShow, SettingValue::Bool(on)) => {
                    self.settings.set_bool("general", "aux_code_show", *on);
                }
                (Setting::MoqiFlykeys, SettingValue::Bool(on)) => {
                    self.settings.set_bool("general", "moqi_flykeys", *on);
                }
                (Setting::MoqiAmbiguousFlykeys, SettingValue::Bool(on)) => {
                    self.settings
                        .set_bool("general", "moqi_ambiguous_flykeys", *on);
                }
                (Setting::FlykeyFeedback, SettingValue::Bool(on)) => {
                    self.settings.set_bool("general", "flykey_feedback", *on);
                }
                (Setting::MoqiShortWords, SettingValue::Bool(on)) => {
                    self.settings.set_bool("general", "moqi_short_words", *on);
                }
                (Setting::MoqiSuperTwo, SettingValue::Bool(on)) => {
                    self.settings.set_bool("general", "moqi_super_two", *on);
                }
                (Setting::MoqiSuperThree, SettingValue::Bool(on)) => {
                    self.settings.set_bool("general", "moqi_super_three", *on);
                }
                (Setting::MoqiSuperFour, SettingValue::Bool(on)) => {
                    self.settings.set_bool("general", "moqi_super_four", *on);
                }
                (Setting::ShortCodeHints, SettingValue::Bool(on)) => {
                    self.settings.set_bool("general", "short_code_hints", *on);
                }
                (Setting::PositionedAux, SettingValue::Bool(enabled)) => {
                    self.settings.set_bool("aux_code", "positioned", *enabled);
                }
                (Setting::AuxAutoCommit, SettingValue::Bool(enabled)) => {
                    self.settings.set_bool("aux_code", "auto_commit", *enabled);
                }
                (Setting::AuxTop, SettingValue::Bool(enabled)) => {
                    self.settings.set_bool("aux_code", "top", *enabled);
                }
                (Setting::AuxMatch, SettingValue::Index(index)) => {
                    let mode = qingjian_core::AuxMatchMode::ALL
                        .get(*index)
                        .ok_or("没有这个辅码筛选选项")?;
                    self.settings
                        .set_value("aux_code", "match_mode", mode.key());
                }
                (Setting::AuxHint, SettingValue::Index(index)) => {
                    let mode = qingjian_core::AuxHintMode::ALL
                        .get(*index)
                        .ok_or("没有这个拆字提示选项")?;
                    self.settings.set_value("general", "aux_hint", mode.key());
                }
                (Setting::ChordEnabled, SettingValue::Bool(on)) => {
                    self.settings.set_bool("general", "chord_enabled", *on);
                }
                (Setting::ChordFeedback, SettingValue::Bool(on)) => {
                    self.settings.set_bool("general", "chord_feedback", *on);
                }
                (Setting::ChordFeedbackTime, SettingValue::Index(index)) => {
                    let choices = qingjian_platform::GeneralConfig::CHORD_FEEDBACK_TIMES;
                    if *index == choices.len()
                        && !choices.contains(&config.general.chord_feedback_ms())
                    {
                        return Ok(None);
                    }
                    let duration = choices.get(*index).ok_or("没有这个反馈显示时长")?;
                    self.settings
                        .set_value("general", "chord_feedback_ms", i64::from(*duration));
                }
                (Setting::ChordWindow, SettingValue::Index(index)) => {
                    if *index == qingjian_platform::GeneralConfig::CHORD_WINDOWS_MS.len()
                        && !qingjian_platform::GeneralConfig::CHORD_WINDOWS_MS
                            .contains(&config.general.chord_window_ms())
                    {
                        return Ok(None);
                    }
                    let delay = qingjian_platform::GeneralConfig::CHORD_WINDOWS_MS
                        .get(*index)
                        .ok_or("没有这个组合等待时间")?;
                    self.settings
                        .set_value("general", "chord_window_ms", i64::from(*delay));
                }
                (Setting::CodeAutoCommit | Setting::CodeTop, SettingValue::Bool(on)) => {
                    let id = config.general.code().ok_or("请先选择一套形码方案")?;
                    let path = self.settings.path().ok_or("没有可写的配置文件")?;
                    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                    let mut document = source
                        .parse::<toml_edit::DocumentMut>()
                        .map_err(|e| e.to_string())?;
                    let key = if setting == Setting::CodeAutoCommit {
                        "auto_commit"
                    } else {
                        "top"
                    };
                    document["code"][&id][key] = toml_edit::value(*on);
                    // 与普通配置写入共用原子保存，防止半份文件。
                    qingjian_core::storage::write_atomic_str(path, &document.to_string())
                        .map_err(|e| e.to_string())?;
                    self.settings.reload();
                }
                (Setting::ImportScheme, _) => {
                    let Some(source) = crate::preferences::choose_scheme() else {
                        return Ok(None);
                    };
                    let user = paths::user_data_dir().ok_or("没有青墨用户目录")?;
                    let imported = qingjian_platform::scheme_import::import(&source, &user)?;
                    return Ok(Some(format!(
                        "已导入「{}」：{}。请在对应下拉菜单选择。",
                        imported.name, imported.detail
                    )));
                }
                (Setting::CopyScheme, _) => {
                    let user = paths::user_data_dir().ok_or("没有青墨用户目录")?;
                    let key = if config.general.scheme.is_empty() {
                        config.general.scheme().key()
                    } else {
                        &config.general.scheme
                    };
                    let imported = qingjian_platform::scheme_import::duplicate_shuangpin(
                        key,
                        &user,
                        super::schemes::bundled().as_deref(),
                    )?;
                    open(&imported.path.join("scheme.toml"));
                    return Ok(Some(format!(
                        "已创建「{}」副本，编辑后保存，再从拼音方案选择它。",
                        imported.name
                    )));
                }
                (Setting::OpenSchemes, _) => {
                    let dir = paths::user_data_dir()
                        .ok_or("没有青墨用户目录")?
                        .join("schemes");
                    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                    open(&dir);
                }
                (Setting::SchemeHelp, _) => {
                    open(
                        &paths::resource("manuals/01-输入方案使用说明.md")
                            .map_err(|e| e.to_string())?,
                    );
                }
                (Setting::MoqiFlykeysHelp, _) => {
                    open(
                        &paths::resource("manuals/02-飞键使用说明.md")
                            .map_err(|e| e.to_string())?,
                    );
                }
                (Setting::ShortWordsHelp, _) => {
                    open(
                        &paths::resource("manuals/04-简码与超级简拼.md")
                            .map_err(|e| e.to_string())?,
                    );
                }
                _ => return Ok(None),
            }
            Ok(None)
        })();
        let handled = matches!(
            setting,
            Setting::Scheme
                | Setting::CodeScheme
                | Setting::AuxScheme
                | Setting::KeyHint
                | Setting::AuxShow
                | Setting::AuxHint
                | Setting::AuxMatch
                | Setting::PositionedAux
                | Setting::AuxAutoCommit
                | Setting::AuxTop
                | Setting::MoqiFlykeys
                | Setting::MoqiAmbiguousFlykeys
                | Setting::MoqiFlykeysHelp
                | Setting::FlykeyFeedback
                | Setting::MoqiShortWords
                | Setting::MoqiSuperTwo
                | Setting::MoqiSuperThree
                | Setting::MoqiSuperFour
                | Setting::ShortCodeHints
                | Setting::ShortWordsHelp
                | Setting::CodeAutoCommit
                | Setting::CodeTop
                | Setting::ImportScheme
                | Setting::CopyScheme
                | Setting::OpenSchemes
                | Setting::SchemeHelp
                | Setting::ChordEnabled
                | Setting::ChordFeedback
                | Setting::ChordFeedbackTime
                | Setting::ChordWindow
        );
        if !handled {
            return false;
        }
        self.apply_config(false);
        match result {
            Ok(Some(message)) => self.preferences.set_status(&message),
            Err(error) => self.preferences.set_error(&error),
            Ok(None) => {}
        }
        true
    }
}

fn open(path: &std::path::Path) {
    let _ = std::process::Command::new("open").arg(path).spawn();
}
