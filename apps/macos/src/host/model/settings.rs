//! 本地模型设置落盘；只修改 model 分节，实际生效由统一热加载完成。

use crate::host::Host;
use crate::preferences::{Setting, SettingValue};
use qingjian_platform::{CandidateSearchSource, LocalModelKind};

impl Host {
    pub(in crate::host) fn change_model_setting(
        &mut self,
        setting: Setting,
        value: &SettingValue,
    ) -> bool {
        if !matches!(
            setting,
            Setting::LocalModelKind
                | Setting::LocalModelStrength
                | Setting::LocalModelDelay
                | Setting::LocalModelContext
                | Setting::LocalModelSearch
                | Setting::LocalModelSearchSource
                | Setting::LocalModelGeneration
                | Setting::LocalModelHelp
        ) {
            return false;
        }
        if setting == Setting::LocalModelHelp {
            if let Ok(path) = crate::app::paths::resource("local-model.md") {
                let _ = std::process::Command::new("open").arg(path).spawn();
            }
            return true;
        }
        let result: Result<(), String> = (|| {
            let saved = match (setting, value) {
                (Setting::LocalModelKind, SettingValue::Index(index)) => {
                    let kind = LocalModelKind::ALL
                        .get(*index)
                        .ok_or("没有这个本地模型选项")?;
                    self.settings.set_value("model", "kind", kind.key())
                }
                (
                    Setting::LocalModelStrength
                    | Setting::LocalModelDelay
                    | Setting::LocalModelContext,
                    SettingValue::Text(text),
                ) => {
                    let value = text.trim().parse::<i64>().map_err(|_| "请输入整数")?;
                    let (key, range) = match setting {
                        Setting::LocalModelStrength => ("strength", 0..=100),
                        Setting::LocalModelContext => ("context_chars", 0..=64),
                        _ => ("max_delay_ms", 50..=2000),
                    };
                    if !range.contains(&value) {
                        return Err(format!(
                            "请输入 {}–{} 范围的数值",
                            range.start(),
                            range.end()
                        ));
                    }
                    self.settings.set_value("model", key, value)
                }
                (Setting::LocalModelSearchSource, SettingValue::Index(index)) => {
                    let source = CandidateSearchSource::ALL
                        .get(*index)
                        .ok_or("没有这个候选补充方式")?;
                    self.settings
                        .set_value("model", "candidate_search_source", source.key())
                }
                (Setting::LocalModelSearch, SettingValue::Bool(on)) => {
                    self.settings.set_bool("model", "candidate_search", *on)
                }
                (Setting::LocalModelGeneration, SettingValue::Bool(on)) => {
                    self.settings.set_bool("model", "generation", *on)
                }
                _ => return Err("控件值与本地模型选项不匹配".into()),
            };
            if !saved {
                return Err("本地模型设置保存失败".into());
            }
            Ok(())
        })();
        self.apply_config(false);
        if let Err(error) = result {
            self.preferences.set_status(&error);
        }
        true
    }
}
