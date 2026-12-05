//! RIME Developers，BSD-3-Clause；转写 librime 7bc3fb0 的 algo/dynamics.h。
//! 动态词频的数学定义只保留在这里，落盘与确认事件不参与计算。

/// 在逻辑 tick `now` 更新近期活跃度；正向确认的增量为次数，成分更新为 0.1。
pub fn advance(increment: f64, now: u64, previous: f64, last: u64) -> f64 {
    increment + previous * ((last as f64 - now as f64) / 200.0).exp()
}

/// 上游 formula_p；`usage` 是累计确认次数除以当前逻辑 tick。
pub fn probability(base: f64, usage: f64, tick: u64, activity: f64) -> f64 {
    let scale = 1.0 / (1.0 - (-0.005_f64).exp());
    let mixed = base - (base - usage) * (1.0 - (-(tick as f64) / 10_000.0).exp()).powi(10);
    if activity < 20.0 {
        mixed + (0.5 - mixed) * (activity / scale)
    } else {
        mixed + (1.0 - mixed) * (4.0_f64.powf(activity / scale) - 1.0) / 3.0
    }
}

/// Rime 的系统词查词权重：原始权重取对数，再扣 log(1e8)。
pub fn system_weight(frequency: u32) -> f64 {
    let frequency = if frequency == 0 {
        f64::EPSILON
    } else {
        f64::from(frequency)
    };
    frequency.ln() - 100_000_000.0_f64.ln()
}

/// Grammar 缺失时的每词路径代价，来自 librime gear/grammar.h。
pub const GRAMMAR_FALLBACK: f64 = -13.815_510_557_964_274;
