//! 按词库顺序合并，同词同读音保留第一份词频；空列表得到空词库。

use std::collections::HashSet;

use super::{Dictionary, Row, Slot};

impl Dictionary {
    /// 用于可选主词库的重组；输入已规范化，不重新注音，不丢失其他读音。
    pub fn merge_ordered(dictionaries: &[Self]) -> Self {
        let mut seen = HashSet::new();
        let mut texts = String::new();
        let mut keys = String::new();
        let mut rows = Vec::new();
        for dictionary in dictionaries {
            for entry in dictionary.entries() {
                if !seen.insert((entry.text, entry.pinyin)) {
                    continue;
                }
                rows.push(Row {
                    key_start: keys.len() as u32,
                    key_len: entry.pinyin.len() as u16,
                    slot: Slot {
                        text_start: texts.len() as u32,
                        frequency: entry.frequency,
                        text_len: entry.text.len() as u16,
                        reserved: 0,
                    },
                });
                texts.push_str(entry.text);
                keys.push_str(entry.pinyin);
            }
        }
        Self::assemble(texts, keys, rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_priority_and_promotes_overlapping_entries_after_disable() {
        let first = || Dictionary::parse("行\txing\t40\n略\tlue\t9\n").unwrap();
        let second = || Dictionary::parse("行\txing\t999\n行\thang\t12\n略\tlve\t999\n").unwrap();
        let merged = Dictionary::merge_ordered(&[first(), second()]);
        assert_eq!(merged.len(), 3);
        assert_eq!(merged.lookup(&["xing"], false)[0].frequency, 40);
        assert_eq!(merged.lookup(&["hang"], false)[0].text, "行");
        assert_eq!(merged.lookup(&["lve"], false)[0].frequency, 9);
        let remaining = Dictionary::merge_ordered(&[second()]);
        assert_eq!(remaining.lookup(&["xing"], false)[0].frequency, 999);
        assert_eq!(remaining.lookup(&["lve"], false)[0].frequency, 999);
        assert!(Dictionary::merge_ordered(&[]).is_empty());
    }
}
