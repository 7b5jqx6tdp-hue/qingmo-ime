//! 「快捷键」页：翻页键、模式键、译词 / 删候选 / 翻译选区 / 切换外观。

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSButton, NSPopUpButton};
use qingjian_core::ModeKeys;
use qingjian_platform::{Config, PAGE_KEY_OPTIONS};

use crate::preferences::controls::{
    GROUP_GAP, button, checkbox, note, note_full, page_keys_label, row_checkbox, row_popup,
    row_recorder, select, set_checked,
};
use crate::preferences::key_recorder::KeyRecorder;
use crate::preferences::layout::{Layout, PAGE_PADDING, ROW_HEIGHT};
use crate::preferences::setting::Setting;
use crate::preferences::target::PreferencesTarget;

pub struct ShortcutsPage {
    /// 翻页键对。
    page_keys: Retained<NSPopUpButton>,

    highlight: Retained<NSPopUpButton>,

    extra: [Retained<NSButton>; 3],

    punctuation: Retained<KeyRecorder>,

    prediction: Retained<KeyRecorder>,

    /// 表达式模式键。
    expression: Retained<NSPopUpButton>,

    /// 问字模式键。
    question: Retained<NSPopUpButton>,

    /// 没在组句时敲 `?` 也进问字。
    question_mark: Retained<NSButton>,

    /// 上屏第一个译词的修饰键。
    translation: Retained<KeyRecorder>,

    /// 上屏第二个译词的修饰键。
    translation_second: Retained<KeyRecorder>,

    /// 删除候选的修饰键。
    delete_candidate: Retained<KeyRecorder>,

    /// 翻译选中文字的组合键。
    translate_selection: Retained<KeyRecorder>,

    /// 切换浅色 / 深色，支持清除以停用。
    toggle_appearance: Retained<KeyRecorder>,
}

impl ShortcutsPage {
    pub fn build(layout: &mut Layout, mtm: MainThreadMarker, target: &PreferencesTarget) -> Self {
        let page_key_titles: Vec<String> = PAGE_KEY_OPTIONS
            .iter()
            .map(|k| page_keys_label(k))
            .collect();
        let page_keys = row_popup(
            layout,
            mtm,
            "翻页键",
            &page_key_titles,
            Setting::PageKeys,
            target,
        );
        note(
            layout,
            mtm,
            "选「，  。」时组句中敲逗号句号是翻页，不再是上屏加标点。",
        );
        let highlight = row_popup(
            layout,
            mtm,
            "候选高亮键",
            &qingjian_platform::HighlightKeys::ALL
                .iter()
                .map(|v| v.label().to_owned())
                .collect::<Vec<_>>(),
            Setting::HighlightKeys,
            target,
        );
        note_full(
            layout,
            mtm,
            "选 ← / → 后，↑ 进入拼音编辑，↓ 回到候选；原来的 ↑ / ↓ 方式保持不变。",
        );
        let extra = [
            ("额外用 [ ] 翻页", Setting::ExtraPageBrackets),
            ("额外用 , . 翻页", Setting::ExtraPageComma),
            ("额外用 - = 翻页", Setting::ExtraPageMinus),
        ]
        .map(|(title, setting)| {
            let control = checkbox(mtm, title, setting, target);
            row_checkbox(layout, &control);
            control
        });
        note_full(
            layout,
            mtm,
            "可与主翻页键并用。表达式、英文直输段和辅码触发保持原规则。",
        );
        let punctuation = row_recorder(
            layout,
            mtm,
            "切换中文标点",
            Setting::TogglePunctuationKeys,
            false,
            target,
        );
        punctuation.allow_disable();
        let prediction = row_recorder(
            layout,
            mtm,
            "按需云联想",
            Setting::PredictRequestKeys,
            false,
            target,
        );
        prediction.allow_disable();
        note_full(
            layout,
            mtm,
            "两项默认停用；可以录制 Ctrl + . 等组合，Delete 清空。按需联想不会自动启用云服务。",
        );
        let key_titles: Vec<String> = ModeKeys::CANDIDATES.iter().map(char::to_string).collect();
        let expression = row_popup(
            layout,
            mtm,
            "表达式模式键",
            &key_titles,
            Setting::ExpressionKey,
            target,
        );
        let question = row_popup(
            layout,
            mtm,
            "问字模式键",
            &key_titles,
            Setting::QuestionKey,
            target,
        );
        note(
            layout,
            mtm,
            "这两个字母开头进模式：v1+2 出 3，usangemu 问「三个木」（需要云服务），u4e00 出对应的字符。两个键不能相同。",
        );
        let question_mark = checkbox(
            mtm,
            "没在输入拼音时敲 ? 也进入问字",
            Setting::QuestionMark,
            target,
        );
        row_checkbox(layout, &question_mark);
        note(
            layout,
            mtm,
            "勾上后 ? 先进问字（中英文模式都行），后面跟字母才是问题，跟空格、回车等其他键时还原成问号；不勾问号就是问号。",
        );
        layout.space(GROUP_GAP);
        let translation = row_recorder(
            layout,
            mtm,
            "上屏第一个译词",
            Setting::TranslationKeys,
            true,
            target,
        );
        let translation_second = row_recorder(
            layout,
            mtm,
            "上屏第二个译词",
            Setting::TranslationSecondKeys,
            true,
            target,
        );
        note(
            layout,
            mtm,
            "按住修饰键再按候选序号，上屏的是候选右侧的译词而不是中文；候选有两个译词时第二组键上屏后一个。两组不能相同。",
        );
        layout.space(GROUP_GAP);
        let delete_candidate = row_recorder(
            layout,
            mtm,
            "删除候选",
            Setting::DeleteCandidateKeys,
            true,
            target,
        );
        note(
            layout,
            mtm,
            "按住修饰键再按候选序号：自己造的词、云端选过的词整个删掉；词库里的词清掉对它的学习记录，回到原来的排序。组句中要打感叹号先把词上屏。",
        );
        layout.space(GROUP_GAP);
        let translate_selection = row_recorder(
            layout,
            mtm,
            "翻译选中的文字",
            Setting::TranslateSelectionKeys,
            false,
            target,
        );
        note(
            layout,
            mtm,
            "在应用里选中一段文字再按这个键，译文（学习语言）出现在候选窗口：回车替换选中的文字，Esc 保留原文。需要开着云服务。",
        );
        layout.space(GROUP_GAP);
        let toggle_appearance = row_recorder(
            layout,
            mtm,
            "切换深浅色",
            Setting::ToggleAppearanceKeys,
            false,
            target,
        );
        toggle_appearance.allow_disable();
        note(
            layout,
            mtm,
            "选中青墨并在输入框中生效，保留正在输入的拼音与候选。点按钮后按 Delete 清除并停用；跟随系统时切到当前显示的反色，恢复自动切换请到「候选窗口 → 外观」选择「跟随系统」。",
        );
        layout.space(GROUP_GAP);
        note_full(
            layout,
            mtm,
            "改快捷键：点一下右边的按钮，再按下新的组合键（要带修饰键 ⌃ ⌥ ⇧ ⌘），Esc 取消。避开 ⌃+数字（切换桌面）和 ⌘+数字 / ⌘T（应用常用键）。",
        );
        let reset = button(mtm, "恢复默认快捷键", Setting::ResetShortcuts, target);
        layout.place(&reset, PAGE_PADDING, 160.0, ROW_HEIGHT + 4.0);
        layout.next_row(ROW_HEIGHT + 4.0);
        layout.space(GROUP_GAP);
        note_full(
            layout,
            mtm,
            "组句中固定的键（不可改）：空格上屏首选，1–9 选词，回车原样上屏，Esc 清空；⌥⌫ 删一个音节，⌘⌫ 删到开头；\
             ⌥← / ⌥→ 按音节跳光标，⌘← / ⌘→ 到开头 / 末尾；上 / 下移动高亮，PageUp / PageDown 与 ⇧Tab 翻页；\
             Tab 接受云端整句补全（没有就翻页）；半角标点进入英文直输段。",
        );
        Self {
            page_keys,
            highlight,
            extra,
            punctuation,
            prediction,
            expression,
            question,
            question_mark,
            translation,
            translation_second,
            delete_candidate,
            translate_selection,
            toggle_appearance,
        }
    }

