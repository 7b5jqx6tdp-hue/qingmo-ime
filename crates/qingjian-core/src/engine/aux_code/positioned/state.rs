//! 每个输入会话独立的约束与未确认事务，不包含全局配置。
use super::{LocalAuxConstraint, PositionedStage};

#[derive(Debug, Clone, Default)]
pub(in crate::engine) struct PositionedState {
    pub configuration: u64,

    pub saved: Vec<LocalAuxConstraint>,

    pub stage: Option<PositionedStage>,

    pub message: Option<String>,
}
