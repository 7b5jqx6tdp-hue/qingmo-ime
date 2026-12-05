//! 旧输入串兼容计数；三十天衰减仅服务旧格式、五笔与回退，不参与中文主评分。

use std::time::{SystemTime, UNIX_EPOCH};

/// 三十天不用，同输入偏好减半；不删除原始记录，迁移时也保留旧表。
const HALF_LIFE_DAYS: f64 = 30.0;

#[derive(Debug, Clone)]
pub(super) struct Choice {
    pub count: u32,

    pub last_used: u64,
}

impl Choice {
    pub fn new(count: u32, last_used: u64) -> Self {
        Self { count, last_used }
    }

    pub fn effective(&self, day: u64) -> u32 {
        let age = day.saturating_sub(self.last_used) as f64;
        (f64::from(self.count) * 2_f64.powf(-age / HALF_LIFE_DAYS)).round() as u32
    }

    pub fn record(&mut self, day: u64) {
        self.count = self.effective(day).saturating_add(1);
        self.last_used = day.max(self.last_used);
    }
}

pub(super) fn today() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86_400
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_choices_cool_down_and_are_not_revived_by_one_new_choice() {
        let mut choice = Choice::new(16, 100);
        assert_eq!(choice.effective(130), 8);
        assert_eq!(choice.effective(220), 1);
        choice.record(220);
        assert_eq!(choice.count, 2);
        assert_eq!(choice.effective(220), 2);
        assert_eq!(choice.effective(219), 2);
    }

    #[test]
    fn dated_choices_round_trip_and_forgetting_removes_their_influence() {
        use crate::FrequencyLearner;
        use qingjian_core::Learner;

        let dir = std::env::temp_dir().join(format!("qingmo-dated-choice-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("user.tsv");
        std::fs::write(
            dir.join("user-choices.tsv"),
            format!("ba\t吧\t16\t{}\n", today() - 90),
        )
        .unwrap();
        let mut learner = FrequencyLearner::from_path(&path).unwrap();
        assert_eq!(learner.choice_weight("ba", "吧"), 2);
        learner.record_choice("ba", "吧");
        learner.flush();
        let mut restored = FrequencyLearner::from_path(&path).unwrap();
        assert_eq!(restored.choice_weight("ba", "吧"), 3);
        restored.forget("吧");
        restored.flush();
        assert_eq!(
            FrequencyLearner::from_path(&path)
                .unwrap()
                .choice_weight("ba", "吧"),
            0
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
