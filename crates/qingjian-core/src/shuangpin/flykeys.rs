//! 双拼的额外两键写法；只允许追加原表中不存在的组合，原始键和主编码保持不变。

use super::Layout;

pub const MOQI_ZIRANMA_FLYKEYS: &str = include_str!("../../../../assets/flykeys/moqi/ziranma.tsv");

impl Layout {
    /// 成功提示包括附加飞键和内置兼容写法；普通主编码不提示。
    /// 歧义码先列出两个合法读音，不能在候选确认前宣称采用了其中一个。
    pub(crate) fn feedback_pinyin(&self, keys: &str) -> Option<String> {
        let alias = pair(keys)?;
        let pinyin = self.syllable(alias[0], alias[1])?;
        if let Some(alternative) = self.equivalent_pinyin(keys) {
            return Some(format!("{pinyin}／{alternative}"));
        }
        let primary = self.encode(&pinyin)?;
        (primary != alias || self.flykeys.iter().any(|(key, _)| *key == alias)).then_some(pinyin)
    }

    /// 用 `输入码\t原双拼码` TSV 替换附加写法。目标必须是原表的完整音节，禁止覆盖和链式映射。
    pub fn with_flykeys(mut self, source: &str) -> Result<Self, String> {
        self.flykeys.clear();
        let mut rules = Vec::new();
        for (index, line) in source.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let error = |reason: &str| format!("飞键第 {} 行：{reason}", index + 1);
            let (alias, original) = line
                .split_once('\t')
                .ok_or_else(|| error("需要输入码和原双拼码两列"))?;
            let alias = pair(alias).ok_or_else(|| error("输入码必须是两个双拼键"))?;
            let original = pair(original).ok_or_else(|| error("原双拼码必须是两个双拼键"))?;
            if !alias.iter().chain(&original).all(|key| self.is_key(*key)) {
                return Err(error("包含当前方案未使用的键"));
            }
            if self.syllable(alias[0], alias[1]).is_some() {
                return Err(error("输入码已能拼成音节，不能覆盖原读法"));
            }
            if self.syllable(original[0], original[1]).is_none() {
                return Err(error("原双拼码不能拼成完整音节"));
            }
            if rules.iter().any(|(key, _)| *key == alias) {
                return Err(error("输入码重复"));
            }
            rules.push((alias, original));
        }
        self.flykeys = rules;
        Ok(self)
    }
}

pub(super) fn pair(text: &str) -> Option<[char; 2]> {
    let mut chars = text.trim().chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some(first), Some(second), None)
            if first.is_ascii_lowercase() && (second.is_ascii_lowercase() || second == ';') =>
        {
            Some([first, second])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::MOQI_ZIRANMA_FLYKEYS;
    use crate::shuangpin::{KeyHint, KeyState, Scheme};

    #[test]
    fn flykeys_only_add_unused_pairs_and_preserve_every_existing_pair() {
        let plain = Scheme::Ziranma.layout();
        let layout = plain.clone().with_flykeys(MOQI_ZIRANMA_FLYKEYS).unwrap();
        for first in 'a'..='z' {
            for second in 'a'..='z' {
                if let Some(original) = plain.syllable(first, second) {
                    assert_eq!(layout.syllable(first, second), Some(original));
                }
            }
        }
        let cases = [
            ("yq", "yj", "yan"),
            ("hq", "hj", "han"),
            ("yf", "yj", "yan"),
            ("qo", "qq", "qiu"),
            ("wi", "wz", "wei"),
            ("yg", "yh", "yang"),
            ("rn", "rk", "rao"),
            ("gn", "gk", "gao"),
            ("vn", "vk", "zhao"),
            ("mv", "mc", "miao"),
            ("jz", "jm", "jian"),
            ("rm", "rf", "ren"),
            ("gm", "gf", "gen"),
            ("vm", "vf", "zhen"),
        ];
        assert_eq!(layout.flykeys.len(), cases.len());
        for (alias, original, pinyin) in cases {
            let decoded = layout.decode(alias);
            assert!(decoded.is_complete());
            assert_eq!(decoded.pinyin(), pinyin);
            assert_eq!(decoded.units()[0].keys, alias);
            assert_eq!(layout.decode(original).pinyin(), pinyin);
            assert_eq!(layout.encode(pinyin), plain.encode(pinyin));
        }
        assert_eq!(layout.syllable('q', 'w').as_deref(), Some("qia"));
        assert!(!layout.with_flykeys("").unwrap().decode("yq").is_complete());
    }

    #[test]
    fn conflicts_invalid_targets_and_chained_rules_are_rejected() {
        for source in [
            "qw\tqx",
            "yq\tyq",
            "yq\tyj\nhq\tyq",
            "yq\tyj\nyq\thj",
            "y\tyj",
            "yq\tyj\textra",
        ] {
            assert!(
                Scheme::Ziranma
                    .layout()
                    .clone()
                    .with_flykeys(source)
                    .is_err(),
                "{source}"
            );
        }
    }

    #[test]
    fn the_pending_initial_hint_lists_the_added_final() {
        let layout = Scheme::Ziranma
            .layout()
            .clone()
            .with_flykeys(MOQI_ZIRANMA_FLYKEYS)
            .unwrap();
        for (initial, pinyin) in [("y", "yan"), ("h", "han")] {
            let hint = KeyHint::for_keys(&layout, initial);
            let q = hint
                .rows
                .iter()
                .flatten()
                .find(|cap| cap.key == 'q')
                .unwrap();
            assert_eq!(q.state, KeyState::Next(pinyin.into()));
        }
        assert!(!KeyHint::for_keys(&layout, "yq").stuck);
    }
}
