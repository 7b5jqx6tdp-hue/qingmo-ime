//! 候选补充来源；旧配置保留词库与词序资源共同参与的语义。

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CandidateSearchSource {
    Dictionary,

    #[default]
    DictionaryAndOrder,
}

impl CandidateSearchSource {
    pub const ALL: [Self; 2] = [Self::Dictionary, Self::DictionaryAndOrder];

    pub fn key(self) -> &'static str {
        match self {
            Self::Dictionary => "dictionary",
            Self::DictionaryAndOrder => "dictionary_and_order",
        }
    }

    pub fn uses_order(self) -> bool {
        self == Self::DictionaryAndOrder
    }
}
