//! 单次查询共享的对齐与码表命中缓存，避免逐词重新解码原始双拼。
use crate::engine::Engine;
use crate::sentence::SpanConstraint;
use std::cell::RefCell;
use std::collections::HashMap;

pub(in crate::engine) struct PositionFilter<'a> {
    engine: &'a Engine,

    constraints: Vec<(usize, String)>,

    matched: RefCell<HashMap<(char, String), bool>>,
}

impl<'a> PositionFilter<'a> {
    pub fn new(engine: &'a Engine) -> Self {
        let constraints = if engine.has_positioned_aux() {
            let units = engine.positioned_units();
            engine
                .positioned_aux_constraints()
                .into_iter()
                .filter_map(|c| {
                    units
                        .iter()
                        .position(|s| *s == c.input_span)
                        .map(|i| (i, c.prefix))
                })
                .collect()
        } else {
            Vec::new()
        };
        Self {
            engine,
            constraints,
            matched: RefCell::new(HashMap::new()),
        }
    }

    pub fn covers(&self, syllables: usize) -> bool {
        self.constraints.iter().all(|(i, _)| *i < syllables)
    }

    pub fn word(&self, start: usize, text: &str, syllables: usize) -> bool {
        let mut chars = None;
        for (index, prefix) in &self.constraints {
            if *index < start || *index >= start + syllables {
                continue;
            }
            let chars = chars.get_or_insert_with(|| text.chars().collect::<Vec<_>>());
            if chars.len() != syllables {
                return false;
            }
            let ch = chars[*index - start];
            let key = (ch, prefix.clone());
            let cached = self.matched.borrow().get(&key).copied();
            let matches = cached.unwrap_or_else(|| {
                let mut buf = [0; 4];
                let matches = self.engine.aux_codes.iter().any(|table| {
                    table
                        .code_with_prefix(ch.encode_utf8(&mut buf), prefix)
                        .is_some()
                });
                self.matched.borrow_mut().insert(key, matches);
                matches
            });
            if !matches {
                return false;
            }
        }
        true
    }
}

impl SpanConstraint for PositionFilter<'_> {
    fn signature(&self, start: usize, end: usize) -> String {
        let mut signature = String::new();
        for (index, prefix) in &self.constraints {
            if (start..end).contains(index) {
                signature.push_str(&format!("|@{}:{}", index - start, prefix));
            }
        }
        signature
    }
    fn accepts(&self, start: usize, text: &str, pinyin: &str) -> bool {
        self.word(start, text, pinyin.split_whitespace().count())
    }
}
