//! 系统词和用户动态记录共用的词条权重，不混入上下文或路径长度代价。
//! 系统尺度参考 librime 7bc3fb0 的 DictCompiler/DictEntryIterator（BSD-3-Clause）。

use super::dynamics;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntryScore {
    pub system: f64,

    pub user: Option<f64>,
}

impl EntryScore {
    pub fn new(frequency: u32, user: Option<f64>) -> Self {
        Self {
            system: dynamics::system_weight(frequency),
            user,
        }
    }

    pub fn value(self) -> f64 {
        // 用户记录会衰减；系统词仍须保有自己的候选权重，不能随之被降频。
        self.user.map_or(self.system, |user| user.max(self.system))
    }
}

#[cfg(test)]
mod tests {
    use super::EntryScore;

    #[test]
    fn aging_user_history_preserves_the_system_candidate() {
        let entry = EntryScore::new(501216, Some(-12.23));
        assert_eq!(entry.value(), entry.system);
        assert!(entry.value() > EntryScore::new(23785, None).value());
        assert_eq!(EntryScore::new(100, Some(-2.0)).value(), -2.0);
    }
}
