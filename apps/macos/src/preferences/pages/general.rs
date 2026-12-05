//! 「通用」页：学习语言、每页候选数、输入方案、英文模式候选。

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSButton, NSPopUpButton};
use qingjian_core::Language;
use qingjian_platform::{Config, EmojiCount, MAX_PAGE_SIZE};

use crate::preferences::controls::{
    checkbox, language_label, note, row_checkbox, row_popup, select, set_checked,
};
use crate::preferences::layout::Layout;
use crate::preferences::setting::Setting;
use crate::preferences::target::PreferencesTarget;

pub struct GeneralPage {
    /// 学习语言。
    learning_language: Retained<NSPopUpButton>,

    /// 每页候选数。
    page_size: Retained<NSPopUpButton>,

    /// 拼音方案（按 `Scheme::ALL` 的顺序）。
    /// 繁体输出模式。
    traditional: Retained<NSPopUpButton>,

    /// 候选后面一次最多配几个 emoji。
    emoji: Retained<NSPopUpButton>,

    /// 候选后面一次最多配几个颜文字。
    kaomoji: Retained<NSPopUpButton>,

    /// 候选后面一次最多配几个符号。
    symbols: Retained<NSPopUpButton>,

    /// 英文模式也给候选。
    english: Retained<NSButton>,

    /// 终端 / 编辑器里不给英文候选。
    english_only_in_apps: Retained<NSButton>,

    /// 中文模式也给英文词与补全。
    english_in_chinese: Retained<NSButton>,

    /// 中英混输时中文候选排在英文词前。
    chinese_first: Retained<NSButton>,
    auto_space: Retained<NSButton>,

    /// 中文模式下 Shift+字母进组句。
    shift_letter: Retained<NSButton>,

    /// 学习语言弹出菜单里各项对应的语言。
    languages: Vec<Language>,

    /// 默认中文标点模式。
    punctuation: Retained<NSPopUpButton>,

    /// 组句中会转全角的标点先把高亮候选上屏再补标点。
    punct_commits: Retained<NSButton>,
}

