//! 九组原生设置窗口，词库与短语保留页内标签；刷新时同步实际配置与底部状态。

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSClipView, NSColor, NSScreen,
    NSScrollView, NSTabView, NSTabViewItem, NSTextField, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use qingjian_core::{Language, UsageSummary, VocabularySummary};
use qingjian_platform::Config;

use super::controls::{language_label, small_label};
use super::layout::{Layout, PAGE_PADDING, PAGE_WIDTH};
use super::pages::{
    AboutPage, AdvancedPage, CandidatesPage, CloudPage, DictionariesPage, FuzzyPage, GeneralPage,
    PhrasesPage, SchemesPage, ShortcutsPage, UpdateStatus, UsagePage, build_about,
};
use super::panel::PreferencesPanel;
use super::target::PreferencesTarget;
use crate::host::DictionaryInfo;

/// 设置窗口与需要按配置刷新的各页。
pub struct PreferencesWindow {
    /// 窗口。
    panel: Retained<PreferencesPanel>,

    navigation: super::navigation::Navigation,

    current_input: super::current_input::CurrentInput,

    dictionary_tabs: Retained<NSTabView>,

    /// 「通用」页。
    general: GeneralPage,

    schemes: SchemesPage,

    /// 「候选窗口」页。
    candidates: CandidatesPage,

    /// 「快捷键」页。
    shortcuts: ShortcutsPage,

    /// 自定义短语编辑。
    phrases: PhrasesPage,

    /// 「模糊音」页。
    fuzzy: FuzzyPage,

    /// 「词库」页。
    dictionaries: DictionariesPage,

    /// 「云服务」页。
    cloud: CloudPage,

    /// 「高级」页。
    advanced: AdvancedPage,

    /// 「统计」页的数字。
    usage: UsagePage,

    /// 「关于」页的检查更新控件。
    about: AboutPage,

    /// 底部状态行：配置文件解析失败时显示原因，也给临时提示用。
    status: Retained<NSTextField>,

    /// 所有控件的 target，要和窗口活得一样久。
    _target: Retained<PreferencesTarget>,
}

impl PreferencesWindow {
    pub fn set_model_status(&self, text: &str) {
        self.cloud.set_model_status(text);
    }

