//! 辅码筛选策略；缺省保持既有整词编码，任意字与差异字筛选显式启用。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuxMatchMode {
    #[default]
    Word,

    AnyChar,

    Difference,
}

impl AuxMatchMode {
    pub const ALL: [Self; 3] = [Self::Word, Self::AnyChar, Self::Difference];

    pub fn key(self) -> &'static str {
        match self {
            Self::Word => "word",
            Self::AnyChar => "any_char",
            Self::Difference => "difference",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Word => "整词编码（原有方式）",
            Self::AnyChar => "任意字辅码",
            Self::Difference => "差异字优先（墨奇）",
        }
    }
}
