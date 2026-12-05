//! 定位菜单与编辑事务；Enter 只保存，普通候选确认仍由原提交入口负责。
use super::{PositionedAuxView, PositionedStage};
use crate::engine::Engine;

impl Engine {
    pub(in crate::engine) fn positioned_available(&self) -> Result<(), String> {
        if !self.positioned_enabled {
            return Err("尚未开启句中定位辅码".into());
        }
        if self.shuangpin.is_none() || self.zhuyin || !self.phonetic || self.code.is_some() {
            return Err("定位辅码目前仅支持纯拼音双拼".into());
        }
        if !self.aux_enabled || self.aux_codes.is_empty() {
            return Err("没有可用的单字辅码表".into());
        }
        if self.english_mode || self.raw_mode() || self.question_mode() || self.expression_mode() {
            return Err("当前输入模式不支持定位辅码".into());
        }
        if self.composition.cursor() != self.composition.text().len() {
            return Err("请先将输入光标移到末尾".into());
        }
        if self.composition.is_empty()
            || self
                .decode(self.composition.text())
                .is_none_or(|d| !d.is_complete())
        {
            return Err("请先输入完整双拼音节".into());
        }
        Ok(())
    }

    /// 壳在普通辅码分发前调用。返回 true 表示菜单已处理该字符，不能继续选词或上屏。
    pub fn positioned_aux_text(&mut self, key: char) -> bool {
        if !self.positioned_enabled {
            return false;
        }
        if self.positioned.stage.is_none() {
            if key != self.aux_code_key || self.aux_code.as_deref() != Some("") {
                return false;
            }
            self.positioned.message = self.positioned_available().err();
            if self.positioned.message.is_none() {
                self.positioned.stage = Some(PositionedStage::Menu);
                self.positioned_changed();
            }
            return true;
        }
        match self.positioned.stage.clone() {
            Some(PositionedStage::Menu) => {
                self.positioned.message = None;
                if key == self.positioned_keys.locate || key == self.positioned_keys.remove {
                    self.positioned.stage = Some(PositionedStage::Number {
                        remove: key == self.positioned_keys.remove,
                        digits: String::new(),
                    });
                } else if key == self.positioned_keys.clear {
                    self.clear_positioned_aux();
                    self.aux_code = None;
                } else {
                    self.positioned.message = Some("请选择菜单命令，或按 Esc 返回".into());
                }
                true
            }
            Some(PositionedStage::Number { remove, mut digits }) => {
                if key.is_ascii_digit() {
                    if digits.len() < 8 {
                        digits.push(key);
                    }
                    self.positioned.stage = Some(PositionedStage::Number { remove, digits });
                    self.positioned.message = None;
                } else if !remove && key.is_ascii_lowercase() {
                    self.positioned_begin_edit(false, &digits);
                    if matches!(self.positioned.stage, Some(PositionedStage::Edit { .. })) {
                        self.push_aux_code(key);
                    }
                } else {
                    self.positioned.message = Some("请输入有效音节序号，再按 Enter".into());
                }
                true
            }
            Some(PositionedStage::Edit { .. }) => {
                if key.is_ascii_lowercase() {
                    return self.push_aux_code(key);
                }
                // 码编辑里的空格和数字继续走候选确认；其余标点不允许意外上屏。
                !(key == ' ' || key.is_ascii_digit())
            }
            None => false,
        }
    }

    fn positioned_begin_edit(&mut self, remove: bool, digits: &str) {
        let ordinal = digits.parse::<usize>().ok();
        let span = ordinal
            .and_then(|n| n.checked_sub(1))
            .and_then(|n| self.positioned_units().get(n).cloned());
        let Some(span) = span else {
            self.positioned.message = Some("音节序号缺失或越界".into());
            return;
        };
        self.positioned.message = None;
        if remove {
            self.positioned.saved.retain(|c| c.input_span != span);
            self.positioned.stage = None;
            self.aux_code = None;
        } else {
            let old = self
                .positioned
                .saved
                .iter()
                .find(|c| c.input_span == span)
                .map(|c| c.prefix.clone())
                .unwrap_or_default();
            let selected = !old.is_empty();
            self.aux_code = Some(old);
            self.positioned.stage = Some(PositionedStage::Edit {
                span,
                ordinal: ordinal.unwrap_or_default(),
                selected,
            });
        }
        self.positioned_changed();
    }

