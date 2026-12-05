//! 固定短码表的正向/反向索引；只初始化一次，提示与实际选择共用同一份数据。

use std::collections::BTreeMap;
use std::sync::OnceLock;

const ONE: &str = include_str!("../../../../../assets/shortcuts/moqi/ziranma.tsv");
const TWO: &str = include_str!("../../../../../assets/shortcuts/moqi/super-two.tsv");
const THREE: &str = include_str!("../../../../../assets/shortcuts/moqi/super-three.tsv");

const FOUR: &str = include_str!("../../../../../assets/shortcuts/moqi/super-four.tsv");

pub(super) struct Table {
    by_code: BTreeMap<&'static str, &'static str>,

    by_word: BTreeMap<&'static str, Vec<&'static str>>,
}

impl Table {
    fn parse(source: &'static str) -> Self {
        let mut by_code = BTreeMap::new();
        let mut by_word: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (code, word) in source
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split_once('\t'))
        {
            by_code.insert(code, word);
            by_word.entry(word).or_default().push(code);
        }
        Self { by_code, by_word }
    }

    pub fn get(&self, code: &str) -> Option<&'static str> {
        self.by_code.get(code).copied()
    }

    pub fn codes(&self, word: &str) -> &[&'static str] {
        self.by_word.get(word).map_or(&[], Vec::as_slice)
    }
}

pub(super) fn one() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::parse(ONE))
}

pub(super) fn two() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::parse(TWO))
}

pub(super) fn three() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::parse(THREE))
}

pub(super) fn four() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::parse(FOUR))
}

#[cfg(test)]
mod tests {
    use super::{FOUR, ONE, THREE, TWO, four, one, three, two};

    #[test]
    fn pinned_tables_have_unique_valid_codes_and_matching_reverse_indices() {
        for (source, length, count, table) in [
            (ONE, 1, 26, one()),
            (TWO, 2, 669, two()),
            (THREE, 3, 14607, three()),
            (FOUR, 4, 109510, four()),
        ] {
            let rows: Vec<_> = source
                .lines()
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .collect();
            assert_eq!(rows.len(), count);
            assert_eq!(table.by_code.len(), count);
            for line in rows {
                let fields: Vec<_> = line.split('\t').collect();
                assert_eq!(fields.len(), 2);
                let (code, word) = (fields[0], fields[1]);
                assert_eq!(code.len(), length);
                assert!(code.bytes().all(|key| key.is_ascii_lowercase()));
                assert!(!word.is_empty());
                assert_eq!(table.get(code), Some(word));
                assert!(table.codes(word).contains(&code));
            }
        }
    }
}
