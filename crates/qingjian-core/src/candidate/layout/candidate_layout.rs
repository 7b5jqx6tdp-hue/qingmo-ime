//! 普通候选与云端词的分页；emoji 连续放在页尾，符号面板保留原始顺序。

use std::collections::VecDeque;

use super::super::{Candidate, CandidateKind};
use super::Cell;

/// 本地候选 + 云端词的分页排布。普通字词在前，emoji 是每页最多三个的连续尾段。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CandidateLayout {
    /// 本地候选，顺序就是 Engine 排好的顺序。
    local: Vec<Candidate>,

    /// 已到的云端词（≤ 槽位数，与本地候选去过重）。
    cloud: Vec<Candidate>,

    /// 每页几格。
    page_size: usize,

    /// 配置的云端槽位数；0 表示不要云端词。
    slots: usize,

    /// 普通候选启用页尾 emoji；独立符号面板按分类原序显示。
    page_tail_emoji: bool,
}

impl CandidateLayout {
    pub fn new(local: Vec<Candidate>, page_size: usize, slots: usize) -> Self {
        Self {
            local,
            cloud: Vec::new(),
            page_size: page_size.max(1),
            slots,
            page_tail_emoji: true,
        }
    }

    /// 符号面板不套用普通候选的 emoji 配额与位置规则。
    pub fn for_panel(items: Vec<Candidate>, columns: usize) -> Self {
        Self {
            page_tail_emoji: false,
            ..Self::new(items, columns, 0)
        }
    }

    pub fn page_size(&self) -> usize {
        self.page_size
    }

    pub fn local(&self) -> &[Candidate] {
        &self.local
    }

    pub fn cloud(&self) -> &[Candidate] {
        &self.cloud
    }

    /// 第一页最多给云端几格：保留首个本地词、固定短语与页尾 emoji；问字模式整页给云端。
    pub fn capacity(&self) -> usize {
        if self.local.is_empty() {
            self.page_size
        } else {
            let fixed = self
                .local
                .iter()
                .filter_map(|c| match c.kind {
                    CandidateKind::Custom(n) => Some(n),
                    _ => None,
                })
                .max()
                .unwrap_or(1);
            let emoji = self
                .cells_without_cloud()
                .iter()
                .take(self.page_size)
                .filter(|cell| {
                    cell.candidate()
                        .is_some_and(|c| c.kind == CandidateKind::Emoji)
                })
                .count();
            self.slots
                .min(self.page_size.saturating_sub(fixed.max(1) + emoji))
        }
    }

    /// 云端词可能影响的最早格子；壳在高亮进入这段后不再插入异步结果。
    pub fn cloud_insertion_start(&self) -> usize {
        let cells = self.cells_without_cloud();
        let first = &cells[..cells.len().min(self.page_size)];
        let emoji = first
            .iter()
            .filter(|cell| {
                cell.candidate()
                    .is_some_and(|c| c.kind == CandidateKind::Emoji)
            })
            .count();
        first
            .len()
            .saturating_sub(emoji)
            .min(self.page_size.saturating_sub(emoji + self.capacity()))
    }

    /// 云端词与本地候选去重后填进第一页（emoji 之前），多出来的丢掉。返回填进去的条数。
    pub fn set_cloud(&mut self, words: Vec<Candidate>) -> usize {
        self.cloud.clear();
        let capacity = self.capacity();
        for mut word in words {
            if self.cloud.len() >= capacity
                || self.local.iter().any(|c| c.text == word.text)
                || self.cloud.iter().any(|c| c.text == word.text)
            {
                continue;
            }
            word.kind = CandidateKind::Cloud;
            self.cloud.push(word);
        }
        self.cloud.len()
    }

    /// 本地格数包含最大固定位置之前的空格。
    fn local_len(&self) -> usize {
        self.local
            .iter()
            .filter_map(|c| match c.kind {
                CandidateKind::Custom(position) => Some(position),
                _ => None,
            })
            .max()
            .unwrap_or(0)
            .max(self.local.len())
    }

