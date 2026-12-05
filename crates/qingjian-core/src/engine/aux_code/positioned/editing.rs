//! 原键增删后的锚点迁移与失效；不把序号当作持久位置。
use super::LocalAuxConstraint;
use crate::engine::Engine;
use std::ops::Range;

impl Engine {
    pub fn set_positioned_aux(&mut self, enabled: bool) {
        if self.positioned_enabled == enabled {
            return;
        }
        self.positioned_enabled = enabled;
        self.positioned_configuration_changed();
    }

    pub fn set_positioned_aux_keys(
        &mut self,
        keys: super::PositionedAuxKeys,
    ) -> Result<(), String> {
        keys.validate()?;
        self.positioned_keys = keys;
        Ok(())
    }

    pub(in crate::engine) fn positioned_configuration_changed(&mut self) {
        self.positioned_configuration = self.positioned_configuration.wrapping_add(1);
        self.clear_positioned_aux();
    }

    pub(in crate::engine) fn positioned_changed(&mut self) {
        self.positioned.configuration = self.positioned_configuration;
        self.positioned_version = self.positioned_version.wrapping_add(1);
        self.neural_cache.borrow_mut().cancel_pending();
        if self.positioned_enabled {
            self.cancel_prediction();
        }
        self.invalidate_rescoring_decisions();
    }

    pub(in crate::engine) fn clear_positioned_aux(&mut self) {
        if self.positioned.stage.is_some() {
            self.aux_code = None;
        }
        self.positioned = super::PositionedState::default();
        self.positioned_changed();
    }

    pub(in crate::engine) fn positioned_rebase(&mut self, removed: Range<usize>, added: usize) {
        if self.positioned.saved.is_empty() && self.positioned.stage.is_none() {
            return;
        }
        self.positioned.stage = None;
        let shift = added as isize - removed.len() as isize;
        self.positioned.saved.retain_mut(|c| {
            if c.input_span.end <= removed.start {
                return true;
            }
            if c.input_span.start >= removed.end {
                c.input_span = c.input_span.start.saturating_add_signed(shift)
                    ..c.input_span.end.saturating_add_signed(shift);
                return true;
            }
            false
        });
        self.positioned_changed();
    }

    pub(in crate::engine) fn positioned_validate(&mut self) {
        if self.positioned.saved.is_empty() {
            return;
        }
        let mut offset = 0;
        let units: Vec<_> = match self.decode(self.composition.text()) {
            Some(crate::engine::decoded::EngineDecoded::Shuangpin(decoded)) => decoded
                .units()
                .iter()
                .filter_map(|unit| {
                    let span = offset..offset + unit.keys.len();
                    offset = span.end;
                    (unit.complete && !unit.is_separator()).then_some(span)
                })
                .collect(),
            _ => Vec::new(),
        };
        self.positioned
            .saved
            .retain(|c| units.contains(&c.input_span));
    }

    pub fn apply_positioned_aux_at(&mut self, ordinal: usize, prefix: &str) -> Result<(), String> {
        self.positioned_available()?;
        if !prefix.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err("辅码只接受小写英文字母".into());
        }
        let span = ordinal
            .checked_sub(1)
            .and_then(|n| self.positioned_units().get(n).cloned())
            .ok_or("音节序号越界")?;
        self.positioned.saved.retain(|c| c.input_span != span);
        if !prefix.is_empty() {
            self.positioned.saved.push(LocalAuxConstraint {
                input_span: span,
                prefix: prefix.into(),
            });
        }
        self.positioned_changed();
        Ok(())
    }

    pub fn restore_positioned_aux(
        &mut self,
        constraints: &[LocalAuxConstraint],
    ) -> Result<(), String> {
        self.positioned_available()?;
        let units = self.positioned_units();
        if constraints.iter().any(|c| {
            !units.contains(&c.input_span)
                || c.prefix.is_empty()
                || !c.prefix.bytes().all(|b| b.is_ascii_lowercase())
        }) {
            return Err("定位约束与完整双拼音节不对齐".into());
        }
        let mut saved = Vec::<LocalAuxConstraint>::new();
        for c in constraints {
            saved.retain(|old| old.input_span != c.input_span);
            saved.push(c.clone());
        }
        self.positioned.saved = saved;
        self.positioned_changed();
        Ok(())
    }
}
