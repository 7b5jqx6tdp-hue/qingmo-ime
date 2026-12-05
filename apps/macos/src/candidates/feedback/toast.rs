//! 一条成功反馈的时间曲线：60ms 出现、保持到 250ms，再渐隐；旧条退场不续命。

use std::time::{Duration, Instant};

pub(super) struct Toast {
    pub slot: usize,

    born: Instant,

    duration: Duration,

    retired: Option<(Instant, f64)>,
}

impl Toast {
    pub fn new(slot: usize, now: Instant, duration: Duration) -> Self {
        Self {
            slot,
            born: now,
            duration,
            retired: None,
        }
    }

    pub fn is_retiring(&self) -> bool {
        self.retired.is_some()
    }

    pub fn retire(&mut self, now: Instant) {
        self.retired = Some((now, self.pose(now, true).0 * 0.66));
    }

    pub fn expired(&self, now: Instant) -> bool {
        now >= self.born + self.duration
            || self
                .retired
                .is_some_and(|(start, _)| now >= start + Duration::from_millis(160))
    }

    /// 不透明度、向上的位移、缩放；平台只应用这份显示结果。
    pub fn pose(&self, now: Instant, animate: bool) -> (f64, f64, f64) {
        if self.expired(now) {
            return (0.0, 0.0, 1.0);
        }
        if !animate {
            return (1.0, 0.0, 1.0);
        }
        if let Some((start, alpha)) = self.retired {
            let ms = now.saturating_duration_since(start).as_secs_f64() * 1000.0;
            return (
                alpha * (1.0 - ease(ms / 160.0)),
                24.0 * ease(ms / 120.0),
                1.0,
            );
        }
        let age = now.saturating_duration_since(self.born).as_secs_f64() * 1000.0;
        let total = self.duration.as_secs_f64() * 1000.0;
        let fade = 250.0_f64.min(total * 0.4);
        let alpha = if age < 60.0 {
            ease(age / 60.0)
        } else {
            (1.0 - (age - fade) / (total - fade)).clamp(0.0, 1.0)
        };
        let scale = if age < 60.0 {
            0.97 + 0.05 * ease(age / 60.0)
        } else if age < 100.0 {
            1.02 - 0.02 * ease((age - 60.0) / 40.0)
        } else {
            1.0
        };
        (alpha, -5.0 * (1.0 - ease(age / 60.0)), scale)
    }
}

fn ease(t: f64) -> f64 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn feedback_holds_fades_and_finishes_at_650ms() {
        let start = Instant::now();
        let toast = Toast::new(0, start, Duration::from_millis(650));
        assert_eq!(toast.pose(start, true).0, 0.0);
        assert_eq!(toast.pose(at(start, 60), true).0, 1.0);
        assert_eq!(toast.pose(at(start, 250), true).0, 1.0);
        assert!((toast.pose(at(start, 450), true).0 - 0.5).abs() < 0.001);
        assert!(toast.expired(at(start, 650)));
        assert_eq!(toast.pose(at(start, 650), true).0, 0.0);
    }

    #[test]
    fn pushing_old_feedback_never_extends_its_original_deadline() {
        let start = Instant::now();
        let mut toast = Toast::new(0, start, Duration::from_millis(650));
        toast.retire(at(start, 600));
        assert!(toast.pose(at(start, 640), true).1 > 0.0);
        assert!(toast.expired(at(start, 650)));
        assert_eq!(
            Toast::new(0, start, Duration::from_millis(650)).pose(at(start, 350), false),
            (1.0, 0.0, 1.0)
        );
    }
}
