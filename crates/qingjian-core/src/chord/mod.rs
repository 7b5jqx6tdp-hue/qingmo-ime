//! 墨奇镜像双拼并击：按物理键的按下／松开收集一组，转换后继续使用原双拼引擎。

mod action;
mod composer;
mod finish;
mod groups;
mod mapping;
mod stroke;
mod timed;

pub use action::Action;
pub use composer::Composer;
pub use finish::FinishMode;
pub use stroke::Stroke;
pub use timed::TimedComposer;

#[cfg(test)]
mod tests;
