//! 双拼句中定位辅码：输入事务、原键锚点和硬约束查询。
mod constraint;
mod display;
mod editing;
mod filter;
mod hints;
mod input;
mod keys;
mod keys_raw;
mod matching;
mod stage;
mod state;
mod view;
pub(in crate::engine) use filter::PositionFilter;

pub use constraint::LocalAuxConstraint;
pub use keys::PositionedAuxKeys;
pub(in crate::engine) use stage::PositionedStage;
pub(in crate::engine) use state::PositionedState;
pub use view::PositionedAuxView;

mod evidence;
mod reporting;
pub use evidence::PositionedAuxEvidence;
