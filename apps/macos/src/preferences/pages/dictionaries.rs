//! 「词库」页：导入按钮，加一个可滚动的列表，每本一行（勾选框开关 + 非随包的「移除」）。

use std::cell::RefCell;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSScrollView, NSTextField, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use crate::host::DictionaryInfo;
use crate::preferences::controls::{
    GROUP_GAP, NOTE_HEIGHT, button, checkbox, note_full, set_checked, small_label,
};
use crate::preferences::layout::{Layout, PAGE_PADDING, PAGE_WIDTH, ROW_HEIGHT};
use crate::preferences::setting::Setting;
use crate::preferences::target::PreferencesTarget;

/// 列表里一行的高度。
const ROW: f64 = 90.0;

/// 列表最多显示六行；实际视区受页内剩余高度限制，避免外层页面裁切列表。
const LIST_HEIGHT: f64 = 6.0 * ROW;

pub struct DictionariesPage {
    /// 列表的文档视图，行都加在它上面。
    list: Retained<NSView>,

    /// 装列表的滚动视图。
    scroll: Retained<NSScrollView>,

    /// 当前的行控件，重建时先移除。
    rows: RefCell<Vec<Retained<NSView>>>,

    /// 无关设置同步不重建列表，防止滚动位置跳回顶部。
    current: RefCell<Option<Vec<DictionaryInfo>>>,

    /// 一本都没有时的提示。
    empty: Retained<NSTextField>,

    /// 后台重组状态，不被其他配置同步覆盖。
    status: Retained<NSTextField>,

    /// 行控件的 target；建行时用。
    target: Retained<PreferencesTarget>,

    mtm: MainThreadMarker,
}

impl DictionariesPage {
    pub fn build(
        layout: &mut Layout,
        mtm: MainThreadMarker,
        target: &Retained<PreferencesTarget>,
        available_height: f64,
    ) -> Self {
        let import = button(mtm, "导入词库…", Setting::ImportDictionary, target);
        layout.place(&import, PAGE_PADDING, 140.0, ROW_HEIGHT + 4.0);
        layout.next_row(ROW_HEIGHT + 4.0);
        note_full(
            layout,
            mtm,
            "勾选启用、取消勾选停用，选择会自动保存。建议保留常用汉字和日常词语；关闭某库后，其他词库及个人学习词仍可能提供同词。悬停可查看来源与许可证。",
        );
        note_full(
            layout,
            mtm,
            "可导入 TSV、Rime .dict.yaml 和 .qj；「移除」仅将导入词库移到 removed 文件夹，可找回。",
        );
        let status = small_label(mtm, "");
        layout.place(&status, PAGE_PADDING, layout.inner_width(), NOTE_HEIGHT);
        layout.next_row(NOTE_HEIGHT);
        layout.space(GROUP_GAP);
        let list = NSView::initWithFrame(mtm.alloc(), NSRect::ZERO);
        // 随包与导入的词库都在滚动列表中，不截掉后面的条目。
        let scroll = NSScrollView::initWithFrame(mtm.alloc(), NSRect::ZERO);
        scroll.setHasVerticalScroller(true);
        scroll.setDrawsBackground(false);
        scroll.setDocumentView(Some(&list));
        // 列表视区完整放在标签页内；只由列表自身滚动，避免内层吃掉外层滚动事件。
        let list_height =
            (available_height - layout.height() - PAGE_PADDING).clamp(2.0 * ROW, LIST_HEIGHT);
        layout.place_fill(&scroll, PAGE_PADDING, layout.inner_width(), list_height);
        layout.next_row(list_height);
        let empty = small_label(mtm, "没有可用词库，请检查安装文件或导入词库。");
        list.addSubview(&empty);
        empty.setFrame(NSRect::new(
            NSPoint::new(0.0, LIST_HEIGHT - NOTE_HEIGHT),
            NSSize::new(PAGE_WIDTH - 2.0 * PAGE_PADDING, NOTE_HEIGHT),
        ));
        Self {
            list,
            scroll,
            rows: RefCell::new(Vec::new()),
            current: RefCell::new(None),
            empty,
            status,
            target: target.clone(),
            mtm,
        }
    }

    pub fn set_status(&self, text: &str) {
        self.status.setStringValue(&NSString::from_str(text));
    }

