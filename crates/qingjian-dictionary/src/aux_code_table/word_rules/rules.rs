//! 按词长选择公式并限制组合数量。

use super::formula::Formula;
use crate::error::DictionaryError;
const MAX_DERIVED: usize = 16;

/// 一套方案的词码规则，按词长取公式；没写规则就不推导，码表里没有的词没有码。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WordRules {
    /// 按词长升序；最长的那条也管更长的词。
    rules: Vec<(usize, Formula)>,
}

impl WordRules {
    /// `(词长, 公式)` 读成规则。词长从 2 起；公式写错报错，说明是哪一条。
    pub fn parse<'a>(
        rules: impl IntoIterator<Item = (usize, &'a str)>,
    ) -> Result<Self, DictionaryError> {
        let mut parsed = Vec::new();
        for (length, text) in rules {
            if length < 2 {
                return Err(DictionaryError::InvalidWordRule(format!(
                    "{length} = {text:?}"
                )));
            }
            let formula = Formula::parse(text)
                .ok_or_else(|| DictionaryError::InvalidWordRule(format!("{length} = {text:?}")))?;
            parsed.push((length, formula));
        }
        parsed.sort_by_key(|(length, _)| *length);
        parsed.dedup_by_key(|(length, _)| *length);
        Ok(Self { rules: parsed })
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// 由各字的码拼出 `word` 的码，按各字码的先后组合，最多 [`MAX_DERIVED`] 条。
    /// 没有适用的公式、有字没有码时为空。
    pub(in crate::aux_code_table) fn derive<'a>(
        &self,
        word: &str,
        codes_of: impl Fn(&str) -> Vec<&'a str>,
    ) -> Vec<String> {
        let chars: Vec<&str> = word
            .char_indices()
            .map(|(start, c)| &word[start..start + c.len_utf8()])
            .collect();
        let Some(formula) = self.formula(chars.len()) else {
            return Vec::new();
        };
        let per_char: Vec<Vec<&str>> = chars
            .iter()
            .map(|c| {
                let mut codes = codes_of(c);
                codes.truncate(MAX_DERIVED);
                codes
            })
            .collect();
        if per_char.iter().any(Vec::is_empty) {
            return Vec::new();
        }
        let mut derived = Vec::new();
        let mut choice = vec![0; per_char.len()];
        loop {
            let picked: Vec<&str> = choice.iter().zip(&per_char).map(|(i, c)| c[*i]).collect();
            if let Some(code) = formula.apply(&picked)
                && !derived.contains(&code)
            {
                derived.push(code);
                if derived.len() == MAX_DERIVED {
                    break;
                }
            }
            if !advance(&mut choice, &per_char) {
                break;
            }
        }
        derived
    }

    fn formula(&self, length: usize) -> Option<&Formula> {
        self.rules
            .iter()
            .rev()
            .find(|(min, _)| *min <= length)
            .map(|(_, formula)| formula)
    }
}

/// 组合计数往后走一步（末位先动）；走完了返回 `false`。
fn advance(choice: &mut [usize], options: &[Vec<&str>]) -> bool {
    for (slot, options) in choice.iter_mut().zip(options).rev() {
        *slot += 1;
        if *slot < options.len() {
            return true;
        }
        *slot = 0;
    }
    false
}