    /// `languages` 是打进包里的释义表语言，`version` / `build` 显示在「关于」页。
    pub fn new(mtm: MainThreadMarker, languages: &[Language], version: &str, build: &str) -> Self {
        let target = PreferencesTarget::new(mtm);
        let height = NSScreen::mainScreen(mtm).map_or(820.0, |screen| {
            (screen.visibleFrame().size.height - 80.0).clamp(640.0, 820.0)
        });
        let body_height = height - 160.0;
        let mut layouts: Vec<_> = (0..9).map(|_| Layout::new(PAGE_WIDTH, 0.0)).collect();
        let current_input = super::current_input::CurrentInput::build(&mut layouts[0], mtm);
        let schemes = SchemesPage::build(&mut layouts[0], mtm, &target);
        super::controls::heading(&mut layouts[0], mtm, "模糊音");
        let fuzzy = FuzzyPage::build(&mut layouts[0], mtm, &target);
        let general = {
            let (before, after) = layouts.split_at_mut(2);
            GeneralPage::build_split(&mut before[1], &mut after[0], mtm, &target, languages)
        };
        let candidates = {
            let (before, after) = layouts.split_at_mut(3);
            CandidatesPage::build_split(&mut after[0], &mut before[1], mtm, &target)
        };
        let shortcuts = ShortcutsPage::build(&mut layouts[4], mtm, &target);
        let dictionary_tabs = NSTabView::initWithFrame(
            mtm.alloc(),
            NSRect::new(NSPoint::ZERO, NSSize::new(PAGE_WIDTH, body_height)),
        );
        let inner = dictionary_tabs.contentRect();
        let mut dictionary_layout = Layout::new(inner.size.width, 12.0);
        let dictionaries =
            DictionariesPage::build(&mut dictionary_layout, mtm, &target, inner.size.height);
        let dictionary_document =
            document(mtm, dictionary_layout, inner.size.width, inner.size.height);
        let mut phrase_layout = Layout::new(inner.size.width, 12.0);
        let phrases = PhrasesPage::build(&mut phrase_layout, mtm, &target);
        let phrase_document = document(mtm, phrase_layout, inner.size.width, inner.size.height);
        for (title, view) in [
            ("词库", &dictionary_document),
            ("自定义短语", &phrase_document),
        ] {
            let item = unsafe { NSTabViewItem::initWithIdentifier(mtm.alloc(), None) };
            item.setLabel(&NSString::from_str(title));
            let scroll = scrolling(mtm, view, inner.size.height, view.frame().size.height);
            scroll.setFrame(NSRect::new(NSPoint::ZERO, inner.size));
            item.setView(Some(&scroll));
            dictionary_tabs.addTabViewItem(&item);
        }
        layouts[5].place(&dictionary_tabs, 0.0, PAGE_WIDTH, body_height);
        layouts[5].space(body_height);
        let cloud = CloudPage::build(&mut layouts[6], mtm, &target);
        let usage = UsagePage::build(&mut layouts[7], mtm);
        let advanced = AdvancedPage::build(&mut layouts[8], mtm, &target);
        super::controls::heading(&mut layouts[8], mtm, "关于与更新");
        let about = build_about(&mut layouts[8], mtm, &target, version, build);
        let documents = layouts
            .into_iter()
            .map(|layout| document(mtm, layout, PAGE_WIDTH, body_height))
            .collect();
        let extra_documents = vec![(dictionary_document, 5, 0), (phrase_document, 5, 1)];
        let navigation =
            super::navigation::Navigation::new(mtm, height, documents, extra_documents, &target);
        let status = small_label(mtm, "设置自动保存，更改立即生效。");
        status.setUsesSingleLineMode(false);
        status.setTextColor(Some(&NSColor::secondaryLabelColor()));
        status.setFrame(NSRect::new(
            NSPoint::new(super::navigation::MAIN_X + PAGE_PADDING, 6.0),
            NSSize::new(PAGE_WIDTH - 2.0 * PAGE_PADDING, 38.0),
        ));
        navigation.content.addSubview(&status);
        let panel = PreferencesPanel::new(
            mtm,
            NSRect::new(NSPoint::ZERO, NSSize::new(super::navigation::WIDTH, height)),
        );
        let title = if std::env::var_os("QINGMO_SETTINGS_QA").is_some() {
            "青墨设置 · 隔离测试（不影响正式输入法）"
        } else {
            "青墨设置"
        };
        panel.setTitle(&NSString::from_str(title));
        panel.setBackgroundColor(Some(&super::surface::color(248, 247, 242)));
        panel.setAppearance(
            NSAppearance::appearanceNamed(unsafe { NSAppearanceNameAqua }).as_deref(),
        );
        panel.setContentView(Some(&navigation.content));
        panel.center();
        Self {
            panel,
            general,
            schemes,
            candidates,
            shortcuts,
            phrases,
            fuzzy,
            dictionaries,
            cloud,
            advanced,
            usage,
            about,
            status,
            navigation,
            current_input,
            dictionary_tabs,
            _target: target,
        }
    }

    pub fn select_page(&self, index: usize) {
        self.navigation.select(index);
    }

    pub fn search(&self, text: &str) {
        self.navigation.search(text);
    }

    pub fn jump_to_setting(&self, index: usize) {
        if let Some((control, subpage)) = self.navigation.jump(index) {
            if let Some(index) = subpage {
                self.dictionary_tabs
                    .selectTabViewItemAtIndex(index as isize);
            }
            control.scrollRectToVisible(control.bounds());
            self.panel.makeFirstResponder(Some(&control));
        }
    }

    pub fn scheme_choice(&self, setting: super::Setting, index: usize) -> Option<String> {
        self.schemes.choice(setting, index)
    }

    pub fn select_phrase(&self, config: &Config, index: usize) {
        self.phrases.load(config, index);
    }
    pub fn selected_phrase(&self) -> Option<usize> {
        self.phrases.selected_row()
    }
    pub fn edit_phrase(&self, config: &Config, index: Option<usize>) {
        self.phrases.edit(config, index);
    }
    pub fn close_phrase_editor(&self) {
        self.phrases.close_editor();
    }
    pub fn set_phrase_error(&self, error: &str) {
        self.phrases.set_error(error);
    }
    pub fn phrase_draft(
        &self,
        config: &Config,
    ) -> Result<(Option<usize>, qingjian_core::CustomPhrase), String> {
        Ok((self.phrases.selected(config)?, self.phrases.draft()))
    }

