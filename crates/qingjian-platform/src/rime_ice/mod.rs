//! 雾凇随包清单与主词库装配；全选沿用合并快照，部分启用时按原优先级重组。

mod table;

use std::path::Path;

use qingjian_dictionary::{Dictionary, DictionaryError};

pub use table::Table;

pub const TABLES: [Table; 6] = [
    Table {
        id: "8105",
        title: "常用汉字 · 日常打字基础",
        description: "规范汉字及常用字补充，负责日常单字输入。",
    },
    Table {
        id: "41448",
        title: "扩展汉字 · 生僻字补充",
        description: "补充罕见字和不常用汉字，适合特殊姓名、古籍用字等。",
    },
    Table {
        id: "base",
        title: "日常词语 · 主力词库",
        description: "常用词语和日常表达，承担平时大部分词语输入。",
    },
    Table {
        id: "ext",
        title: "长词与短语 · 通用扩展",
        description: "补充三字及以上词语、短语和专名，扩大日常表达覆盖。",
    },
    Table {
        id: "tencent",
        title: "海量词汇 · 广泛补充",
        description: "腾讯词向量的大规模扩展，内容更广、更杂；自动注音，可能有错音。",
    },
    Table {
        id: "others",
        title: "口语与容错 · 读音补充",
        description: "补充口语读音、多种读法及部分容错写法；含自动注音。",
    },
];

/// 规范成清单顺序，忽略无关 ID，避免配置顺序变化触发无意义的重组。
pub fn disabled_ids(disabled: &[String]) -> Vec<String> {
    TABLES
        .iter()
        .filter(|table| disabled.iter().any(|id| id == table.id))
        .map(|table| table.id.to_owned())
        .collect()
}

/// 失败交给调用方保留旧词库，不能因某份文件损坏而悄悄改变候选覆盖。
pub fn load(resources: &Path, disabled: &[String]) -> Result<Dictionary, DictionaryError> {
    let disabled = disabled_ids(disabled);
    if disabled.is_empty() {
        return Dictionary::from_path(resources.join("qingmo-dict.qj"));
    }
    let dictionaries = TABLES
        .iter()
        .filter(|table| !disabled.iter().any(|id| id == table.id))
        .map(|table| {
            Dictionary::from_path(resources.join("rime-ice").join(format!("{}.qj", table.id)))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Dictionary::merge_ordered(&dictionaries))
}

#[cfg(test)]
mod tests;
