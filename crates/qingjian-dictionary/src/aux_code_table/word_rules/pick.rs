//! 词码规则中的正向与反向下标。

/// 公式里的一个下标：从前数或从后数，都从 0 起。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pick {
    Front(usize),

    Back(usize),
}

impl Pick {
    pub(super) fn parse(c: char, first: char) -> Option<Self> {
        let offset = (c as u32).checked_sub(first as u32)? as usize;
        match offset {
            0..20 => Some(Self::Front(offset)),
            20..26 => Some(Self::Back(25 - offset)),
            _ => None,
        }
    }

    pub(super) fn get<T: Copy>(self, items: &[T]) -> Option<T> {
        let index = match self {
            Self::Front(index) => index,
            Self::Back(index) => items.len().checked_sub(index + 1)?,
        };
        items.get(index).copied()
    }
}
