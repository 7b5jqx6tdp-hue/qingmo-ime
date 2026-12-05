//! 等待并击时先建立真实 marked text；结算由原有 refresh／commit 替换，取消恢复引擎原文。

use super::ChordState;
use crate::host::Host;
use crate::imk::TextClient;
use std::cell::RefCell;

/// 应用内的稳定预编辑与窗口顶部可以使用不同显示，等待并击时沿用应用内版本。
pub(super) fn stable(host: &Host) -> (String, usize) {
    host.engine.shuangpin_key_preedit().unwrap_or_else(|| {
        host.session.preedit.as_ref().map_or_else(
            || {
                let raw = host.engine.raw_preedit();
                let cursor = raw.text[..raw.cursor_bytes].chars().count();
                (raw.text, cursor)
            },
            |preedit| (preedit.text(), preedit.cursor),
        )
    })
}

pub(super) fn pending(
    state: &RefCell<ChordState>,
    client: TextClient<'_>,
    stable: &str,
    raw: &str,
) {
    // 同步 IMK RPC 可能服务嵌套 run loop；不能让超时结算重入尚未完成的预编辑写入。
    // 借用在跨进程调用前释放，调用方在返回后再为仍有效的组安排计时器。
    state.borrow_mut().stop_timer();
    let marked = format!("{stable}{raw}");
    client.set_marked_text(&marked, marked.chars().count());
}

pub(super) fn restore(client: TextClient<'_>, stable: &str, cursor: usize, inline: bool) {
    if inline {
        client.set_marked_text(stable, cursor);
    } else {
        client.set_marked_text("", 0);
    }
}

#[cfg(test)]
mod tests;
