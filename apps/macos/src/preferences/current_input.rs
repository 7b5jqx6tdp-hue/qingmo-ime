//! 当前输入方式的摘要，名称从实际方案选择项取得。
use super::{
    layout::{Layout, PAGE_PADDING},
    surface::{color, surface},
};
use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{NSBox, NSFont, NSTextField, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use qingjian_platform::Config;
pub struct CurrentInput {
    title: Retained<NSTextField>,

    detail: Retained<NSTextField>,
}
impl CurrentInput {
    pub fn build(layout: &mut Layout, mtm: MainThreadMarker) -> Self {
        let width = layout.inner_width();
        let background: Retained<NSBox> = surface(mtm, NSRect::ZERO, (220, 239, 240), 8.0);
        let content = NSView::initWithFrame(
            mtm.alloc(),
            NSRect::new(NSPoint::ZERO, NSSize::new(width, 88.0)),
        );
        let title = NSTextField::labelWithString(&NSString::from_str("当前输入"), mtm);
        title.setFont(Some(&NSFont::boldSystemFontOfSize(19.0)));
        title.setTextColor(Some(&color(35, 63, 67)));
        title.setFrame(NSRect::new(
            NSPoint::new(20.0, 51.0),
            NSSize::new(width - 40.0, 27.0),
        ));
        let detail = NSTextField::wrappingLabelWithString(&NSString::new(), mtm);
        detail.setFont(Some(&NSFont::systemFontOfSize(13.0)));
        detail.setTextColor(Some(&color(64, 104, 109)));
        detail.setFrame(NSRect::new(
            NSPoint::new(20.0, 8.0),
            NSSize::new(width - 40.0, 39.0),
        ));
        content.addSubview(&title);
        content.addSubview(&detail);
        background.setContentView(Some(&content));
        layout.place(&background, PAGE_PADDING, width, 88.0);
        layout.next_row(88.0);
        Self { title, detail }
    }
    pub fn sync(&self, config: &Config, labels: (String, String, String)) {
        let pinyin = config.general.scheme().is_on();
        let code = config.general.code().is_some();
        let mut names = Vec::new();
        if pinyin {
            names.push(labels.0);
        }
        if code {
            names.push(labels.1);
        }
        self.title.setStringValue(&NSString::from_str(&format!(
            "当前输入：{}",
            names.join(" + ")
        )));
        let mut detail = if pinyin && code {
            "拼音与形码混输，不会拆字时可以直接打拼音。"
        } else if code {
            "当前只用形码，可按方案开启自动上屏与顶字。"
        } else {
            "当前按读音输入；可以按需加入形码或辅码。"
        }
        .to_owned();
        if config.aux_code.enabled {
            detail.push_str(&format!("  辅码：{}", labels.2));
        }
        self.detail.setStringValue(&NSString::from_str(&detail));
    }
}
