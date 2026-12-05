//! 一份导入形码词库的方案归属与路径。

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeWords {
    /// 文件名（不含扩展名），`[dictionaries] disabled` 按它开关。
    pub stem: String,

    pub path: PathBuf,

    /// 给哪套方案的。
    pub scheme: String,
}
