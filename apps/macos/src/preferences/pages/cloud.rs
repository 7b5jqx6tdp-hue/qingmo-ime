//! 「云服务」页：本地整句模型开关，云联想开关、云端词格数、接口地址 / 模型 / 密钥、测试连接。

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSButton, NSPopUpButton, NSSecureTextField, NSTextField};
use objc2_foundation::NSString;
use qingjian_platform::{CandidateSearchSource, Config, LocalModelKind};

use crate::preferences::controls::{
    button, checkbox, note, row_checkbox, row_control, row_popup, secure_field, select,
    set_checked, small_label, text_field,
};
use crate::preferences::layout::{Layout, PAGE_PADDING, ROW_HEIGHT};
use crate::preferences::setting::Setting;
use crate::preferences::target::PreferencesTarget;

/// 云端词槽位弹出菜单的上限（配置文件里可以填更大，菜单只列到这）。
const MAX_CLOUD_SLOTS: usize = 4;

pub struct CloudPage {
    /// 本地整句模型开关。
    local_model: Retained<NSButton>,

    local_kind: Retained<NSPopUpButton>,

    local_strength: Retained<NSTextField>,

    local_context: Retained<NSTextField>,

    local_delay: Retained<NSTextField>,

    local_generation: Retained<NSButton>,

    local_search: Retained<NSButton>,

    local_search_source: Retained<NSPopUpButton>,

    local_status: Retained<NSTextField>,

    /// 云联想开关。
    enabled: Retained<NSButton>,

    automatic: Retained<NSButton>,

    /// 云端词槽位数（0–4）。
    slots: Retained<NSPopUpButton>,

    /// 接口地址。
    base_url: Retained<NSTextField>,

    /// 模型名。
    model: Retained<NSTextField>,

    /// 密钥输入框，永远不回显已有值。
    api_key: Retained<NSSecureTextField>,

    /// 「测试连接」按钮。
    test: Retained<NSButton>,
}

impl CloudPage {
    pub fn build(layout: &mut Layout, mtm: MainThreadMarker, target: &PreferencesTarget) -> Self {
        let local_model = checkbox(mtm, "本地整句模型", Setting::LocalModelEnabled, target);
        row_checkbox(layout, &local_model);
        note(
            layout,
            mtm,
            "安装本地模型后可用，未提供模型时显示为不可用。不会自动下载；关闭后使用现有词库与个人学习。",
        );
        let local_kind = row_popup(
            layout,
            mtm,
            "本地模型",
            &[
                "自动（通变优先）".into(),
                "通变 · 参考拼音".into(),
                "知微 · 参考前文".into(),
            ],
            Setting::LocalModelKind,
            target,
        );
        let local_strength = text_field(mtm, Setting::LocalModelStrength, target);
        row_control(layout, mtm, "模型影响（0–100）", &local_strength);
        note(
            layout,
            mtm,
            "0 不参与重排；50 均衡，75 较强。数字表示影响程度，不是准确率；按回车保存。主动选词的学习仍优先，自动生成新句另行控制。",
        );
        let local_context = text_field(mtm, Setting::LocalModelContext, target);
        row_control(layout, mtm, "参考前文长度（字）", &local_context);
        note(
            layout,
            mtm,
            "范围 0–64，默认 64。只影响知微：0 仅看当前候选，32 参考较短前文；通变按拼音判断，不使用前文。按回车保存，全程在本机处理。",
        );
        let local_delay = text_field(mtm, Setting::LocalModelDelay, target);
        row_control(layout, mtm, "最多等待（毫秒）", &local_delay);
        note(
            layout,
            mtm,
            "范围 50–2000，默认 500。等待在后台进行；超时保留词库候选，翻页或移动高亮后不自动替换当前选择。",
        );
        let local_generation = checkbox(
            mtm,
            "允许通变补出新句（实验）",
            Setting::LocalModelGeneration,
            target,
        );
        row_checkbox(layout, &local_generation);
        let local_search = checkbox(
            mtm,
            "补充长句候选（实验）",
            Setting::LocalModelSearch,
            target,
        );
        row_checkbox(layout, &local_search);
        note(
            layout,
            mtm,
            "只用当前词库无需额外资源；也可保留原试点的词序补充。两种方式都保留原候选，再交给本地模型排序；关闭总开关即可恢复原搜索。",
        );
        let local_search_source = row_popup(
            layout,
            mtm,
            "候选补充方式",
            &["只用当前词库（推荐）".into(), "当前词库＋词序资源".into()],
            Setting::LocalModelSearchSource,
            target,
        );
        let local_status = small_label(mtm, "本地模型已关闭。");
        local_status.setUsesSingleLineMode(false);
        layout.place(
            &local_status,
            PAGE_PADDING,
            layout.inner_width(),
            ROW_HEIGHT * 3.0,
        );
        layout.next_row(ROW_HEIGHT * 3.0);
        let help = button(mtm, "本地模型使用说明", Setting::LocalModelHelp, target);
        layout.place(&help, PAGE_PADDING, 180.0, ROW_HEIGHT + 4.0);
        layout.next_row(ROW_HEIGHT + 12.0);
        let enabled = checkbox(mtm, "启用云联想", Setting::CloudEnabled, target);
        row_checkbox(layout, &enabled);
        note(
            layout,
            mtm,
            "开启后组句时会把光标附近的几十个字发给下面的服务，让模型补全整句、联想下文；密码框里绝不发送。菜单栏图标旁会带一个云朵。",
        );
        let automatic = checkbox(mtm, "停顿后自动联想", Setting::PredictAutomatic, target);
        row_checkbox(layout, &automatic);
        note(
            layout,
            mtm,
            "关闭后不自动请求组句联想，可用按需键触发；选区翻译和释义兜底仍可使用云服务。私密输入不发送。",
        );
        let slot_titles: Vec<String> = (0..=MAX_CLOUD_SLOTS)
            .map(|n| match n {
                0 => "不要（只要整句补全）".to_owned(),
                n => format!("{n} 格"),
            })
            .collect();
        let slots = row_popup(
            layout,
            mtm,
            "云端词位置",
            &slot_titles,
            Setting::CloudSlots,
            target,
        );
        note(
            layout,
            mtm,
            "云端词到了只补进第一页末尾这几格（比如 2 就是 8、9），前面的本地候选不动；没到就什么都不变，翻页后全是本地候选。",
        );
        let base_url = text_field(mtm, Setting::BaseUrl, target);
        row_control(layout, mtm, "接口地址", &base_url);
        let model = text_field(mtm, Setting::Model, target);
        row_control(layout, mtm, "模型", &model);
        let api_key = secure_field(mtm, Setting::ApiKey, target);
        row_control(layout, mtm, "API 密钥", &api_key);
        note(
            layout,
            mtm,
            "文本框按回车保存。密钥只保存在这台电脑上，不会随配置文件导出，也不显示已填的值。",
        );
        let test = button(mtm, "测试连接", Setting::TestCloud, target);
        layout.place(&test, PAGE_PADDING, 120.0, ROW_HEIGHT + 4.0);
        layout.next_row(ROW_HEIGHT + 4.0);
        note(
            layout,
            mtm,
            "按测试按钮会向所选服务发送一条最小请求，结果显示在窗口底部。请先保存地址、模型与密钥。",
        );
        Self {
            local_model,
            local_kind,
            local_strength,
            local_context,
            local_delay,
            local_generation,
            local_search,
            local_search_source,
            local_status,
            enabled,
            automatic,
            slots,
            base_url,
            model,
            api_key,
            test,
        }
    }

