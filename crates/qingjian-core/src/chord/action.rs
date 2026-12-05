//! 收集一次按键后，壳需要等待、提交一组，或把事件交回原路径。

use super::Stroke;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Pass,

    Pending,

    Consumed,

    Emit(Stroke),
}
