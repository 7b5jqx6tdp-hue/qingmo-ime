//! 一条编码对应的两种字形描述。

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Decomposition {
    pub first_last: String,

    pub full: String,
}
