//! 候选菜单动作的稳定编号。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandidateAction {
    Pin,
    Unpin,
    Demote,
    Undemote,
    Forget,
}
impl CandidateAction {
    pub const ALL: [Self; 5] = [
        Self::Pin,
        Self::Unpin,
        Self::Demote,
        Self::Undemote,
        Self::Forget,
    ];
    pub fn id(self) -> u32 {
        Self::ALL.iter().position(|a| *a == self).unwrap() as u32 + 1
    }
    pub fn from_id(id: u32) -> Option<Self> {
        Self::ALL.get(id.checked_sub(1)? as usize).copied()
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Pin => "置顶到第一位",
            Self::Unpin => "移除这条自定义短语",
            Self::Demote => "向后移一位",
            Self::Undemote => "恢复原来排序",
            Self::Forget => "删除用户词／清除学习记录",
        }
    }
}
