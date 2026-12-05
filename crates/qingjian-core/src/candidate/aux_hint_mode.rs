//! 辅码拆字注记的显示策略；默认关闭，不影响输入、筛选和提交。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuxHintMode {
    #[default]
    Off,

    FirstLast,

    Full,
}

impl AuxHintMode {
    pub const ALL: [Self; 3] = [Self::Off, Self::FirstLast, Self::Full];

    pub fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::FirstLast => "first_last",
            Self::Full => "full",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "关闭",
            Self::FirstLast => "首末部件（学辅码）",
            Self::Full => "完整拆分（看字形）",
        }
    }
}
