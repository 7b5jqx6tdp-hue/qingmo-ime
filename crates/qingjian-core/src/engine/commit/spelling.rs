//! 同码双读的原输入身份；实际读音另由提交链学习，应用与逻辑单元边界不可混用。

use crate::fuzzy::FuzzyRules;
use crate::shuangpin::{Layout, Unit};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputSpelling {
    units: Vec<Unit>,

    application: Option<String>,

    ambiguous: bool,
}

impl InputSpelling {
    pub(super) fn is_ambiguous(&self) -> bool {
        self.ambiguous
    }

    pub(super) fn capture(
        layout: &Layout,
        raw: &str,
        fuzzy: FuzzyRules,
        application: Option<&str>,
    ) -> Option<Self> {
        let decoded = layout.decode_fuzzy(raw, fuzzy);
        if !decoded.tail().is_empty() {
            return None;
        }
        let units: Vec<_> = decoded
            .units()
            .iter()
            .filter(|u| !u.is_separator())
            .cloned()
            .collect();
        if units.is_empty() {
            return None;
        }
        let ambiguous = units
            .iter()
            .any(|u| u.complete && layout.equivalent_pinyin(&u.keys).is_some());
        Some(Self {
            units,
            application: application.map(str::to_owned),
            ambiguous,
        })
    }

    pub(super) fn append(&mut self, next: Self) -> bool {
        if self.application != next.application {
            return false;
        }
        self.units.extend(next.units);
        self.ambiguous |= next.ambiguous;
        true
    }

    pub(super) fn matches(&self, current: &Self) -> bool {
        if self.application != current.application || !(self.ambiguous || current.ambiguous) {
            return false;
        }
        !current.units.is_empty() && self.units.starts_with(&current.units)
    }
}

#[cfg(test)]
mod tests {
    use super::InputSpelling;
    use crate::fuzzy::FuzzyRules;
    use crate::shuangpin::{MOQI_ZIRANMA_EQUIVALENCES, Scheme};

    #[test]
    fn identity_ignores_separator_only_when_the_decoded_units_really_agree() {
        let layout = Scheme::Ziranma
            .layout()
            .clone()
            .with_equivalences(MOQI_ZIRANMA_EQUIVALENCES)
            .unwrap();
        let capture =
            |raw| InputSpelling::capture(&layout, raw, FuzzyRules::default(), Some("qa")).unwrap();
        let previous = capture("jv'yv");
        let next = capture("jvyv");
        assert!(previous.matches(&next));
        let foreign =
            InputSpelling::capture(&layout, "jvyv", FuzzyRules::default(), Some("other")).unwrap();
        assert!(!previous.matches(&foreign));
        let mut changed = layout.clone();
        changed.set_finals('v', vec!["ian".into()]);
        let other =
            InputSpelling::capture(&changed, "jv", FuzzyRules::default(), Some("qa")).unwrap();
        assert!(!previous.matches(&other));
    }
}
