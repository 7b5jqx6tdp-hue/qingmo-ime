//! 可选本地模型配置；旧配置仅有 enabled 时仍保留默认关闭与自动选型。

mod kind;
mod search_source;
#[cfg(test)]
mod tests;

pub use kind::LocalModelKind;
pub use search_source::CandidateSearchSource;

use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocalModelConfig {
    pub enabled: bool,

    pub kind: LocalModelKind,

    /// 重排插值百分比，不是模型准确率或置信度。
    #[serde(deserialize_with = "strength")]
    pub strength: u8,

    /// 知微读取的前文字符数；0 只看当前候选，通变不使用前文。
    #[serde(deserialize_with = "context_chars")]
    pub context_chars: u8,

    /// P2C 直接生成新句，独立于已有候选的重排；试点默认关闭。
    pub generation: bool,

    /// 补充长句路径，仍由已有评分器重排；试点默认关闭。
    pub candidate_search: bool,

    pub candidate_search_source: CandidateSearchSource,

    #[serde(deserialize_with = "max_delay")]
    pub max_delay_ms: u16,
}

impl LocalModelConfig {
    pub fn weight(&self) -> f64 {
        f64::from(self.strength.min(100)) / 100.0
    }
}

impl Default for LocalModelConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            kind: LocalModelKind::Auto,
            strength: 50,
            context_chars: 64,
            generation: false,
            candidate_search: false,
            candidate_search_source: CandidateSearchSource::default(),
            max_delay_ms: 500,
        }
    }
}

fn strength<'de, D: Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    let value = u8::deserialize(d)?;
    if value > 100 {
        return Err(serde::de::Error::custom(
            "model strength must be between 0 and 100",
        ));
    }
    Ok(value)
}

fn context_chars<'de, D: Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    let value = u8::deserialize(d)?;
    if value > 64 {
        return Err(serde::de::Error::custom(
            "model context_chars must be between 0 and 64",
        ));
    }
    Ok(value)
}

fn max_delay<'de, D: Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
    let value = u16::deserialize(d)?;
    if !(50..=2000).contains(&value) {
        return Err(serde::de::Error::custom(
            "model max_delay_ms must be between 50 and 2000",
        ));
    }
    Ok(value)
}
