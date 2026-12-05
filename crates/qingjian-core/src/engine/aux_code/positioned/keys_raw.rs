//! 反序列化时一次校验三个菜单键，避免冲突被静默忽略。
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(default)]
pub(super) struct RawPositionedKeys {
    pub positioned_aux_locate: char,

    pub positioned_aux_remove: char,

    pub positioned_aux_clear: char,
}
impl Default for RawPositionedKeys {
    fn default() -> Self {
        Self {
            positioned_aux_locate: 'p',
            positioned_aux_remove: 'd',
            positioned_aux_clear: 'c',
        }
    }
}