    pub fn positioned_aux_enter(&mut self) -> bool {
        match self.positioned.stage.clone() {
            Some(PositionedStage::Number { remove, digits }) => {
                self.positioned_begin_edit(remove, &digits)
            }
            Some(PositionedStage::Edit { ordinal, .. }) => {
                let code = self.aux_code().to_owned();
                if let Err(error) = self.apply_positioned_aux_at(ordinal, &code) {
                    self.positioned.message = Some(error);
                    return true;
                }
                self.positioned.stage = None;
                self.aux_code = None;
            }
            Some(PositionedStage::Menu) => {
                self.positioned.message = Some("请选择菜单命令，或按 Esc 返回".into())
            }
            None => return false,
        }
        true
    }

    pub(in crate::engine) fn positioned_backspace(&mut self) -> bool {
        match self.positioned.stage.as_mut() {
            Some(PositionedStage::Number { digits, .. }) => {
                digits.pop();
                self.positioned.message = None;
            }
            Some(PositionedStage::Menu) => self.clear_aux(),
            Some(PositionedStage::Edit { selected, .. }) => {
                if *selected {
                    self.aux_code = Some(String::new());
                    *selected = false;
                } else if let Some(code) = &mut self.aux_code {
                    code.pop();
                }
                self.positioned_changed();
            }
            None => return false,
        }
        true
    }

    pub fn positioned_aux_view(&self) -> Option<PositionedAuxView> {
        if !self.positioned_enabled
            || (self.positioned.saved.is_empty()
                && self.positioned.stage.is_none()
                && self.positioned.message.is_none())
        {
            return None;
        }
        let units = self.positioned_units();
        let summary = self
            .positioned_aux_constraints()
            .iter()
            .filter_map(|c| {
                units
                    .iter()
                    .position(|s| *s == c.input_span)
                    .map(|n| format!("{}:{}", n + 1, c.prefix))
            })
            .collect::<Vec<_>>()
            .join("  ");
        let mut view = PositionedAuxView {
            summary,
            ..PositionedAuxView::default()
        };
        match &self.positioned.stage {
            Some(PositionedStage::Menu) => {
                view.prompt = format!(
                    "{} 定位 · {} 删除 · {} 清空 · Esc 返回",
                    self.positioned_keys.locate,
                    self.positioned_keys.remove,
                    self.positioned_keys.clear
                )
            }
            Some(PositionedStage::Number { remove, digits }) => {
                view.prompt = format!(
                    "{}音节：{}（1–{}）",
                    if *remove { "删除" } else { "定位" },
                    digits,
                    units.len()
                )
            }
            Some(PositionedStage::Edit {
                ordinal, selected, ..
            }) => {
                view.target = Some(*ordinal);
                view.draft = Some(self.aux_code().into());
                view.prompt = format!(
                    "第 {} 音节{} · Enter 保存 · Esc 撤销",
                    ordinal,
                    if *selected {
                        "（旧码已选中）"
                    } else {
                        ""
                    }
                );
            }
            None => {}
        }
        if let Some(message) = &self.positioned.message {
            view.prompt = message.clone();
        }
        (!view.summary.is_empty() || !view.prompt.is_empty()).then_some(view)
    }

    pub fn positioned_aux_menu_active(&self) -> bool {
        matches!(
            self.positioned.stage,
            Some(PositionedStage::Menu | PositionedStage::Number { .. })
        )
    }
}
