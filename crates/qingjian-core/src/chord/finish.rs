//! 并击结算时机：兼容全部松键，同时提供首键松开结算的低延迟选项。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishMode {
    #[default]
    AllReleased,

    FirstReleased,
}

impl FinishMode {
    pub const ALL: [Self; 2] = [Self::AllReleased, Self::FirstReleased];

    pub fn key(self) -> &'static str {
        match self {
            Self::AllReleased => "all_released",
            Self::FirstReleased => "first_released",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AllReleased => "全部松键后（稳妥）",
            Self::FirstReleased => "首键松开时（低延迟）",
        }
    }
}
