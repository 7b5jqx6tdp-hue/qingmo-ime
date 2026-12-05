//! 完整读音动态词典与近期学习事务；数学定义复用 Core 的 DynamicEntry。

mod event;
mod migration;
mod persistence;

use event::Event;
use qingjian_core::{DynamicEntry, EntryUpdate};
use std::collections::{BTreeMap, VecDeque};

pub(super) const FILE: &str = "user-dynamics-v1.tsv";

#[derive(Debug, Default)]
pub(super) struct Dynamics {
    pub entries: BTreeMap<(String, String), DynamicEntry>,

    pub tick: u64,

    pub initialized: bool,

    pub dirty: bool,

    pub mapped: usize,

    pub unresolved: usize,

    journal: VecDeque<Event>,

    next_id: u64,
}

impl Dynamics {
    pub fn weight(&self, text: &str, pinyin: &str) -> Option<f64> {
        self.entries
            .get(&(pinyin.to_owned(), text.to_owned()))?
            .weight(self.tick.saturating_add(1))
    }

    pub fn record(&mut self, updates: &[EntryUpdate]) -> Option<u64> {
        let updates: Vec<_> = updates
            .iter()
            .filter(|u| valid(&u.text, &u.pinyin))
            .cloned()
            .collect();
        if updates.is_empty() {
            return None;
        }
        self.next_id = self.next_id.saturating_add(1);
        let event = self.apply(self.next_id, updates);
        self.journal.push_back(event);
        if self.journal.len() > 32 {
            self.journal.pop_front();
        }
        self.initialized = true;
        self.dirty = true;
        Some(self.next_id)
    }

    fn apply(&mut self, id: u64, updates: Vec<EntryUpdate>) -> Event {
        let mut event = Event {
            id,
            tick: self.tick,
            before: BTreeMap::new(),
            updates,
        };
        for update in &event.updates {
            let key = (update.pinyin.clone(), update.text.clone());
            event
                .before
                .entry(key.clone())
                .or_insert_with(|| self.entries.get(&key).copied());
            if update.commits > 0 {
                self.tick = self.tick.saturating_add(1);
            }
            self.entries
                .entry(key)
                .or_insert(DynamicEntry::seed(0, 0))
                .update(update.commits, self.tick);
        }
        event
    }

    pub fn undo(&mut self, id: u64) {
        let Some(index) = self.journal.iter().position(|e| e.id == id) else {
            return;
        };
        // 先回退整个尾段，再按原顺序重放后续事件，保留后来已接受的选择。
        let tail: Vec<_> = self.journal.drain(index..).collect();
        for event in tail.iter().rev() {
            self.tick = event.tick;
            for (key, before) in &event.before {
                match before {
                    Some(entry) => {
                        self.entries.insert(key.clone(), *entry);
                    }
                    None => {
                        self.entries.remove(key);
                    }
                }
            }
        }
        for event in tail.into_iter().skip(1) {
            let replayed = self.apply(event.id, event.updates);
            self.journal.push_back(replayed);
        }
        self.dirty = true;
    }

    pub fn forget(&mut self, text: &str) -> bool {
        let mut changed = false;
        for ((_, word), entry) in &mut self.entries {
            if word == text && entry.commits >= 0 {
                entry.update(-1, self.tick);
                changed = true;
            }
        }
        self.journal.clear();
        self.dirty |= changed;
        changed
    }
}

fn valid(text: &str, pinyin: &str) -> bool {
    EntryUpdate::valid(text, pinyin)
}
