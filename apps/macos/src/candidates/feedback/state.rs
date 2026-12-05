//! 两个点击穿透的位图面板与动画时钟；不读取引擎，也不回调 IMK 客户端。

use super::{place, timeline::Timeline};
use crate::candidates::bounds::ViewBounds;
use crate::candidates::window::{POPUP_MENU_LEVEL, collection_behavior};
use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSImage, NSImageFrameStyle, NSImageScaling, NSImageView, NSPanel,
    NSWindowStyleMask, NSWorkspace,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSTimer};
use std::time::{Duration, Instant};

pub(super) struct State {
    pub enabled: bool,

    pub duration: Duration,

    pub animations: bool,

    pub timer: Option<Retained<NSTimer>>,

    panels: [Retained<NSPanel>; 2],

    images: [Retained<NSImageView>; 2],

    bases: [NSRect; 2],

    timeline: Timeline,

    mtm: MainThreadMarker,
}

impl State {
    pub fn new(mtm: MainThreadMarker) -> Self {
        let (first, first_image) = panel(mtm);
        let (second, second_image) = panel(mtm);
        Self {
            enabled: false,
            duration: Duration::from_millis(650),
            animations: true,
            timer: None,
            panels: [first, second],
            images: [first_image, second_image],
            bases: [NSRect::ZERO; 2],
            timeline: Timeline::default(),
            mtm,
        }
    }

    pub fn animate(&self) -> bool {
        self.animations && !NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
    }

    pub fn show(
        &mut self,
        image: &NSImage,
        bounds: ViewBounds,
        candidate: NSRect,
        caret: NSRect,
        screen: NSRect,
    ) -> bool {
        if !self.enabled {
            return false;
        }
        let Some(content) = place::place(bounds.content.size, candidate, caret, screen) else {
            return false;
        };
        let now = Instant::now();
        let slot = self.timeline.push(now, self.duration, self.animate());
        self.bases[slot] = NSRect::new(
            NSPoint::new(
                content.origin.x - bounds.content.origin.x,
                content.origin.y - bounds.content.origin.y,
            ),
            bounds.size,
        );
        self.images[slot].setImage(Some(image));
        self.tick(now);
        self.panels[slot].orderFrontRegardless();
        // 新全屏 Space 上沿用候选窗的修复方式，不抢前台应用的焦点。
        if !self.panels[slot].isOnActiveSpace() {
            let (panel, view) = panel(self.mtm);
            self.panels[slot].orderOut(None);
            self.panels[slot] = panel;
            self.images[slot] = view;
            self.images[slot].setImage(Some(image));
            self.tick(now);
            self.panels[slot].orderFrontRegardless();
        }
        true
    }

    pub fn tick(&mut self, now: Instant) {
        let _latency = crate::imk::LatencySpan::new("view.feedback_tick");
        let animate = self.animate();
        self.timeline.prune(now, animate);
        for slot in 0..2 {
            let Some(entry) = self
                .timeline
                .entries
                .iter()
                .find(|entry| entry.slot == slot)
            else {
                self.panels[slot].orderOut(None);
                continue;
            };
            let (alpha, up, scale) = entry.pose(now, animate);
            let base = self.bases[slot];
            let size = NSSize::new(base.size.width * scale, base.size.height * scale);
            let origin = NSPoint::new(
                base.origin.x + base.size.width - size.width,
                base.origin.y + up,
            );
            self.panels[slot].setFrame_display(NSRect::new(origin, size), true);
            self.images[slot].setFrame(NSRect::new(NSPoint::ZERO, size));
            self.panels[slot].setAlphaValue(alpha);
        }
        if self.timeline.entries.is_empty() {
            self.stop_timer();
        }
    }

    pub fn stop_timer(&mut self) {
        if let Some(timer) = self.timer.take() {
            timer.invalidate();
        }
    }

    pub fn clear(&mut self) {
        self.stop_timer();
        self.timeline.entries.clear();
        for panel in &self.panels {
            panel.orderOut(None);
        }
    }
}

impl Drop for State {
    fn drop(&mut self) {
        self.clear();
    }
}

fn panel(mtm: MainThreadMarker) -> (Retained<NSPanel>, Retained<NSImageView>) {
    let image = NSImageView::new(mtm);
    image.setImageFrameStyle(NSImageFrameStyle::None);
    image.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        mtm.alloc(),
        NSRect::ZERO,
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(false);
    panel.setIgnoresMouseEvents(true);
    panel.setBecomesKeyOnlyIfNeeded(true);
    panel.setHidesOnDeactivate(false);
    panel.setCollectionBehavior(collection_behavior());
    panel.setLevel(POPUP_MENU_LEVEL + 1);
    panel.setContentView(Some(&image));
    (panel, image)
}
