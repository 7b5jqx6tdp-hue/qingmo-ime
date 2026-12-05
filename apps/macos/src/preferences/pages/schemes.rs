//! 「输入方案」页：拼音、形码、辅码独立选择，附带导入、双拼副本和键位帮助。

use crate::app::paths;
use crate::preferences::{
    Setting,
    controls::{
        GROUP_GAP, button, checkbox, note_full, row_checkbox, row_popup, select, set_checked,
        set_items,
    },
    layout::{Layout, PAGE_PADDING, ROW_HEIGHT},
    target::PreferencesTarget,
};
use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{NSButton, NSPopUpButton};
use qingjian_platform::{Config, GeneralConfig, KeyHintMode, Scheme};
use std::cell::RefCell;

type Choices = Vec<(String, String)>;

pub struct SchemesPage {
    pinyin: Retained<NSPopUpButton>,

    code: Retained<NSPopUpButton>,

    aux: Retained<NSPopUpButton>,

    hint: Retained<NSPopUpButton>,

    hint_size: crate::preferences::percent::PercentControl,

    hint_opacity: crate::preferences::percent::PercentControl,

    auto_commit: Retained<NSButton>,

    top: Retained<NSButton>,

    raw: Retained<NSButton>,

    flykeys: Retained<NSButton>,

    ambiguous_flykeys: Retained<NSButton>,

    flykey_feedback: Retained<NSButton>,

    short_words: Retained<NSButton>,

    super_two: Retained<NSButton>,

    super_three: Retained<NSButton>,

    super_four: Retained<NSButton>,

    short_code_hints: Retained<NSButton>,

    chord: Retained<NSButton>,

    chord_window: Retained<NSPopUpButton>,

    chord_feedback: Retained<NSButton>,

    chord_feedback_time: Retained<NSPopUpButton>,

    show_aux: Retained<NSButton>,

    aux_hint: Retained<NSPopUpButton>,

    aux_match: Retained<NSPopUpButton>,

    positioned_aux: Retained<NSButton>,

    aux_auto_commit: Retained<NSButton>,

    aux_top: Retained<NSButton>,

    pinyin_choices: RefCell<Choices>,

    code_choices: RefCell<Choices>,

    aux_choices: RefCell<Choices>,
}

