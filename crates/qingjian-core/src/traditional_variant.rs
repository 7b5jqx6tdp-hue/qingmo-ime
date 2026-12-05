//! 繁体字形选择；旧布尔开关对应台湾字形。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TraditionalVariant {
    #[default]
    Off,
    Taiwan,
    Hongkong,
    Standard,
}
impl TraditionalVariant {
    pub const ALL: [Self; 4] = [Self::Off, Self::Taiwan, Self::Hongkong, Self::Standard];
    pub fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Taiwan => "taiwan",
            Self::Hongkong => "hongkong",
            Self::Standard => "standard",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "简体",
            Self::Taiwan => "繁体 · 台湾",
            Self::Hongkong => "繁体 · 香港",
            Self::Standard => "繁体 · 通用",
        }
    }
}
