//! 有明确范围与读数的原生百分比滑块，松开后保存并应用。
use super::{
    Setting,
    controls::{caption, small_label},
    layout::{CONTROL_X, LABEL_WIDTH, Layout, PAGE_PADDING, ROW_HEIGHT},
    target::PreferencesTarget,
};
use objc2::{MainThreadMarker, rc::Retained, sel};
use objc2_app_kit::{NSSlider, NSTextField};
use objc2_foundation::{NSRect, NSString};
pub struct PercentControl {
    slider: Retained<NSSlider>,

    value: Retained<NSTextField>,
}
impl PercentControl {
    pub fn build(
        layout: &mut Layout,
        mtm: MainThreadMarker,
        title: &str,
        min: f64,
        max: f64,
        setting: Setting,
        target: &PreferencesTarget,
    ) -> Self {
        let slider = NSSlider::initWithFrame(mtm.alloc(), NSRect::ZERO);
        slider.setToolTip(Some(&NSString::from_str(title)));
        slider.setMinValue(min);
        slider.setMaxValue(max);
        slider.setContinuous(false);
        slider.setTag(setting.tag());
        unsafe {
            slider.setTarget(Some(target));
            slider.setAction(Some(sel!(changed:)));
        }
        let label = caption(mtm, title);
        let value = small_label(mtm, "100%");
        layout.place(&label, PAGE_PADDING, LABEL_WIDTH, ROW_HEIGHT);
        layout.place(
            &slider,
            CONTROL_X,
            layout.control_width() - 65.0,
            ROW_HEIGHT,
        );
        layout.place(
            &value,
            CONTROL_X + layout.control_width() - 55.0,
            55.0,
            ROW_HEIGHT,
        );
        layout.next_row(ROW_HEIGHT);
        Self { slider, value }
    }
    pub fn sync(&self, value: u8, enabled: bool) {
        self.slider.setDoubleValue(f64::from(value));
        self.slider.setEnabled(enabled);
        self.value
            .setStringValue(&NSString::from_str(&format!("{value}%")));
    }
}