    pub fn sync(&self, config: &Config) {
        select(
            &self.highlight,
            qingjian_platform::HighlightKeys::ALL
                .iter()
                .position(|v| *v == config.shortcut.highlight_keys),
        );
        for (control, pair) in self.extra.iter().zip(PAGE_KEY_OPTIONS) {
            set_checked(control, config.shortcut.extra_page_keys.contains(pair));
        }
        for (control, combo) in [
            (&self.punctuation, config.shortcut.toggle_punctuation),
            (&self.prediction, config.shortcut.request_prediction),
        ] {
            control.show(
                &combo.map(|c| c.key_string()).unwrap_or_default(),
                &combo.map(|c| c.label()).unwrap_or_else(|| "未启用".into()),
            );
        }

        let (previous, next) = config.general.page_keys();
        let pair = format!("{previous}{next}");
        select(
            &self.page_keys,
            PAGE_KEY_OPTIONS.iter().position(|k| *k == pair),
        );
        let keys = config.shortcut.mode.sanitized();
        select(
            &self.expression,
            ModeKeys::CANDIDATES
                .iter()
                .position(|k| *k == keys.expression),
        );
        select(
            &self.question,
            ModeKeys::CANDIDATES
                .iter()
                .position(|k| *k == keys.question),
        );
        set_checked(&self.question_mark, keys.question_mark);
        let (first, second) = config.shortcut.translation_keys();
        self.translation.show(&first.key(), &first.label());
        self.translation_second.show(&second.key(), &second.label());
        let delete = config.shortcut.delete_keys();
        self.delete_candidate.show(&delete.key(), &delete.label());
        let translate = config.shortcut.translate_selection;
        self.translate_selection
            .show(&translate.key_string(), &translate.label());
        match config.shortcut.toggle_appearance {
            Some(combo) => {
                let label = if config.shortcut.appearance_keys().is_some() {
                    combo.label()
                } else {
                    "快捷键冲突".to_owned()
                };
                self.toggle_appearance.show(&combo.key_string(), &label);
            }
            None => self.toggle_appearance.show("", "未启用"),
        }
    }
}
