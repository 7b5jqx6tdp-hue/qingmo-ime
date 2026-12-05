//! 旧输入串选择的单次种子迁移；不伪造旧表没有记录的 tick 与近期活跃度。

use super::{Dynamics, valid};
use qingjian_core::{DynamicEntry, parser};
use qingjian_dictionary::Dictionary;
use std::collections::{BTreeMap, BTreeSet};

impl Dynamics {
    pub fn seed(
        &mut self,
        dictionaries: &[&Dictionary],
        words: &BTreeMap<String, String>,
        choices: impl Iterator<Item = (String, String, u32)>,
    ) {
        if self.initialized {
            return;
        }
        let choices: Vec<_> = choices.collect();
        if choices.is_empty() {
            self.tick = 1;
            self.initialized = true;
            self.dirty = true;
            return;
        }
        let wanted: BTreeSet<_> = choices.iter().map(|(_, text, _)| text.as_str()).collect();
        let mut readings: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for dictionary in dictionaries {
            for hit in dictionary.entries().filter(|h| wanted.contains(h.text)) {
                if valid(hit.text, hit.pinyin) {
                    readings
                        .entry(hit.text.into())
                        .or_default()
                        .insert(hit.pinyin.into());
                }
            }
        }
        for (text, pinyin) in words {
            if valid(text, pinyin) {
                readings
                    .entry(text.clone())
                    .or_default()
                    .insert(pinyin.clone());
            }
        }
        let mut seeds: BTreeMap<(String, String), u32> = BTreeMap::new();
        for (input, text, count) in choices {
            let matches: Vec<_> = readings
                .get(&text)
                .into_iter()
                .flatten()
                .filter(|pinyin| matches_reading(&input, pinyin))
                .collect();
            if matches.len() == 1 {
                let entry = seeds.entry((matches[0].clone(), text)).or_default();
                *entry = entry.saturating_add(count);
                self.mapped += 1;
            } else {
                self.unresolved += 1;
            }
        }
        self.tick = seeds.values().map(|n| u64::from(*n)).sum::<u64>().max(1);
        for (key, count) in seeds {
            self.entries.insert(key, DynamicEntry::seed(count, 0));
        }
        self.initialized = true;
        self.dirty = true;
        tracing::info!(
            mapped = self.mapped,
            unresolved = self.unresolved,
            tick = self.tick,
            "动态词典种子迁移完成；历史活跃度从零开始"
        );
    }
}

fn matches_reading(input: &str, reading: &str) -> bool {
    if reading.replace(' ', "") == input {
        return true;
    }
    let Ok(segmentations) = parser::segment(input) else {
        return false;
    };
    segmentations.iter().any(|s| {
        let syllables: Vec<_> = reading.split(' ').collect();
        syllables.len() == s.syllables.len()
            && s.syllables.iter().zip(syllables).all(|(typed, full)| {
                if typed.complete {
                    typed.text == full
                } else {
                    full.starts_with(&typed.text)
                }
            })
    })
}
