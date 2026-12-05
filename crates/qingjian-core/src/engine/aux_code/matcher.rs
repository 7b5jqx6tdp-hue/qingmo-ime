//! 单次查询共用的单字辅码缓存；先匹配某字完整前缀，再匹配不同字的有序首码。

use super::matched_char::MatchedChar;
use crate::engine::Engine;
use std::borrow::Cow;
use std::collections::HashMap;

type CharCode<'a> = (Cow<'a, str>, Option<&'a str>);

pub(super) struct Matcher<'a> {
    engine: &'a Engine,

    cache: HashMap<(char, &'a str), Option<CharCode<'a>>>,
}

impl<'a> Matcher<'a> {
    pub fn new(engine: &'a Engine) -> Self {
        Self {
            engine,
            cache: HashMap::new(),
        }
    }

    pub fn character(&mut self, ch: char, prefix: &'a str) -> Option<CharCode<'a>> {
        self.cache
            .entry((ch, prefix))
            .or_insert_with(|| self.engine.matching_code(&ch.to_string(), prefix))
            .clone()
    }

    pub fn matches(
        &mut self,
        chars: &[char],
        prefix: &'a str,
        positions: Option<&[usize]>,
    ) -> Option<Vec<MatchedChar<'a>>> {
        let selected = |position: &usize| positions.is_none_or(|p| p.contains(position));
        for (_, &ch) in chars.iter().enumerate().filter(|(p, _)| selected(p)) {
            if let Some((code, hint)) = self.character(ch, prefix) {
                return Some(vec![MatchedChar { ch, code, hint }]);
            }
        }
        // 不截断用户输入：长辅码也全部参与匹配，不悄悄忽略第三位及以后的码。
        if prefix.len() < 2 || !prefix.is_ascii() {
            return None;
        }
        let mut hits = Vec::new();
        for (_, &ch) in chars.iter().enumerate().filter(|(p, _)| selected(p)) {
            let offset = hits.len();
            if let Some((code, hint)) = self.character(ch, &prefix[offset..offset + 1]) {
                hits.push(MatchedChar { ch, code, hint });
                if hits.len() == prefix.len() {
                    return Some(hits);
                }
            }
        }
        None
    }
}
