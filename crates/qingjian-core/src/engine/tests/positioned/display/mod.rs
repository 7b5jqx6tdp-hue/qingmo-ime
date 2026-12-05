//! 定位显示与宿主预编辑隔离的回归。

mod hints;
mod preedit;

use crate::Engine;

fn window(e: &Engine) -> (String, usize) {
    let (segments, cursor) = e.positioned_aux_preedit(None).unwrap();
    (segments.iter().map(|s| s.text.as_str()).collect(), cursor)
}
