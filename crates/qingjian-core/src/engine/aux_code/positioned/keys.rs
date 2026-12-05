//! 定位菜单按键，配置错误不能退回为其他命令。
use super::keys_raw::RawPositionedKeys;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PositionedAuxKeys {
    #[serde(rename = "positioned_aux_locate")]
    pub locate: char,

    #[serde(rename = "positioned_aux_remove")]
    pub remove: char,

    #[serde(rename = "positioned_aux_clear")]
    pub clear: char,
}

impl Default for PositionedAuxKeys {
    fn default() -> Self {
        Self {
            locate: 'p',
            remove: 'd',
            clear: 'c',
        }
    }
}
impl PositionedAuxKeys {
    pub fn validate(self) -> Result<(), String> {
        let [a, b, c] = [self.locate, self.remove, self.clear];
        if ![a, b, c].iter().all(char::is_ascii_lowercase) || a == b || b == c || a == c {
            return Err("定位辅码菜单键必须是互不相同的小写英文字母".into());
        }
        Ok(())
    }
}

impl<'de> Deserialize<'de> for PositionedAuxKeys {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawPositionedKeys::deserialize(deserializer)?;
        let keys = Self {
            locate: raw.positioned_aux_locate,
            remove: raw.positioned_aux_remove,
            clear: raw.positioned_aux_clear,
        };
        keys.validate().map_err(serde::de::Error::custom)?;
        Ok(keys)
    }
}
