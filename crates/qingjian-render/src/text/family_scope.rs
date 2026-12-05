//! 独立组件的临时字族作用域；正常返回、错误或 panic 都恢复候选画笔的字体选择。

use super::TextPainter;
use crate::theme::FontFamilies;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

pub(crate) struct FamilyScope<'a> {
    painter: &'a mut TextPainter,

    families: Option<Arc<FontFamilies>>,

    resolved: Vec<Option<String>>,
}

impl<'a> FamilyScope<'a> {
    pub fn new(painter: &'a mut TextPainter, names: &[&str]) -> Self {
        let families = painter.families.take();
        let resolved = std::mem::take(&mut painter.resolved);
        painter.resolved = names.iter().map(|name| painter.family_name(name)).collect();
        Self {
            painter,
            families,
            resolved,
        }
    }
}

impl Deref for FamilyScope<'_> {
    type Target = TextPainter;
    fn deref(&self) -> &Self::Target {
        self.painter
    }
}

impl DerefMut for FamilyScope<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.painter
    }
}

impl Drop for FamilyScope<'_> {
    fn drop(&mut self) {
        self.painter.families = self.families.take();
        self.painter.resolved = std::mem::take(&mut self.resolved);
    }
}
