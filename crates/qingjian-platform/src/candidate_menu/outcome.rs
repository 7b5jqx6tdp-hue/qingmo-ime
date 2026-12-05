//! 菜单操作后的提示与配置刷新标记。
#[derive(Debug, Clone)]
pub struct ActionOutcome {
    pub notice: String,

    pub phrases_changed: bool,
}