    /// `key_present` 是密钥已经有了（环境或配置里）；密钥框永远不回显值，只换占位文字。
    /// `model_present` 是包里或用户目录里有模型文件，没有就把本地模型的勾选灰掉；云联想关着时它下面的项全灰。
    pub fn sync(&self, config: &Config, key_present: bool, model_present: bool) {
        let selection = config.model.kind.select(
            crate::app::paths::p2c_model_path(),
            crate::app::paths::model_path(),
        );
        let selected = selection.is_some();
        let context_supported = selection.map(|(kind, _)| kind).unwrap_or(config.model.kind)
            != LocalModelKind::Tongbian;
        set_checked(&self.local_model, config.model.enabled);
        self.local_model
            .setEnabled(selected || config.model.enabled);
        self.local_kind.setEnabled(model_present);
        select(
            &self.local_kind,
            LocalModelKind::ALL
                .iter()
                .position(|kind| *kind == config.model.kind),
        );
        self.local_strength
            .setStringValue(&NSString::from_str(&config.model.strength.to_string()));
        self.local_context
            .setStringValue(&NSString::from_str(&config.model.context_chars.to_string()));
        self.local_context.setEnabled(context_supported);
        self.local_delay
            .setStringValue(&NSString::from_str(&config.model.max_delay_ms.to_string()));
        set_checked(&self.local_search, config.model.candidate_search);
        self.local_search
            .setEnabled(config.model.enabled && config.model.strength > 0);
        select(
            &self.local_search_source,
            CandidateSearchSource::ALL
                .iter()
                .position(|source| *source == config.model.candidate_search_source),
        );
        self.local_search_source
            .setEnabled(config.model.enabled && config.model.strength > 0);
        set_checked(&self.local_generation, config.model.generation);
        self.local_generation
            .setEnabled(config.model.kind != LocalModelKind::Zhiwei);
        set_checked(&self.enabled, config.predict.enabled);
        let cloud = config.predict.enabled;
        set_checked(&self.automatic, config.predict.automatic);
        self.automatic.setEnabled(cloud);
        self.slots.setEnabled(cloud);
        self.base_url.setEnabled(cloud);
        self.model.setEnabled(cloud);
        self.api_key.setEnabled(cloud);
        self.test.setEnabled(cloud);
        select(&self.slots, Some(config.predict.slots.min(MAX_CLOUD_SLOTS)));
        self.base_url
            .setStringValue(&NSString::from_str(&config.predict.base_url));
        self.model
            .setStringValue(&NSString::from_str(&config.predict.model));
        self.api_key.setStringValue(&NSString::from_str(""));
        let hint = if key_present {
            "已设置，输入新值可替换"
        } else {
            "未设置"
        };
        self.api_key
            .setPlaceholderString(Some(&NSString::from_str(hint)));
    }

    pub fn set_model_status(&self, text: &str) {
        self.local_status.setStringValue(&NSString::from_str(text));
    }
}