    /// 打开（或带到最前）。
    pub fn show(&self) {
        self.panel.present();
    }

    /// 按配置刷新所有控件。`key_present` 是密钥已经有了（环境或配置里）；密钥框永远不回显值。
    pub fn sync(
        &self,
        config: &Config,
        key_present: bool,
        error: Option<&str>,
        dictionaries: &[DictionaryInfo],
        update: &UpdateStatus,
    ) {
        self.dictionaries.rebuild(dictionaries);
        self.about.sync(config, update);
        self.general.sync(config);
        self.schemes.sync(config);
        self.current_input
            .sync(config, self.schemes.summary_labels());
        self.candidates.sync(config);
        self.shortcuts.sync(config);
        self.phrases.sync(config);
        self.fuzzy.sync(config);
        self.cloud.sync(
            config,
            key_present,
            crate::app::paths::p2c_model_path().is_some()
                || crate::app::paths::model_path().is_some(),
        );
        self.advanced.sync(config);
        let status = error
            .map(|e| format!("配置文件有错误，已沿用上一份：{e}"))
            .unwrap_or_else(|| "设置自动保存，更改立即生效。".into());
        let status_color = if error.is_some() {
            NSColor::systemRedColor()
        } else {
            NSColor::secondaryLabelColor()
        };
        self.status.setTextColor(Some(&status_color));
        self.status.setStringValue(&NSString::from_str(&status));
    }

    /// 词库重组状态独立显示在词库页，其他设置同步时保留。
    pub fn set_dictionary_status(&self, text: &str) {
        self.dictionaries.set_status(text);
    }

    /// 检查更新的状态变了（查完了、查到新版），只刷「关于」页。
    pub fn sync_update(&self, config: &Config, update: &UpdateStatus) {
        self.about.sync(config, update);
    }

    /// 刷新「统计」页。打开窗口时调（数字随时在变，不跟配置一起同步）。
    pub fn sync_usage(
        &self,
        summary: &UsageSummary,
        vocabulary: &VocabularySummary,
        language: Option<Language>,
    ) {
        self.usage.show(
            summary,
            vocabulary,
            language.map_or("学习语言已关", language_label),
        );
    }

    pub fn set_error(&self, text: &str) {
        self.status.setTextColor(Some(&NSColor::systemRedColor()));
        self.status.setStringValue(&NSString::from_str(text));
        self.status.setToolTip(Some(&NSString::from_str(text)));
    }

    /// 底部状态行临时显示一句提示（不是错误，灰字）；下次 `sync` 会被配置状态覆盖。
    pub fn set_status(&self, text: &str) {
        self.status
            .setTextColor(Some(&NSColor::secondaryLabelColor()));
        self.status.setStringValue(&NSString::from_str(text));
    }
}

fn document(mtm: MainThreadMarker, layout: Layout, width: f64, minimum: f64) -> Retained<NSView> {
    let height = layout.height().max(minimum);
    let view = NSView::initWithFrame(
        mtm.alloc(),
        NSRect::new(NSPoint::ZERO, NSSize::new(width, height)),
    );
    layout.finish(&view, height);
    view
}

/// 把比窗口高的一页放进滚动视图，开始时停在页顶。
fn scrolling(
    mtm: MainThreadMarker,
    page: &NSView,
    visible_height: f64,
    page_height: f64,
) -> Retained<NSScrollView> {
    let scroll = NSScrollView::initWithFrame(
        mtm.alloc(),
        NSRect::new(NSPoint::ZERO, NSSize::new(PAGE_WIDTH, visible_height)),
    );
    scroll.setHasVerticalScroller(true);
    scroll.setAutohidesScrollers(true);
    scroll.setDrawsBackground(false);
    scroll.setDocumentView(Some(page));
    // 页面视图没有翻转坐标，页顶在 y 最大处
    let clip: Retained<NSClipView> = scroll.contentView();
    clip.scrollToPoint(NSPoint::new(0.0, page_height - visible_height));
    scroll.reflectScrolledClipView(&clip);
    scroll
}
