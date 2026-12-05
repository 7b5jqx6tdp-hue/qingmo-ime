//! 一条词码公式的解析与展开。

use super::pick::Pick;

/// 一条公式：(选字, 选码位) 依次拼起来。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Formula(pub(super) Vec<(Pick, Pick)>);

impl Formula {
    pub(super) fn parse(text: &str) -> Option<Self> {
        let chars: Vec<char> = text.trim().chars().collect();
        if chars.is_empty() || !chars.len().is_multiple_of(2) {
            return None;
        }
        chars
            .chunks(2)
            .map(|pair| Some((Pick::parse(pair[0], 'A')?, Pick::parse(pair[1], 'a')?)))
            .collect::<Option<Vec<_>>>()
            .map(Self)
    }

    /// 按选定的各字的码拼一条；选到的字或码位不存在时拼不出。
    pub(super) fn apply(&self, codes: &[&str]) -> Option<String> {
        self.0
            .iter()
            .map(|(char_pick, code_pick)| {
                let code = char_pick.get(codes)?;
                code_pick.get(code.as_bytes()).map(char::from)
            })
            .collect()
    }
}
