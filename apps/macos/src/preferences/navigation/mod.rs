//! 九组原生设置导航与搜索；直接复用原有页面控件和配置动作。
mod entry;
use super::{
    Setting,
    controls::{button, small_label},
    layout::PAGE_WIDTH,
    surface::{color, surface},
    target::PreferencesTarget,
};
use entry::SearchEntry;
use objc2::{MainThreadMarker, rc::Retained, sel};
use objc2_app_kit::{
    NSBox, NSButton, NSCellImagePosition, NSClipView, NSFont, NSImage, NSScrollView, NSSearchField,
    NSTextAlignment, NSTextField, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use std::cell::{Cell, RefCell};

pub const SIDE: f64 = 258.0;
pub const MAIN_X: f64 = SIDE + 22.0;
pub const WIDTH: f64 = MAIN_X + PAGE_WIDTH + 20.0;
pub const TITLES: [&str; 9] = [
    "输入方案",
    "候选与显示",
    "中英文",
    "外观",
    "快捷键",
    "词库与短语",
    "云服务",
    "使用统计",
    "高级与关于",
];
const DESCRIPTIONS: [&str; 9] = [
    "选择习惯的输入方式，按需开启辅助功能。",
    "决定候选怎样排列，以及显示哪些辅助信息。",
    "让中文、英文与标点之间的切换更顺手。",
    "主题、字号和排布；使用实际安装的字体与主题。",
    "设置顺手的按键，冲突时保留原有操作。",
    "了解字词来源，管理自己常用的表达。",
    "按需使用云联想，清楚了解数据去向。",
    "回顾本机输入量与学习语言的使用情况。",
    "管理学习、日志、更新与配置。",
];
const SYMBOLS: [&str; 9] = [
    "keyboard",
    "rectangle.grid.1x2",
    "textformat.abc",
    "paintbrush",
    "command",
    "books.vertical",
    "cloud",
    "chart.bar",
    "info.circle",
];
pub struct Navigation {
    pub content: Retained<NSView>,

    pages: Vec<Retained<NSScrollView>>,

    documents: Vec<Retained<NSView>>,

    extra_documents: Vec<(Retained<NSView>, usize, usize)>,

    buttons: Vec<Retained<NSButton>>,

    selection: Retained<NSBox>,

    selected: Cell<usize>,

    search: Retained<NSSearchField>,

    results: Retained<NSScrollView>,

    result_document: Retained<NSView>,

    matches: RefCell<Vec<SearchEntry>>,

    title: Retained<NSTextField>,

    subtitle: Retained<NSTextField>,

    import: Retained<NSButton>,

    target: Retained<PreferencesTarget>,

    mtm: MainThreadMarker,
}
impl Navigation {
    pub fn new(
        mtm: MainThreadMarker,
        height: f64,
        documents: Vec<Retained<NSView>>,
        extra_documents: Vec<(Retained<NSView>, usize, usize)>,
        target: &Retained<PreferencesTarget>,
    ) -> Self {
        let content = NSView::initWithFrame(
            mtm.alloc(),
            NSRect::new(NSPoint::ZERO, NSSize::new(WIDTH, height)),
        );
        let side = surface(
            mtm,
            NSRect::new(NSPoint::ZERO, NSSize::new(SIDE, height)),
            (241, 242, 237),
            0.0,
        );
        content.addSubview(&side);
        let brand = NSTextField::labelWithString(&NSString::from_str("青墨"), mtm);
        brand.setFont(Some(&NSFont::boldSystemFontOfSize(30.0)));
        brand.setTextColor(Some(&color(35, 63, 67)));
        brand.setFrame(NSRect::new(
            NSPoint::new(28.0, height - 67.0),
            NSSize::new(170.0, 43.0),
        ));
        content.addSubview(&brand);
        let brand_detail = small_label(mtm, "输入法设置");
        brand_detail.setFrame(NSRect::new(
            NSPoint::new(29.0, height - 91.0),
            NSSize::new(170.0, 22.0),
        ));
        content.addSubview(&brand_detail);
        let search = NSSearchField::initWithFrame(
            mtm.alloc(),
            NSRect::new(
                NSPoint::new(19.0, height - 147.0),
                NSSize::new(SIDE - 38.0, 34.0),
            ),
        );
        search.setPlaceholderString(Some(&NSString::from_str("搜索设置与选项")));
        search.setSendsWholeSearchString(false);
        search.setSendsSearchStringImmediately(true);
        unsafe {
            search.setTarget(Some(target));
            search.setAction(Some(sel!(searchSettings:)));
        }
        content.addSubview(&search);
        let selection = surface(
            mtm,
            NSRect::new(
                NSPoint::new(12.0, height - 201.0),
                NSSize::new(SIDE - 24.0, 38.0),
            ),
            (205, 230, 233),
            8.0,
        );
        content.addSubview(&selection);
        let mut buttons = Vec::new();
        for (index, title) in TITLES.iter().enumerate() {
            let control = unsafe {
                NSButton::buttonWithTitle_target_action(
                    &NSString::from_str(title),
                    Some(&**target),
                    Some(sel!(selectSettingsPage:)),
                    mtm,
                )
            };
            control.setBordered(false);
            control.setAlignment(NSTextAlignment::Left);
            control.setFont(Some(&NSFont::systemFontOfSize(15.0)));
            control.setTag(index as isize);
            if let Some(image) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
                &NSString::from_str(SYMBOLS[index]),
                None,
            ) {
                image.setSize(NSSize::new(19.0, 19.0));
                control.setImage(Some(&image));
                control.setImagePosition(NSCellImagePosition::ImageLeft);
            }
            control.setTitle(&NSString::from_str(title));
            let _: () = unsafe {
                objc2::msg_send![&*control, setAccessibilityLabel: &*NSString::from_str(title)]
            };
            control.setFrame(NSRect::new(
                NSPoint::new(19.0, height - 201.0 - index as f64 * 44.0),
                NSSize::new(SIDE - 38.0, 38.0),
            ));
            content.addSubview(&control);
            buttons.push(control);
        }
        let footer = small_label(mtm, "青墨 · 本机设置\n更改自动保存");
        footer.setUsesSingleLineMode(false);
        footer.setFrame(NSRect::new(
            NSPoint::new(26.0, 17.0),
            NSSize::new(170.0, 40.0),
        ));
        content.addSubview(&footer);
        let title = NSTextField::labelWithString(&NSString::from_str(TITLES[0]), mtm);
        title.setFont(Some(&NSFont::boldSystemFontOfSize(30.0)));
        title.setTextColor(Some(&color(35, 63, 67)));
        title.setFrame(NSRect::new(
            NSPoint::new(MAIN_X + 26.0, height - 63.0),
            NSSize::new(440.0, 41.0),
        ));
        content.addSubview(&title);
        let subtitle = small_label(mtm, DESCRIPTIONS[0]);
        subtitle.setFrame(NSRect::new(
            NSPoint::new(MAIN_X + 27.0, height - 91.0),
            NSSize::new(PAGE_WIDTH - 54.0, 24.0),
        ));
        content.addSubview(&subtitle);
        let import = button(mtm, "导入方案…", Setting::ImportScheme, target);
        import.setFrame(NSRect::new(
            NSPoint::new(WIDTH - 272.0, height - 59.0),
            NSSize::new(125.0, 34.0),
        ));
        content.addSubview(&import);
        let help = button(mtm, "使用说明", Setting::PreferencesHelp, target);
        help.setFrame(NSRect::new(
            NSPoint::new(WIDTH - 131.0, height - 59.0),
            NSSize::new(95.0, 34.0),
        ));
        content.addSubview(&help);
        let area = NSRect::new(
            NSPoint::new(MAIN_X, 48.0),
            NSSize::new(PAGE_WIDTH, height - 160.0),
        );
        let mut pages = Vec::new();
        for (index, document) in documents.iter().enumerate() {
            let scroll = NSScrollView::initWithFrame(mtm.alloc(), area);
            scroll.setHasVerticalScroller(true);
            scroll.setAutohidesScrollers(true);
            scroll.setDrawsBackground(false);
            scroll.setDocumentView(Some(document));
            scroll.setHidden(index != 0);
            content.addSubview(&scroll);
            let clip: Retained<NSClipView> = scroll.contentView();
            clip.scrollToPoint(NSPoint::new(
                0.0,
                (document.frame().size.height - area.size.height).max(0.0),
            ));
            scroll.reflectScrolledClipView(&clip);
            pages.push(scroll);
        }
        let result_document = NSView::initWithFrame(mtm.alloc(), NSRect::ZERO);
        let results = NSScrollView::initWithFrame(mtm.alloc(), area);
        results.setHasVerticalScroller(true);
        results.setAutohidesScrollers(true);
        results.setDrawsBackground(false);
        results.setDocumentView(Some(&result_document));
        results.setHidden(true);
        content.addSubview(&results);
        let navigation = Self {
            content,
            pages,
            documents,
            extra_documents,
            buttons,
            selection,
            selected: Cell::new(0),
            search,
            results,
            result_document,
            matches: RefCell::new(Vec::new()),
            title,
            subtitle,
            import,
            target: target.clone(),
            mtm,
        };
        navigation.select(0);
        navigation
    }
    pub fn select(&self, page: usize) {
        if page >= self.pages.len() {
            return;
        }
        self.selected.set(page);
        self.search.setStringValue(&NSString::new());
        self.results.setHidden(true);
        for (index, view) in self.pages.iter().enumerate() {
            view.setHidden(index != page);
            let tint = if index == page {
                color(20, 103, 120)
            } else {
                color(35, 63, 67)
            };
            self.buttons[index].setContentTintColor(Some(&tint));
        }
        let row = self.buttons[page].frame();
        self.selection.setFrame(NSRect::new(
            NSPoint::new(12.0, row.origin.y),
            NSSize::new(SIDE - 24.0, row.size.height),
        ));
        self.title.setStringValue(&NSString::from_str(TITLES[page]));
        self.subtitle
            .setStringValue(&NSString::from_str(DESCRIPTIONS[page]));
        self.import.setHidden(page != 0);
    }
    pub fn search(&self, text: &str) {
        let text = text.trim().to_lowercase();
        if text.is_empty() {
            self.select(self.selected.get());
            return;
        }
        let mut entries = Vec::new();
        for (page, document) in self.documents.iter().enumerate() {
            entry::collect(document, page, None, &mut entries);
        }
        for (document, page, subpage) in &self.extra_documents {
            entry::collect(document, *page, Some(*subpage), &mut entries);
        }
        entries.retain(|entry| format!("{} {}", TITLES[entry.page], entry.terms).contains(&text));
        let mut unique = std::collections::BTreeSet::new();
        entries.retain(|entry| unique.insert((entry.setting.tag(), entry.title.clone())));
        for child in self.result_document.subviews().iter() {
            child.removeFromSuperview();
        }
        let height = (entries.len() as f64 * 65.0 + 40.0).max(self.results.frame().size.height);
        self.result_document
            .setFrame(NSRect::new(NSPoint::ZERO, NSSize::new(PAGE_WIDTH, height)));
        for (index, entry) in entries.iter().enumerate() {
            let title = format!("{}   ·   {}", entry.title, TITLES[entry.page]);
            let control = unsafe {
                NSButton::buttonWithTitle_target_action(
                    &NSString::from_str(&title),
                    Some(&*self.target),
                    Some(sel!(jumpToSetting:)),
                    self.mtm,
                )
            };
            control.setTag(index as isize);
            control.setAlignment(NSTextAlignment::Left);
            control.setFont(Some(&NSFont::systemFontOfSize(15.0)));
            control.setBordered(false);
            control.setFrame(NSRect::new(
                NSPoint::new(26.0, height - 65.0 - index as f64 * 65.0),
                NSSize::new(PAGE_WIDTH - 52.0, 54.0),
            ));
            self.result_document.addSubview(&control);
        }
        self.title.setStringValue(&NSString::from_str("搜索设置"));
        self.subtitle
            .setStringValue(&NSString::from_str(&if entries.is_empty() {
                "未找到相关设置，试试“字体”“辅码”或“翻页”。".into()
            } else {
                format!("找到 {} 项；点按结果跳转到对应控件。", entries.len())
            }));
        self.matches.replace(entries);
        self.import.setHidden(true);
        for page in &self.pages {
            page.setHidden(true);
        }
        self.results.setHidden(false);
        let clip = self.results.contentView();
        clip.scrollToPoint(NSPoint::new(
            0.0,
            (height - self.results.frame().size.height).max(0.0),
        ));
    }
    pub fn jump(&self, index: usize) -> Option<(Retained<NSView>, Option<usize>)> {
        let entries = self.matches.borrow();
        let entry = entries.get(index)?;
        let page = entry.page;
        let control = entry.control.clone();
        let subpage = entry.subpage;
        drop(entries);
        self.select(page);
        Some((control, subpage))
    }
}
