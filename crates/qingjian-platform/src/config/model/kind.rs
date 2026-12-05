//! 本地模型显式选型；选定种类缺失时不悄悄换成另一款。

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalModelKind {
    #[default]
    Auto,
    Tongbian,
    Zhiwei,
}

impl LocalModelKind {
    pub const ALL: [Self; 3] = [Self::Auto, Self::Tongbian, Self::Zhiwei];

    pub fn key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Tongbian => "tongbian",
            Self::Zhiwei => "zhiwei",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "自动选择",
            Self::Tongbian => "含章·通变",
            Self::Zhiwei => "含章·知微",
        }
    }

    pub fn select<T>(self, tongbian: Option<T>, zhiwei: Option<T>) -> Option<(Self, T)> {
        match self {
            Self::Auto => tongbian
                .map(|p| (Self::Tongbian, p))
                .or_else(|| zhiwei.map(|p| (Self::Zhiwei, p))),
            Self::Tongbian => tongbian.map(|p| (self, p)),
            Self::Zhiwei => zhiwei.map(|p| (self, p)),
        }
    }
}
