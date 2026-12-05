//! 一次确认的局部旧状态；不为每次按键复制整张动态词典。

use qingjian_core::{DynamicEntry, EntryUpdate};
use std::collections::BTreeMap;

#[derive(Debug)]
pub(super) struct Event {
    pub id: u64,

    pub tick: u64,

    pub before: BTreeMap<(String, String), Option<DynamicEntry>>,

    pub updates: Vec<EntryUpdate>,
}
