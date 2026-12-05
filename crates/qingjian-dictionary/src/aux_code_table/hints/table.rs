//! 带拆分提示的辅码表；提示按单字和完整编码共同索引，不跨表或跨异码借用。

use std::borrow::Cow;
use std::collections::HashMap;

use super::decomposition::Decomposition;
use crate::{AuxCodeLookup, AuxCodeTable, DictionaryError};

#[derive(Debug)]
pub struct HintedTable {
    table: AuxCodeTable,

    hints: HashMap<String, HashMap<String, Decomposition>>,
}

impl HintedTable {
    pub fn new(table: AuxCodeTable) -> Self {
        Self {
            table,
            hints: HashMap::new(),
        }
    }

    /// TSV 为 `单字\t完整辅码\t首末部件\t完整拆分`。整份校验通过才替换，失败保留原提示。
    pub fn set_hints(&mut self, source: &str) -> Result<usize, DictionaryError> {
        let mut hints: HashMap<String, HashMap<String, Decomposition>> = HashMap::new();
        let mut count = 0;
        for (index, line) in source.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = line.split('\t').collect();
            let error = || DictionaryError::Line {
                line: index + 1,
                reason: "expected a single character, existing code, first-last roots and full decomposition",
            };
            if fields.len() != 4
                || fields[0].chars().count() != 1
                || !self.table.codes_of(fields[0]).any(|code| code == fields[1])
                || fields[2..]
                    .iter()
                    .any(|s| s.is_empty() || s.chars().any(char::is_control))
            {
                return Err(error());
            }
            let entry = Decomposition {
                first_last: fields[2].to_owned(),
                full: fields[3].to_owned(),
            };
            let codes = hints.entry(fields[0].to_owned()).or_default();
            if let Some(previous) = codes.get(fields[1]) {
                if previous != &entry {
                    return Err(DictionaryError::Line {
                        line: index + 1,
                        reason: "conflicting decomposition for the same character and code",
                    });
                }
            } else {
                codes.insert(fields[1].to_owned(), entry);
                count += 1;
            }
        }
        self.hints = hints;
        Ok(count)
    }
}

impl AuxCodeLookup for HintedTable {
    fn code_with_prefix<'a>(&'a self, word: &str, prefix: &str) -> Option<Cow<'a, str>> {
        self.table.code_with_prefix(word, prefix)
    }

    fn codes_of<'a>(&'a self, word: &str) -> Vec<Cow<'a, str>> {
        AuxCodeLookup::codes_of(&self.table, word)
    }

    fn decomposition<'a>(&'a self, word: &str, code: &str, full: bool) -> Option<&'a str> {
        let entry = self.hints.get(word)?.get(code)?;
        Some(if full { &entry.full } else { &entry.first_last })
    }
}
