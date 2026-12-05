//! 一份随包雾凇字词表的展示信息。

pub struct Table {
    /// 稳定 ID，也是文件名主干。
    pub id: &'static str,

    pub title: &'static str,

    pub description: &'static str,
}