impl SchemesPage {
    pub fn build(layout: &mut Layout, mtm: MainThreadMarker, target: &PreferencesTarget) -> Self {
        crate::preferences::controls::heading(layout, mtm, "拼音");
        let pinyin = row_popup(
            layout,
            mtm,
            "拼音方案",
            &["自然码".into()],
            Setting::Scheme,
            target,
        );
        let copy = button(mtm, "创建副本…", Setting::CopyScheme, target);
        layout.place_previous(
            &copy,
            crate::preferences::layout::CONTROL_X + layout.control_width() - 110.0,
            110.0,
            ROW_HEIGHT,
        );
        note_full(
            layout,
            mtm,
            "全拼或双拼按读音输入；改键位请先创建副本，原方案会保留。",
        );
        let raw = checkbox(
            mtm,
            "双拼在输入框显示原始按键",
            Setting::ShuangpinRawPreedit,
            target,
        );
        row_checkbox(layout, &raw);
        let flykeys = checkbox(mtm, "启用自然码飞键", Setting::MoqiFlykeys, target);
        row_checkbox(layout, &flykeys);
        let ambiguous_flykeys = checkbox(
            mtm,
            "歧义飞键：qw／jv 双读（试用）",
            Setting::MoqiAmbiguousFlykeys,
            target,
        );
        row_checkbox(layout, &ambiguous_flykeys);
        note_full(
            layout,
            mtm,
            "让 qw 同时读 qia／qie、jv 同时读 ju／jiao，原读法和原码保留。仅自然码飞键已开启且形码关闭时使用；选定新读法后才显示对应反馈。",
        );
        let flykey_feedback = checkbox(mtm, "飞键成功反馈", Setting::FlykeyFeedback, target);
        row_checkbox(layout, &flykey_feedback);
        note_full(
            layout,
            mtm,
            "也提示当前双拼方案的内置兼容按法，如自然码 jv→ju、qv→qu。歧义码先列出两种读音，确认候选后提示实际读音；候选窗只跟随完整双读单元，不补写未完成音节。",
        );
        note_full(
            layout,
            mtm,
            "为内置自然码增加 14 条附加按法，例如 yq／yf＝yan、hq＝han、gn＝gao、jz＝jian。原编码保留，与辅码选择无关；并击仍按原时间窗口分组。",
        );
        let help = button(mtm, "飞键使用说明", Setting::MoqiFlykeysHelp, target);
        layout.place(&help, PAGE_PADDING, 170.0, ROW_HEIGHT + 4.0);
        layout.next_row(ROW_HEIGHT + 4.0);
        let short_words = checkbox(
            mtm,
            "单字母 Tab 快捷词（自然码试用）",
            Setting::MoqiShortWords,
            target,
        );
        row_checkbox(layout, &short_words);
        note_full(
            layout,
            mtm,
            "只输入一个字母时，Tab 输入固定词：k → 可以、w → 问题、q → 其实。沿用青墨现有一码习惯，个人同码短语优先，空格仍选当前首选。",
        );
        let super_two = checkbox(
            mtm,
            "二码 Tab 超级简拼（自然码）",
            Setting::MoqiSuperTwo,
            target,
        );
        row_checkbox(layout, &super_two);
        note_full(
            layout,
            mtm,
            "输入两个字母后，Tab 选固定词：wm → 我们、ky → 可以、yq → 要求，共 669 条；有匹配时优先于补全/翻页，无匹配时保持原 Tab。与一码分别开关，不影响空格、飞键或辅码。",
        );
        let short_code_hints = checkbox(mtm, "简码学习提示", Setting::ShortCodeHints, target);
        let super_three = checkbox(
            mtm,
            "三码 Tab 超级简拼（自然码）",
            Setting::MoqiSuperThree,
            target,
        );
        row_checkbox(layout, &super_three);
        note_full(
            layout,
            mtm,
            "输入三个字母后，Tab 选固定词：jsj → 计算机、dbq → 对不起、mgx → 没关系，共 14,607 条。独立开关，个人同码短语优先；无匹配时保持原 Tab，空格与普通词序不变。",
        );
        let super_four = checkbox(
            mtm,
            "四码 Tab 短语（自然码）",
            Setting::MoqiSuperFour,
            target,
        );
        row_checkbox(layout, &super_four);
        note_full(
            layout,
            mtm,
            "四个字母后按Tab输入固定四字短语：bhys → 不好意思、bksy → 不可思议，共109,510条，含生僻表达。独立开关，个人同码短语优先；未命中保留原Tab，空格与词库不变。编码来自固定表，zh/ch/sh常用v/i/u；可从下面说明查表。启用时加载索引。",
        );
        row_checkbox(layout, &short_code_hints);
        note_full(
            layout,
            mtm,
            "完整输入并选中词语时，提示可用的更短写法，例如“我们”提示 wm + Tab。只提示当前启用且未被个人短语覆盖的编码；关闭后仍显示 Tab 将输入的目标词。",
        );
        let short_help = button(mtm, "简码与超级简拼说明", Setting::ShortWordsHelp, target);
        layout.place(&short_help, PAGE_PADDING, 230.0, ROW_HEIGHT + 4.0);
        layout.next_row(ROW_HEIGHT + 4.0);
        layout.space(GROUP_GAP);
        crate::preferences::controls::heading(layout, mtm, "形码");
        let code = row_popup(
            layout,
            mtm,
            "形码方案",
            &["关闭".into()],
            Setting::CodeScheme,
            target,
        );
        note_full(
            layout,
            mtm,
            "形码按字形编码输入。与拼音同时开启是混输；只用形码时，请先选择形码，再关闭拼音。",
        );
        let auto_commit = checkbox(mtm, "满码唯一时自动上屏", Setting::CodeAutoCommit, target);
        row_checkbox(layout, &auto_commit);
        let top = checkbox(
            mtm,
            "满码后继续打字，先输入当前候选（顶字）",
            Setting::CodeTop,
            target,
        );
        row_checkbox(layout, &top);
        note_full(
            layout,
            mtm,
            "这两项只在单用形码时生效：满码唯一可直接输入；顶字会先输入当前高亮候选，再用新键开始下一段。混输时停用。",
        );
        layout.space(GROUP_GAP);
        crate::preferences::controls::heading(layout, mtm, "辅助筛选");
        let aux = row_popup(
            layout,
            mtm,
            "辅码方案",
            &["关闭".into()],
            Setting::AuxScheme,
            target,
        );
        note_full(
            layout,
            mtm,
            "先打拼音，再按触发键（默认 ;）补编码筛选候选；一次只用一套。",
        );
        let aux_match = row_popup(
            layout,
            mtm,
            "辅码筛选方式",
            &qingjian_core::AuxMatchMode::ALL
                .iter()
                .map(|m| m.label().into())
                .collect::<Vec<_>>(),
            Setting::AuxMatch,
            target,
        );
        note_full(
            layout,
            mtm,
            "任意字和差异字方式支持词组及本地整句。差异字优先筛不同的字，未命中再找任意字；两位码可属于一个字，或取两个字的首码。整词编码保留原方式。详见顶部使用说明。",
        );
        let positioned_aux = checkbox(
            mtm,
            "句中定位辅码（双拼试用）",
            Setting::PositionedAux,
            target,
        );
        row_checkbox(layout, &positioned_aux);
        note_full(
            layout,
            mtm,
            "完整双拼后连按两次辅码触发键，p 定位、d 删除、c 清空。例：;;p3yu 回车保存第 3 音节的辅码。多个位置同时生效，Esc 撤销本次编辑；详见顶部使用说明。默认关闭。",
        );
        let aux_auto_commit = checkbox(
            mtm,
            "完整音形单字唯一时自动上屏（双拼试用）",
            Setting::AuxAutoCommit,
            target,
        );
        row_checkbox(layout, &aux_auto_commit);
        let aux_top = checkbox(
            mtm,
            "完整音形单字后续字母顶屏（双拼试用）",
            Setting::AuxTop,
            target,
        );
        row_checkbox(layout, &aux_top);
        note_full(
            layout,
            mtm,
            "两个开关分别控制，默认关闭。只用于一个完整双拼音节加普通单字完整辅码，且同音单字真正唯一、编码不能继续延伸；词句、定位码和歧义双读仍手动确认。顶屏在下个小写字母到来时确认旧字并开始新拼音，数字、标点和命令键保持原规则。",
        );
        let show_aux = checkbox(mtm, "在候选旁显示辅码", Setting::AuxShow, target);
        row_checkbox(layout, &show_aux);
        let aux_hint = row_popup(
            layout,
            mtm,
            "单字拆字提示",
            &qingjian_core::AuxHintMode::ALL
                .iter()
                .map(|m| m.label().into())
                .collect::<Vec<_>>(),
            Setting::AuxHint,
            target,
        );
        note_full(
            layout,
            mtm,
            "墨奇辅码可显示首末部件或完整拆分，并附对应编码。默认关闭；任意字筛选时会标出命中的字。数据缺失时不猜测，其他辅码需自带拆分表。",
        );
        note_full(
            layout,
            mtm,
            "随包墨奇数据：gaboolic，c7c6de7；根许可 MIT，基础字表保留 GPL-3.0 与原来源，详见使用说明。",
        );
        layout.space(GROUP_GAP);
        crate::preferences::controls::heading(layout, mtm, "键位帮助");
        let hint = row_popup(
            layout,
            mtm,
            "键位提示",
            &KeyHintMode::ALL
                .iter()
                .map(|m| m.label().into())
                .collect::<Vec<_>>(),
            Setting::KeyHint,
            target,
        );
        note_full(
            layout,
            mtm,
            "停顿约 0.7 秒显示。双拼提示能接的韵母，五笔86显示字根图。",
        );
        let hint_size = crate::preferences::percent::PercentControl::build(
            layout,
            mtm,
            "键位提示大小",
            60.0,
            150.0,
            Setting::KeyHintSize,
            target,
        );
        let hint_opacity = crate::preferences::percent::PercentControl::build(
            layout,
            mtm,
            "提示不透明度",
            30.0,
            100.0,
            Setting::KeyHintOpacity,
            target,
        );
        note_full(
            layout,
            mtm,
            "只调整键位帮助，松开后应用；提示关闭时不可调。",
        );
        layout.space(GROUP_GAP);
        let chord = checkbox(
            mtm,
            "启用兼容并击（墨奇镜像键位）",
            Setting::ChordEnabled,
            target,
        );
        row_checkbox(layout, &chord);
        note_full(
            layout,
            mtm,
            "适用于自然码、小鹤且形码关闭。短时间内按下的键合为一组，停顿后送入双拼；辅码、英文照常逐键输入。默认关闭，启用后切 ABC → 青墨。",
        );
        note_full(
            layout,
            mtm,
            "有明确镜像映射才转换，例如 j+i → e、n+i → b；无映射保留原顺序，例如 ge、vd。首键和无映射组合不显示并击提示。",
        );
        let chord_window = row_popup(
            layout,
            mtm,
            "组合等待时间",
            &GeneralConfig::CHORD_WINDOWS_MS
                .iter()
                .map(|ms| format!("{ms} 毫秒{}", if *ms == 30 { "（默认）" } else { "" }))
                .collect::<Vec<_>>(),
            Setting::ChordWindow,
            target,
        );
        note_full(
            layout,
            mtm,
            "从本组第一键起固定计时，后续键不延长等待。默认 30 毫秒；快打可试 20／15，组合拆开可试 40／60。仍按时间分组，不依赖松键。",
        );
        let chord_feedback = checkbox(mtm, "并击成功反馈", Setting::ChordFeedback, target);
        row_checkbox(layout, &chord_feedback);
        let chord_feedback_time = row_popup(
            layout,
            mtm,
            "反馈显示时长",
            &[
                "400 毫秒".into(),
                "650 毫秒（默认）".into(),
                "900 毫秒".into(),
            ],
            Setting::ChordFeedbackTime,
            target,
        );
        note_full(
            layout,
            mtm,
            "并击显示 j+i → e，飞键显示 yq → yan；两者连续转换时合成一条。共用此时长，新提示挤开旧提示，最多两条渐隐。只影响视觉，不增加等待；减少动态效果时静态显示。",
        );
        layout.space(GROUP_GAP);
        for (label, setting) in [
            ("导入方案目录或码表…", Setting::ImportScheme),
            ("打开方案文件夹", Setting::OpenSchemes),
            ("查看使用说明", Setting::SchemeHelp),
        ] {
            let b = button(mtm, label, setting, target);
            layout.place(&b, PAGE_PADDING, 230.0, ROW_HEIGHT + 4.0);
            layout.next_row(ROW_HEIGHT + 4.0);
        }
        Self {
            pinyin,
            code,
            aux,
            hint,
            hint_size,
            hint_opacity,
            auto_commit,
            top,
            raw,
            flykeys,
            ambiguous_flykeys,
            flykey_feedback,
            short_words,
            super_two,
            super_three,
            super_four,
            short_code_hints,
            chord,
            chord_window,
            chord_feedback,
            chord_feedback_time,
            show_aux,
            aux_hint,
            aux_match,
            positioned_aux,
            aux_auto_commit,
            aux_top,
            pinyin_choices: RefCell::new(Vec::new()),
            code_choices: RefCell::new(Vec::new()),
            aux_choices: RefCell::new(Vec::new()),
        }
    }