    /// 真实本地候选按固定位置放置，其余候选依次填入空格。
    fn local_cells(&self) -> Vec<Cell<'_>> {
        let mut cells = vec![Cell::Empty; self.local_len()];
        for candidate in &self.local {
            if let CandidateKind::Custom(position) = candidate.kind
                && let Some(cell) = position.checked_sub(1).and_then(|i| cells.get_mut(i))
            {
                *cell = Cell::Local(candidate);
            }
        }
        let mut normal = self
            .local
            .iter()
            .filter(|c| !matches!(c.kind, CandidateKind::Custom(_)));
        for cell in &mut cells {
            if matches!(cell, Cell::Empty)
                && let Some(candidate) = normal.next()
            {
                *cell = Cell::Local(candidate);
            }
        }
        cells
    }

    fn cells_without_cloud(&self) -> Vec<Cell<'_>> {
        if self.page_tail_emoji && self.local.iter().any(|c| c.kind == CandidateKind::Emoji) {
            self.emoji_cells(&[])
        } else {
            self.local_cells()
        }
    }

    /// 全部格子按索引顺序排开；空位只属于布局。
    pub fn cells(&self) -> Vec<Cell<'_>> {
        if self.page_tail_emoji && self.local.iter().any(|c| c.kind == CandidateKind::Emoji) {
            return self.emoji_cells(&self.cloud);
        }
        let mut cells = self.local_cells();
        let first = cells.len().min(self.page_size - self.cloud.len());
        cells.splice(first..first, self.cloud.iter().map(Cell::Cloud));
        cells
    }

    /// 固定短语占住页尾时，emoji 顺延到下一页，仍保留全部字词与固定位置。
    fn emoji_cells<'a>(&'a self, cloud: &'a [Candidate]) -> Vec<Cell<'a>> {
        let mut words: VecDeque<_> = self
            .local
            .iter()
            .filter(|c| !matches!(c.kind, CandidateKind::Emoji | CandidateKind::Custom(_)))
            .collect();
        let mut emoji: VecDeque<_> = self
            .local
            .iter()
            .filter(|c| c.kind == CandidateKind::Emoji)
            .collect();
        let fixed: Vec<_> = self
            .local
            .iter()
            .filter_map(|c| match c.kind {
                CandidateKind::Custom(position) => Some((position, c)),
                _ => None,
            })
            .collect();
        let last_fixed = fixed
            .iter()
            .map(|(position, _)| *position)
            .max()
            .unwrap_or(0);
        let mut cells = Vec::with_capacity(self.local_len() + cloud.len());
        loop {
            let start = cells.len();
            let pending_fixed = fixed
                .iter()
                .filter(|(position, _)| *position > start)
                .count();
            let cloud = if start == 0 { cloud } else { &[] };
            let remaining = (words.len() + pending_fixed).max(last_fixed.saturating_sub(start))
                + cloud.len()
                + emoji.len().min(3);
            let length = remaining.min(self.page_size);
            if length == 0 {
                break;
            }
            let mut page = vec![Cell::Empty; length];
            let mut fixed_end = 0;
            for &(position, candidate) in &fixed {
                if position > start && position <= start + length {
                    let offset = position - start - 1;
                    page[offset] = Cell::Local(candidate);
                    fixed_end = fixed_end.max(offset + 1);
                }
            }
            // 字词至少保留一格；云端词在 emoji 前，固定短语所在格不能挪动。
            let word_slot = usize::from(!words.is_empty());
            let count = emoji
                .len()
                .min(3)
                .min(length.saturating_sub(fixed_end + cloud.len()))
                .min(length.saturating_sub(word_slot + cloud.len()));
            let cloud_start = length - count - cloud.len();
            for cell in &mut page[..cloud_start] {
                if matches!(cell, Cell::Empty)
                    && let Some(word) = words.pop_front()
                {
                    *cell = Cell::Local(word);
                }
            }
            for (cell, candidate) in page[cloud_start..].iter_mut().zip(cloud) {
                *cell = Cell::Cloud(candidate);
            }
            for cell in &mut page[length - count..] {
                *cell = Cell::Local(emoji.pop_front().unwrap());
            }
            cells.extend(page);
        }
        cells
    }

    pub fn len(&self) -> usize {
        if self.page_tail_emoji && self.local.iter().any(|c| c.kind == CandidateKind::Emoji) {
            self.cells().len()
        } else {
            self.local_len() + self.cloud.len()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn pages(&self) -> usize {
        self.len().div_ceil(self.page_size)
    }

    /// 第 `index` 格的候选；越界返回 `None`。
    pub fn candidate(&self, index: usize) -> Option<&Candidate> {
        self.cells().get(index).and_then(|cell| cell.candidate())
    }

    /// 第 `page` 页的格子。
    pub fn page(&self, page: usize) -> Vec<Cell<'_>> {
        self.cells()
            .into_iter()
            .skip(page * self.page_size)
            .take(self.page_size)
            .collect()
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
