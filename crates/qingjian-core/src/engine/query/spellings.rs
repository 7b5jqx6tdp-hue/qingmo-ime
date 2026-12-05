//! 合法双读按位置扩展；选中读音只改变规范解释，原键串及其单元不变。

use std::borrow::Cow;

use crate::engine::{Engine, decoded::EngineDecoded};
use crate::fuzzy::Expanded;
use crate::shuangpin::{Decoded, Unit};
use qingjian_dictionary::SyllablePattern;

impl Engine {
    pub(in crate::engine) fn phonetic_spellings(
        &self,
        patterns: &[SyllablePattern<'_>],
    ) -> Expanded {
        let mut expanded = self.fuzzy.expand(patterns);
        let Some(layout) = self
            .shuangpin
            .as_ref()
            .filter(|layout| layout.has_equivalences())
        else {
            return expanded;
        };
        let decoded = layout.decode_fuzzy(self.composition.scope(), self.fuzzy);
        for (index, (unit, pattern)) in decoded
            .units()
            .iter()
            .filter(|u| !u.is_separator())
            .zip(patterns)
            .enumerate()
        {
            if !unit.complete || !pattern.complete || pattern.text != unit.pinyin {
                continue;
            }
            let Some(alternative) = layout.equivalent_pinyin(&unit.keys) else {
                continue;
            };
            let additions = self
                .fuzzy
                .expand(&[SyllablePattern::complete(&alternative)]);
            for form in &additions.positions()[0] {
                expanded.push_alternative(index, form.text, additions.cost(0, form.text));
            }
        }
        expanded
    }

    pub(in crate::engine) fn equivalent_pattern(
        &self,
        index: usize,
        pattern: SyllablePattern<'_>,
    ) -> Option<String> {
        let layout = self
            .shuangpin
            .as_ref()
            .filter(|layout| layout.has_equivalences())?;
        let decoded = layout.decode_fuzzy(self.composition.scope(), self.fuzzy);
        let unit = decoded
            .units()
            .iter()
            .filter(|u| !u.is_separator())
            .nth(index)?;
        if unit.complete && pattern.complete && pattern.text == unit.pinyin {
            layout.equivalent_pinyin(&unit.keys)
        } else {
            None
        }
    }

    fn selected_units(&self, decoded: &Decoded, syllables: &[String]) -> Option<Vec<Unit>> {
        let layout = self
            .shuangpin
            .as_ref()
            .filter(|layout| layout.has_equivalences())?;
        let mut units = decoded.units().to_vec();
        let mut position = 0;
        let mut changed = false;
        for unit in &mut units {
            if unit.is_separator() {
                continue;
            }
            if let Some(syllable) = syllables.get(position)
                && unit.complete
                && layout.equivalent_pinyin(&unit.keys).as_deref() == Some(syllable)
            {
                unit.pinyin = syllable.clone();
                changed = true;
            }
            position += 1;
        }
        changed.then_some(units)
    }

    pub(in crate::engine) fn decoded_for_reading(
        &self,
        keys: &str,
        syllables: &[String],
    ) -> Option<EngineDecoded> {
        let mut decoded = self.decode(keys)?;
        if let EngineDecoded::Shuangpin(ref mut d) = decoded
            && let Some(units) = self.selected_units(d, syllables)
        {
            *d = Decoded::new(units, d.tail().to_owned());
        }
        Some(decoded)
    }

    pub(in crate::engine) fn adopts_equivalence(&self, syllables: &[String]) -> bool {
        let Some(layout) = self
            .shuangpin
            .as_ref()
            .filter(|layout| layout.has_equivalences())
        else {
            return false;
        };
        let decoded = layout.decode_fuzzy(self.composition.scope(), self.fuzzy);
        self.selected_units(&decoded, syllables).is_some()
    }

    /// 只替换实际采用的合法派生位置，其他模糊音/残缺输入仍按原条件评分。
    pub(in crate::engine) fn scoring_keys<'a>(
        &self,
        keys: &'a str,
        syllables: &[String],
    ) -> Cow<'a, str> {
        let Some(layout) = self
            .shuangpin
            .as_ref()
            .filter(|layout| layout.has_equivalences())
        else {
            return Cow::Borrowed(keys);
        };
        let decoded = layout.decode_fuzzy(self.composition.scope(), self.fuzzy);
        let Some(selected) = self.selected_units(&decoded, syllables) else {
            return Cow::Borrowed(keys);
        };
        let mut original = String::new();
        let mut resolved = String::new();
        for (before, after) in decoded.units().iter().zip(&selected) {
            if before.is_separator() {
                continue;
            }
            original.push_str(&before.pinyin);
            resolved.push_str(&after.pinyin);
            if original == keys {
                return Cow::Owned(resolved);
            }
        }
        Cow::Borrowed(keys)
    }
}
