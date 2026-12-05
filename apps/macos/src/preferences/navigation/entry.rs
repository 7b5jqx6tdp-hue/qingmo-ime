//! 搜索项仅保存控件名称与可选项，不读取文本框中的个人内容或密钥。
use super::super::Setting;
use objc2::{Message, rc::Retained};
use objc2_app_kit::{NSButton, NSControl, NSPopUpButton, NSView};
pub struct SearchEntry {
    pub title: String,

    pub terms: String,

    pub page: usize,

    pub setting: Setting,

    pub control: Retained<NSView>,

    pub subpage: Option<usize>,
}
pub fn collect(view: &NSView, page: usize, subpage: Option<usize>, output: &mut Vec<SearchEntry>) {
    if view.isHidden() {
        return;
    }
    if let Some(control) = view.downcast_ref::<NSControl>()
        && let Some(setting) = Setting::from_tag(control.tag())
    {
        let tooltip = view
            .toolTip()
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty());
        let button_title = view
            .downcast_ref::<NSButton>()
            .map(|b| b.title().to_string())
            .filter(|s| !s.is_empty());
        let name = if view.downcast_ref::<NSPopUpButton>().is_some()
            || button_title
                .as_deref()
                .is_some_and(|title| matches!(title, "+" | "−" | "-"))
        {
            tooltip.clone().or(button_title)
        } else {
            button_title.or(tooltip.clone())
        }
        .unwrap_or_else(|| {
            if setting == Setting::Font {
                "候选字体".into()
            } else {
                format!("{setting:?}")
            }
        });
        let options = view
            .downcast_ref::<NSPopUpButton>()
            .map(|p| {
                p.itemTitles()
                    .iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        output.push(SearchEntry {
            title: name.clone(),
            terms: format!("{name} {} {options}", tooltip.unwrap_or_default()).to_lowercase(),
            page,
            setting,
            control: view.retain(),
            subpage,
        });
    }
    for child in view.subviews() {
        collect(&child, page, subpage, output);
    }
}