impl GeneralPage {
    /// `languages` 是打进包里的释义表语言。
    pub fn build_split(
        display_layout: &mut Layout,
        language_layout: &mut Layout,
        mtm: MainThreadMarker,
        target: &PreferencesTarget,
        languages: &[Language],
    ) -> Self {
        let layout = &mut *display_layout;
        crate::preferences::controls::heading(layout, mtm, "译文与附加候选");
        // 最后一项是关
        let language_titles: Vec<String> = languages
            .iter()
            .map(|l| language_label(*l).to_owned())
            .chain(std::iter::once("不显示译文".to_owned()))
            .collect();
        let learning_language = row_popup(
            layout,
            mtm,
            "学习语言",
            &language_titles,
            Setting::LearningLanguage,
            target,
        );
        note(
            layout,
            mtm,
            "候选词右侧显示哪种语言的译词，只列出安装了释义表的语言；「不显示译文」同时关掉生词标记与释义兜底。",
        );
        let page_size_titles: Vec<String> = (1..=MAX_PAGE_SIZE).map(|n| n.to_string()).collect();
        let page_size = row_popup(
            layout,
            mtm,
            "每页候选数",
            &page_size_titles,
            Setting::PageSize,
            target,
        );
        let layout = &mut *language_layout;
        crate::preferences::controls::heading(layout, mtm, "切换与标点");
        let punctuation = row_popup(
            layout,
            mtm,
            "默认中文标点",
            &["全角（，；：）".to_owned(), "半角（,;:）".to_owned()],
            Setting::FullWidthPunctuation,
            target,
        );
        note(
            layout,
            mtm,
            "仅影响标点，字母和数字保持半角；自定义短语原样输出。设置会保存。 ",
        );
        let punct_commits = checkbox(mtm, "组句中标点先上屏候选", Setting::PunctCommits, target);
        row_checkbox(layout, &punct_commits);
        note(
            layout,
            mtm,
            "打拼音时敲 , . ? ! 等先把高亮候选上屏、再补该标点（nihao, 一气打完「你好，」）；不勾恢复老行为：标点进英文直输段。",
        );
        let traditional = row_popup(
            layout,
            mtm,
            "输出字形",
            &qingjian_core::TraditionalVariant::ALL
                .iter()
                .map(|v| v.label().to_owned())
                .collect::<Vec<_>>(),
            Setting::TraditionalVariant,
            target,
        );
        note(
            layout,
            mtm,
            "台湾、香港、通用使用各自字形；原来的繁体开关继续按台湾字形解释，个人学习仍按简体保存。",
        );
        let layout = &mut *display_layout;
        let emoji_titles: Vec<String> = EmojiCount::LABELS.iter().map(|&s| s.to_owned()).collect();
        let emoji = row_popup(
            layout,
            mtm,
            "候选后面的 emoji",
            &emoji_titles,
            Setting::Emoji,
            target,
        );
        let kaomoji = row_popup(
            layout,
            mtm,
            "候选后面的颜文字",
            &emoji_titles,
            Setting::Kaomoji,
            target,
        );
        let symbols = row_popup(
            layout,
            mtm,
            "候选后面的符号",
            &emoji_titles,
            Setting::Symbols,
            target,
        );
        let layout = &mut *language_layout;
        crate::preferences::controls::heading(layout, mtm, "英文输入");
        let english = checkbox(mtm, "英文候选与补全", Setting::EnglishCandidates, target);
        row_checkbox(layout, &english);
        note(
            layout,
            mtm,
            "Tab 或方向键选词；空格、回车、标点仍原样上屏敲的字母，不选词时与直接打字一样。",
        );
        let english_only_in_apps = checkbox(
            mtm,
            "只在浏览器、聊天和文档类应用里给",
            Setting::EnglishCandidatesOnlyInApps,
            target,
        );
        row_checkbox(layout, &english_only_in_apps);
        note(
            layout,
            mtm,
            "Safari、Chrome、微信、QQ、Word、备忘录等；别的应用（终端、代码编辑器、Photoshop 这类靠单键快捷键的软件）里字母原样交给应用。名单可在配置文件里改。",
        );
        let english_in_chinese = checkbox(
            mtm,
            "输入拼音时也给英文词和补全",
            Setting::EnglishInChinese,
            target,
        );
        row_checkbox(layout, &english_in_chinese);
        note(
            layout,
            mtm,
            "整段是英文词（hello）或像英文词的开头（compa → company）时给英文候选；不勾就只出中文，英文模式不受影响。",
        );
        let chinese_first = checkbox(
            mtm,
            "输入拼音时中文候选排在英文词前面",
            Setting::ChineseFirst,
            target,
        );
        row_checkbox(layout, &chinese_first);
        note(
            layout,
            mtm,
            "勾上后整段输入是英文词时（hello、key）英文词排第二，空格上屏的仍是中文；不勾（缺省）拼音不成立的输入英文词排第一。",
        );
        let auto_space = checkbox(
            mtm,
            "中文与英文、数字之间自动加空格",
            Setting::AutoSpace,
            target,
        );
        row_checkbox(layout, &auto_space);
        note(
            layout,
            mtm,
            "「用Go写了30行」上屏成「用 Go 写了 30 行」。只在汉字与半角字母、数字相邻时补，标点两侧不补；点了别处、读不到应用里的文字时不补。",
        );
        let shift_letter = checkbox(
            mtm,
            "输入拼音时按住 Shift 的字母也进组句",
            Setting::ShiftLetter,
            target,
        );
        row_checkbox(layout, &shift_letter);
        note(
            layout,
            mtm,
            "不勾（缺省）是临时打英文：拼音先上屏，这个大写字母原样交给应用。勾上后它进拼音缓冲区、按小写参与匹配，Cpan 与 cpan 一样能出「C盘」；回车原样上屏时保留大写。",
        );
        Self {
            learning_language,
            page_size,
            traditional,
            emoji,
            kaomoji,
            symbols,
            english,
            english_only_in_apps,
            english_in_chinese,
            chinese_first,
            auto_space,
            shift_letter,
            languages: languages.to_vec(),
            punctuation,
            punct_commits,
        }
    }

    pub fn sync(&self, config: &Config) {
        let general = &config.general;
        select(
            &self.punctuation,
            Some(usize::from(!general.full_width_punctuation)),
        );
        set_checked(&self.punct_commits, general.punct_commits);
        select(
            &self.learning_language,
            if general.learning_language_off() {
                Some(self.languages.len())
            } else {
                self.languages
                    .iter()
                    .position(|l| l.code() == general.learning_language)
            },
        );
        select(&self.page_size, Some(general.page_size() - 1));
        select(
            &self.traditional,
            qingjian_core::TraditionalVariant::ALL
                .iter()
                .position(|v| *v == general.traditional_variant()),
        );
        select(&self.emoji, Some(usize::from(general.emoji.get())));
        select(&self.kaomoji, Some(usize::from(general.kaomoji.get())));
        select(&self.symbols, Some(usize::from(general.symbols.get())));
        set_checked(&self.english, general.english_candidates);
        set_checked(
            &self.english_only_in_apps,
            !config.apps.english_candidates_everywhere(),
        );
        self.english_only_in_apps
            .setEnabled(general.english_candidates);
        set_checked(&self.english_in_chinese, general.english_in_chinese);
        set_checked(&self.chinese_first, general.chinese_first);
        self.chinese_first.setEnabled(general.english_in_chinese);
        set_checked(&self.auto_space, general.auto_space);
        set_checked(&self.shift_letter, general.shift_letter.compose());
    }
}
