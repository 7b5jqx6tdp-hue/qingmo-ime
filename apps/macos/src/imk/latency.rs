//! 只记录慢阶段及耗时，不记录输入正文、拼音或按键码。

use std::time::{Duration, Instant};

pub(crate) struct LatencySpan {
    phase: &'static str,

    started: Instant,
}

impl LatencySpan {
    pub fn new(phase: &'static str) -> Self {
        Self {
            phase,
            started: Instant::now(),
        }
    }
}

impl Drop for LatencySpan {
    fn drop(&mut self) {
        let elapsed = self.started.elapsed();
        if elapsed >= Duration::from_millis(50) {
            tracing::warn!(phase = self.phase, ms = elapsed.as_millis(), "输入链慢阶段");
        }
    }
}
