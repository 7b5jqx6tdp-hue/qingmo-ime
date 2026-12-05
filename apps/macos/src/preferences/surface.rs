//! 设置窗口的纸色与青蓝提示面，保留原生控件。
use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{NSBox, NSBoxType, NSColor, NSTitlePosition};
use objc2_foundation::{NSRect, NSSize};
pub fn color(red: u8, green: u8, blue: u8) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(
        f64::from(red) / 255.0,
        f64::from(green) / 255.0,
        f64::from(blue) / 255.0,
        1.0,
    )
}
pub fn surface(
    mtm: MainThreadMarker,
    frame: NSRect,
    rgb: (u8, u8, u8),
    radius: f64,
) -> Retained<NSBox> {
    let view = NSBox::initWithFrame(mtm.alloc(), frame);
    view.setBoxType(NSBoxType::Custom);
    view.setTitlePosition(NSTitlePosition::NoTitle);
    view.setBorderWidth(0.0);
    view.setCornerRadius(radius);
    view.setContentViewMargins(NSSize::ZERO);
    view.setFillColor(&color(rgb.0, rgb.1, rgb.2));
    view
}
