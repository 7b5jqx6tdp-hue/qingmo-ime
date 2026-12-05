//! 两条反馈的有界队列；新条挤开当前条，已经退场的旧条立即释放槽位。

use super::toast::Toast;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Timeline {
    pub entries: Vec<Toast>,
}

impl Timeline {
    pub fn prune(&mut self, now: Instant, animate: bool) {
        self.entries
            .retain(|entry| !entry.expired(now) && (animate || !entry.is_retiring()));
    }

    pub fn push(&mut self, now: Instant, duration: Duration, animate: bool) -> usize {
        self.prune(now, animate);
        self.entries.retain(|entry| animate && !entry.is_retiring());
        for entry in &mut self.entries {
            entry.retire(now);
        }
        let slot = usize::from(self.entries.iter().any(|entry| entry.slot == 0));
        self.entries.push(Toast::new(slot, now, duration));
        slot
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rapid_triggers_never_accumulate_more_than_two_feedbacks() {
        let now = Instant::now();
        let mut timeline = Timeline::default();
        for index in 0..50 {
            timeline.push(
                now + Duration::from_millis(index * 20),
                Duration::from_millis(650),
                true,
            );
            assert!(timeline.entries.len() <= 2);
            let slots: std::collections::HashSet<_> =
                timeline.entries.iter().map(|e| e.slot).collect();
            assert_eq!(slots.len(), timeline.entries.len());
        }
        timeline.prune(now + Duration::from_secs(2), true);
        assert!(timeline.entries.is_empty());
    }

    #[test]
    fn reduced_motion_replaces_the_previous_feedback_without_movement() {
        let now = Instant::now();
        let mut timeline = Timeline::default();
        timeline.push(now, Duration::from_millis(650), true);
        timeline.push(
            now + Duration::from_millis(200),
            Duration::from_millis(650),
            false,
        );
        assert_eq!(timeline.entries.len(), 1);
        assert_eq!(
            timeline.entries[0].pose(now + Duration::from_millis(300), false),
            (1.0, 0.0, 1.0)
        );
    }
}
