//! 反馈浮窗优先放候选框右上方；为旧条上移留空间，避开光标和屏幕边缘。

use objc2_foundation::{NSPoint, NSRect, NSSize};

pub(super) fn place(
    size: NSSize,
    candidate: NSRect,
    caret: NSRect,
    screen: NSRect,
) -> Option<NSRect> {
    let gap = 8.0;
    let pop_margin = size.width * 0.02 + 1.0;
    let min_x = screen.origin.x + pop_margin;
    let max_x = screen.origin.x + screen.size.width - size.width;
    if max_x < min_x || size.height + 30.0 > screen.size.height {
        return None;
    }
    let right = candidate.origin.x + candidate.size.width;
    let top = candidate.origin.y + candidate.size.height;
    let aligned_x = (right - size.width).clamp(min_x, max_x);
    let choices = [
        NSPoint::new(aligned_x, top + gap),
        NSPoint::new(right + gap, top - size.height - 24.0),
        NSPoint::new(
            candidate.origin.x - gap - size.width,
            top - size.height - 24.0,
        ),
        NSPoint::new(aligned_x, candidate.origin.y - gap - size.height - 24.0),
    ];
    choices.into_iter().find_map(|origin| {
        let rack = NSRect::new(
            NSPoint::new(origin.x - pop_margin, origin.y - 6.0),
            NSSize::new(size.width + pop_margin, size.height + 30.0),
        );
        (rack.origin.x >= screen.origin.x
            && rack.origin.y >= screen.origin.y
            && rack.origin.x + rack.size.width <= screen.origin.x + screen.size.width
            && rack.origin.y + rack.size.height <= screen.origin.y + screen.size.height
            && !overlaps(rack, caret)
            && !overlaps(rack, candidate))
        .then_some(NSRect::new(origin, size))
    })
}

fn overlaps(a: NSRect, b: NSRect) -> bool {
    a.origin.x < b.origin.x + b.size.width.max(2.0)
        && a.origin.x + a.size.width > b.origin.x
        && a.origin.y < b.origin.y + b.size.height
        && a.origin.y + a.size.height > b.origin.y
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
    }

    #[test]
    fn feedback_and_its_pushed_history_stay_on_screen_and_outside_input() {
        let screen = rect(0.0, 0.0, 800.0, 600.0);
        for candidate in [
            rect(100.0, 200.0, 220.0, 160.0),
            rect(580.0, 410.0, 220.0, 170.0),
            rect(0.0, 10.0, 200.0, 200.0),
        ] {
            let caret = rect(
                candidate.origin.x,
                candidate.origin.y + candidate.size.height + 4.0,
                2.0,
                20.0,
            );
            let placed = place(NSSize::new(130.0, 28.0), candidate, caret, screen).unwrap();
            let rack = NSRect::new(placed.origin, NSSize::new(130.0, 52.0));
            assert!(!overlaps(rack, caret));
            assert!(!overlaps(rack, candidate));
            assert!(rack.origin.y + rack.size.height <= 600.0);
            assert!(rack.origin.x + rack.size.width <= 800.0);
        }
        assert!(
            place(
                NSSize::new(130.0, 28.0),
                rect(0.0, 0.0, 20.0, 20.0),
                NSRect::ZERO,
                rect(0.0, 0.0, 50.0, 30.0)
            )
            .is_none()
        );
    }
}
