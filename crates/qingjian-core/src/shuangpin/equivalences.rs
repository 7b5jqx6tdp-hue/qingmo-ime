//! 两键合法等价读法；主读法与原解码器保持不变，不在此枚举整句组合。

use super::Layout;
use super::flykeys::pair;

pub const MOQI_ZIRANMA_EQUIVALENCES: &str =
    include_str!("../../../../assets/flykeys/moqi/ziranma-equivalences.tsv");

impl Layout {
    pub fn with_equivalences(mut self, source: &str) -> Result<Self, String> {
        let mut base = self.clone();
        base.flykeys.clear();
        base.equivalences.clear();
        let mut rules = Vec::new();
        for (index, line) in source.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let error = |reason: &str| format!("双读第{}行：{reason}", index + 1);
            let (alias, original) = line.split_once('\t').ok_or_else(|| error("需要两列编码"))?;
            let alias = pair(alias).ok_or_else(|| error("输入码必须两键"))?;
            let original = pair(original).ok_or_else(|| error("原码必须两键"))?;
            let a = base
                .syllable(alias[0], alias[1])
                .ok_or_else(|| error("输入码须已有合法主读法"))?;
            let b = base
                .syllable(original[0], original[1])
                .ok_or_else(|| error("目标须为原表合法音节"))?;
            if a == b || rules.iter().any(|(key, _)| *key == alias) {
                return Err(error("重复编码或相同读法"));
            }
            if self.flykeys.iter().any(|(key, _)| *key == alias) {
                return Err(error("不能改写无冲突飞键"));
            }
            rules.push((alias, original));
        }
        self.equivalences = rules;
        Ok(self)
    }

    pub fn equivalent_pinyin(&self, keys: &str) -> Option<String> {
        let alias = pair(keys)?;
        let (_, original) = self.equivalences.iter().find(|(key, _)| *key == alias)?;
        self.syllable(original[0], original[1])
    }

    pub fn has_equivalences(&self) -> bool {
        !self.equivalences.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::MOQI_ZIRANMA_EQUIVALENCES;
    use crate::shuangpin::{MOQI_ZIRANMA_FLYKEYS, Scheme};

    #[test]
    fn all_primary_pairs_and_main_encodings_survive_optional_equivalences() {
        let plain = Scheme::Ziranma
            .layout()
            .clone()
            .with_flykeys(MOQI_ZIRANMA_FLYKEYS)
            .unwrap();
        let layout = plain
            .clone()
            .with_equivalences(MOQI_ZIRANMA_EQUIVALENCES)
            .unwrap();
        for a in 'a'..='z' {
            for b in 'a'..='z' {
                let keys: String = [a, b].iter().collect();
                assert_eq!(layout.decode(&keys), plain.decode(&keys));
            }
        }
        assert_eq!(layout.equivalent_pinyin("qw").as_deref(), Some("qie"));
        assert_eq!(layout.equivalent_pinyin("jv").as_deref(), Some("jiao"));
        assert_eq!(layout.encode("qie"), Some(['q', 'x']));
        assert_eq!(layout.encode("jiao"), Some(['j', 'c']));
        assert!(!layout.with_equivalences("").unwrap().has_equivalences());
    }

    #[test]
    fn invalid_ambiguous_data_does_not_turn_into_silent_replacements() {
        let base = Scheme::Ziranma
            .layout()
            .clone()
            .with_flykeys(MOQI_ZIRANMA_FLYKEYS)
            .unwrap();
        for bad in [
            "qw qw",
            "qw\tqw",
            "qw\tqx\nqw\tjc",
            "q\tqx",
            "QW\tqx",
            "qw\tyq",
            "yq\tyj",
        ] {
            assert!(base.clone().with_equivalences(bad).is_err(), "{bad}");
        }
    }
}
