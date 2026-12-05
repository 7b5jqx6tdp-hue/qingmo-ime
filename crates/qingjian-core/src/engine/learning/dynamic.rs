//! RIME Developers，BSD-3-Clause；转写 librime 7bc3fb0 的 UserDictionary::UpdateEntry/CreateDictEntry。
//! 状态与数学定义由 Core 共享，存储由学习 crate 实现。

use crate::ranking::dynamics;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DynamicEntry {
    pub commits: i64,

    pub tick: u64,

    pub activity: f64,
}

impl DynamicEntry {
    pub fn seed(commits: u32, tick: u64) -> Self {
        Self {
            commits: i64::from(commits),
            tick,
            activity: 0.0,
        }
    }

    pub fn update(&mut self, commits: i32, tick: u64) {
        let increment = if commits > 0 {
            self.commits = self
                .commits
                .saturating_abs()
                .saturating_add(i64::from(commits));
            f64::from(commits)
        } else if commits == 0 {
            0.1
        } else {
            self.commits = self.commits.saturating_neg().min(-1);
            0.0
        };
        self.activity = dynamics::advance(increment, tick, self.activity, self.tick);
        self.tick = tick;
    }

    pub fn weight(&self, tick: u64) -> Option<f64> {
        if self.commits < 0 {
            return None;
        }
        let tick = tick.max(1);
        let activity = dynamics::advance(0.0, tick, self.activity, self.tick);
        // 与上游相同，已经衰减到近零的近期记录不再成为用户词候选。
        if self.tick != 0 && activity <= 1e-200 {
            return None;
        }
        Some(
            dynamics::probability(0.0, self.commits as f64 / tick as f64, tick, activity)
                .max(f64::EPSILON)
                .ln(),
        )
    }
}
