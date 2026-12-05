//! 不学习的默认实现。

use super::Learner;
use crate::candidate::Candidate;

/// 不学习。
#[derive(Debug, Clone, Copy, Default)]
pub struct NoLearner;

impl Learner for NoLearner {
    fn record(&mut self, _candidate: &Candidate) {}

    fn weight(&self, _text: &str) -> u32 {
        0
    }
}