    /// 每本显示可勾选的用途名称、内容说明与来源；完整出处与许可证放在悬停详情。
    pub fn rebuild(&self, dictionaries: &[DictionaryInfo]) {
        if self.current.borrow().as_deref() == Some(dictionaries) {
            return;
        }
        let clip = self.scroll.contentView();
        let distance_from_top = self.current.borrow().as_ref().map_or(0.0, |_| {
            (self.list.frame().size.height - clip.bounds().origin.y - clip.bounds().size.height)
                .max(0.0)
        });
        self.current.replace(Some(dictionaries.to_vec()));
        let mtm = self.mtm;
        for view in self.rows.borrow_mut().drain(..) {
            view.removeFromSuperview();
        }
        self.empty.setHidden(!dictionaries.is_empty());
        let width = PAGE_WIDTH - 2.0 * PAGE_PADDING;
        // 文档视图按行数撑高（至少一屏），行从顶部往下排；滚动条要留出位置
        let visible_height = self.scroll.contentSize().height;
        let document_height = (ROW * dictionaries.len() as f64).max(visible_height);
        let content_width = self.scroll.contentSize().width.min(width);
        self.list.setFrame(NSRect::new(
            NSPoint::ZERO,
            NSSize::new(content_width, document_height),
        ));
        self.empty.setFrame(NSRect::new(
            NSPoint::new(0.0, document_height - NOTE_HEIGHT),
            NSSize::new(content_width, NOTE_HEIGHT),
        ));
        let width = content_width;
        let mut rows = self.rows.borrow_mut();
        for (index, info) in dictionaries.iter().enumerate() {
            let y = document_height - ROW * (index as f64 + 1.0);
            let mut title = info.name.clone();
            if info.broken {
                title.push_str("（文件损坏）");
            }
            let toggle = checkbox(mtm, &title, Setting::DictionaryEnabled(index), &self.target);
            set_checked(&toggle, info.enabled);
            toggle.setEnabled(!info.broken);
            toggle.setFrame(NSRect::new(
                NSPoint::new(0.0, y + ROW - ROW_HEIGHT),
                NSSize::new(if info.builtin { width } else { width - 80.0 }, ROW_HEIGHT),
            ));
            let origin = if info.rime {
                "雾凇拼音"
            } else if info.builtin {
                "随包词库"
            } else {
                "自行导入"
            };
            let metadata = format!(
                "{origin} · {} · {} 条",
                info.stem,
                format_entries(info.entries)
            );
            let source = if info.source.is_empty() {
                "来源未标注"
            } else {
                &info.source
            };
            let license = if info.license.is_empty() {
                "许可证未标注"
            } else {
                &info.license
            };
            let details = NSString::from_str(&format!(
                "{}\n{}\n{}\n来源：{}\n许可证：{}",
                info.name, info.description, metadata, source, license
            ));
            toggle.setToolTip(Some(&details));
            self.list.addSubview(&toggle);
            rows.push(Retained::into_super(Retained::into_super(toggle)));
            let description = small_label(mtm, &info.description);
            description.setUsesSingleLineMode(false);
            if let Some(cell) = description.cell() {
                cell.setWraps(true);
            }
            description.setFrame(NSRect::new(
                NSPoint::new(20.0, y + 30.0),
                NSSize::new(width - 24.0, 2.0 * NOTE_HEIGHT),
            ));
            description.setToolTip(Some(&details));
            self.list.addSubview(&description);
            rows.push(Retained::into_super(Retained::into_super(description)));
            let metadata = small_label(mtm, &metadata);
            metadata.setFrame(NSRect::new(
                NSPoint::new(20.0, y + 10.0),
                NSSize::new(width - 24.0, NOTE_HEIGHT),
            ));
            metadata.setToolTip(Some(&details));
            self.list.addSubview(&metadata);
            rows.push(Retained::into_super(Retained::into_super(metadata)));
            // 随包词库只能开关，不能移除
            if !info.builtin {
                let remove = button(mtm, "移除", Setting::DictionaryRemove(index), &self.target);
                remove.setFrame(NSRect::new(
                    NSPoint::new(width - 72.0, y + ROW - ROW_HEIGHT),
                    NSSize::new(72.0, ROW_HEIGHT),
                ));
                self.list.addSubview(&remove);
                rows.push(Retained::into_super(Retained::into_super(remove)));
            }
        }
        // 首次在页顶，之后按距离页顶的偏移保持位置；导入/移除造成高度变化时限制到新范围。
        let top = (document_height - clip.bounds().size.height).max(0.0);
        clip.scrollToPoint(NSPoint::new(0.0, (top - distance_from_top).clamp(0.0, top)));
        self.scroll.reflectScrolledClipView(&clip);
    }
}

fn format_entries(entries: usize) -> String {
    let digits = entries.to_string();
    let mut formatted = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            formatted.push(',');
        }
        formatted.push(digit);
    }
    formatted
}