    pub fn summary_labels(&self) -> (String, String, String) {
        (
            self.pinyin.title().to_string(),
            self.code.title().to_string(),
            self.aux.title().to_string(),
        )
    }

    pub fn sync(&self, config: &Config) {
        let hint_on = config.general.key_hint != KeyHintMode::Off;
        self.hint_size
            .sync(config.general.key_hint_size.clamp(60, 150), hint_on);
        self.hint_opacity
            .sync(config.general.key_hint_opacity.clamp(30, 100), hint_on);

        let user = paths::user_data_dir();
        let bundled = paths::resources_dir().ok().map(|p| p.join("schemes"));
        let mut pinyin: Choices = Scheme::ALL
            .iter()
            .map(|s| (s.key().to_owned(), s.label().to_owned()))
            .collect();
        pinyin.extend(
            qingjian_platform::shuangpin_schemes::list(user.as_deref(), bundled.as_deref())
                .into_iter()
                .map(|e| (e.id, e.label)),
        );
        let mut codes = vec![("off".into(), "关闭".into())];
        let entries = qingjian_platform::code_schemes::list(user.as_deref(), bundled.as_deref());
        codes.extend(entries.iter().map(|e| (e.id.clone(), e.label.clone())));
        let sources = qingjian_platform::code_tables::AuxCodeSources {
            bundled_codes: paths::resources_dir().ok().map(|p| p.join("codes")),
            user_codes: user.as_ref().map(|p| p.join("codes")),
            bundled_schemes: bundled,
            user_dir: user,
        };
        let mut aux = vec![("off".into(), "关闭".into())];
        aux.extend(sources.options().into_iter().map(|(id, source)| {
            let label = match source {
                qingjian_platform::code_tables::AuxSource::File(_) => id.clone(),
                qingjian_platform::code_tables::AuxSource::Scheme(s) => s.label,
            };
            (id, label)
        }));
        let pinyin_key = if config.general.scheme.trim().is_empty() {
            config.general.scheme().key()
        } else {
            config.general.scheme.trim()
        };
        sync_popup(&self.pinyin, &pinyin, pinyin_key);
        let selected = config.general.code();
        sync_popup(&self.code, &codes, selected.as_deref().unwrap_or("off"));
        let picked = config
            .aux_code
            .pick(aux.iter().skip(1).map(|(id, _)| id.as_str()));
        sync_popup(
            &self.aux,
            &aux,
            if config.aux_code.enabled {
                picked.unwrap_or("off")
            } else {
                "off"
            },
        );
        select(
            &self.hint,
            KeyHintMode::ALL
                .iter()
                .position(|m| *m == config.general.key_hint),
        );
        let rules = selected.as_ref().and_then(|id| {
            entries
                .iter()
                .find(|e| &e.id == id)
                .map(|e| e.clone().with_rules(config.code_rules(id)))
        });
        set_checked(
            &self.auto_commit,
            rules.as_ref().is_some_and(|e| e.auto_commit),
        );
        set_checked(&self.top, rules.as_ref().is_some_and(|e| e.top));
        let only_code = selected.is_some() && !config.general.scheme().is_on();
        self.auto_commit.setEnabled(only_code);
        self.top.setEnabled(only_code);
        set_checked(&self.raw, config.general.shuangpin_raw_preedit);
        set_checked(&self.flykeys, config.general.moqi_flykeys);
        self.flykeys.setEnabled(pinyin_key == "ziranma");
        set_checked(
            &self.ambiguous_flykeys,
            config.general.moqi_ambiguous_flykeys,
        );
        self.ambiguous_flykeys.setEnabled(
            pinyin_key == "ziranma" && selected.is_none() && config.general.moqi_flykeys,
        );
        set_checked(&self.flykey_feedback, config.general.flykey_feedback);
        self.flykey_feedback.setEnabled(
            selected.is_none()
                && (config.general.scheme().is_shuangpin()
                    || config.general.custom_shuangpin().is_some()),
        );
        set_checked(&self.short_words, config.general.moqi_short_words);
        self.short_words
            .setEnabled(pinyin_key == "ziranma" && selected.is_none());
        set_checked(&self.super_two, config.general.moqi_super_two);
        self.super_two
            .setEnabled(pinyin_key == "ziranma" && selected.is_none());
        set_checked(&self.super_four, config.general.moqi_super_four);
        self.super_four
            .setEnabled(pinyin_key == "ziranma" && selected.is_none());
        set_checked(&self.super_three, config.general.moqi_super_three);
        self.super_three
            .setEnabled(pinyin_key == "ziranma" && selected.is_none());
        set_checked(&self.short_code_hints, config.general.short_code_hints);
        self.short_code_hints.setEnabled(
            pinyin_key == "ziranma"
                && selected.is_none()
                && (config.general.moqi_short_words
                    || config.general.moqi_super_two
                    || config.general.moqi_super_three
                    || config.general.moqi_super_four),
        );
        self.raw.setEnabled(
            config.general.scheme().is_shuangpin() || config.general.custom_shuangpin().is_some(),
        );
        set_checked(&self.chord, config.general.chord_enabled);
        let supported = matches!(pinyin_key, "ziranma" | "xiaohe") && selected.is_none();
        self.chord.setEnabled(supported);
        self.chord_window
            .setEnabled(supported && config.general.chord_enabled);
        set_checked(&self.chord_feedback, config.general.chord_feedback);
        self.chord_feedback
            .setEnabled(supported && config.general.chord_enabled);
        self.chord_feedback_time.setEnabled(
            (supported && config.general.chord_enabled && config.general.chord_feedback)
                || (pinyin_key == "ziranma"
                    && selected.is_none()
                    && config.general.moqi_flykeys
                    && config.general.flykey_feedback),
        );
        let duration = config.general.chord_feedback_ms();
        let mut durations: Vec<String> = GeneralConfig::CHORD_FEEDBACK_TIMES
            .iter()
            .map(|ms| format!("{ms} 毫秒{}", if *ms == 650 { "（默认）" } else { "" }))
            .collect();
        let selected_duration = GeneralConfig::CHORD_FEEDBACK_TIMES
            .iter()
            .position(|ms| *ms == duration)
            .unwrap_or_else(|| {
                durations.push(format!("{duration} 毫秒（自定义）"));
                durations.len() - 1
            });
        set_items(&self.chord_feedback_time, &durations);
        select(&self.chord_feedback_time, Some(selected_duration));
        let delay = config.general.chord_window_ms();
        let mut windows: Vec<String> = GeneralConfig::CHORD_WINDOWS_MS
            .iter()
            .map(|ms| format!("{ms} 毫秒{}", if *ms == 30 { "（默认）" } else { "" }))
            .collect();
        let chosen = GeneralConfig::CHORD_WINDOWS_MS
            .iter()
            .position(|ms| *ms == delay)
            .unwrap_or_else(|| {
                windows.push(format!("{delay} 毫秒（自定义）"));
                windows.len() - 1
            });
        set_items(&self.chord_window, &windows);
        select(&self.chord_window, Some(chosen));
        set_checked(&self.show_aux, config.general.aux_code_show);
        select(
            &self.aux_hint,
            qingjian_core::AuxHintMode::ALL
                .iter()
                .position(|m| *m == config.general.aux_hint),
        );
        self.aux_hint.setEnabled(config.aux_code.enabled);
        select(
            &self.aux_match,
            qingjian_core::AuxMatchMode::ALL
                .iter()
                .position(|m| *m == config.aux_code.match_mode),
        );
        self.aux_match.setEnabled(config.aux_code.enabled);
        set_checked(&self.positioned_aux, config.aux_code.positioned);
        self.positioned_aux.setEnabled(config.aux_code.enabled);
        set_checked(&self.aux_auto_commit, config.aux_code.auto_commit);
        self.aux_auto_commit.setEnabled(config.aux_code.enabled);
        set_checked(&self.aux_top, config.aux_code.top);
        self.aux_top.setEnabled(config.aux_code.enabled);
        *self.pinyin_choices.borrow_mut() = pinyin;
        *self.code_choices.borrow_mut() = codes;
        *self.aux_choices.borrow_mut() = aux;
    }

    pub fn choice(&self, setting: Setting, index: usize) -> Option<String> {
        match setting {
            Setting::Scheme => &self.pinyin_choices,
            Setting::CodeScheme => &self.code_choices,
            Setting::AuxScheme => &self.aux_choices,
            _ => return None,
        }
        .borrow()
        .get(index)
        .map(|(id, _)| id.clone())
    }
}
fn sync_popup(popup: &NSPopUpButton, choices: &[(String, String)], key: &str) {
    set_items(
        popup,
        &choices
            .iter()
            .map(|(_, label)| label.clone())
            .collect::<Vec<_>>(),
    );
    select(
        popup,
        choices.iter().position(|(id, _)| id == key).or(Some(0)),
    );
}
