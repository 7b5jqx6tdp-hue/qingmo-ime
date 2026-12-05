//! 原生候选窗的拼音、定位辅码与显示光标。

use super::{CARET_WIDTH, CandidateView, SENTENCE_GAP};
use crate::candidates::frame::Frame;
use crate::candidates::preedit::{Preedit, PreeditStyle};
use objc2_app_kit::{NSAttributedStringNSStringDrawing, NSBezierPath};
use objc2_foundation::{NSPoint, NSRect, NSSize};

impl CandidateView {
    /// 顶部拼音行：各段按样式画、我们自己画光标（不依赖应用画插入点）、右侧整句补全。返回占用高度。
    pub(super) fn draw_top_line(&self, frame: &Frame, y: f64) -> f64 {
        if !frame.has_top_line() {
            return 0.0;
        }
        let theme = self.theme();
        let line_height = self.measure("x", &theme.annotation_font).height;
        let top = y + theme.row_padding;
        let mut x = theme.padding;
        if let Some(preedit) = &frame.preedit {
            x += self.draw_preedit(preedit, x, top, line_height);
            if frame.trailing().is_some() {
                x += SENTENCE_GAP;
            }
        }
        // 整句补全：云朵 + 句子，颜色与本地候选区分；临时状态灰字、不带云朵
        if let Some((text, cloud)) = frame.trailing() {
            let color = if cloud {
                x += self.draw_cloud(x, top, line_height);
                &theme.cloud_color
            } else {
                &theme.gloss_color
            };
            self.draw_text(text, &theme.annotation_font, color, top, x);
        }
        line_height + theme.row_padding * 2.0
    }

    /// 画拼音行的各段与光标，返回占用宽度（含光标）。
    pub(super) fn draw_preedit(
        &self,
        preedit: &Preedit,
        x: f64,
        top: f64,
        line_height: f64,
    ) -> f64 {
        let theme = self.theme();
        let mut cursor_x = x;
        for segment in &preedit.segments {
            let (color, strike) = match segment.style {
                PreeditStyle::Typed => (&theme.gloss_color, false),
                PreeditStyle::Rest => (&theme.pos_color, false),
                PreeditStyle::Struck => (&theme.pos_color, true),
                PreeditStyle::AuxCode => (&theme.pos_color, false),
            };
            let string = self.attributed(&segment.text, &theme.annotation_font, color, strike);
            string.drawAtPoint(NSPoint::new(cursor_x, top));
            if segment.style == PreeditStyle::AuxCode {
                color.set();
                NSBezierPath::fillRect(NSRect::new(
                    NSPoint::new(cursor_x, top + line_height - 1.0),
                    NSSize::new(string.size().width, 0.7),
                ));
            }
            cursor_x += string.size().width;
        }
        let caret_x = x + self
            .measure(&preedit.before_cursor(), &theme.annotation_font)
            .width;
        theme.text_color.set();
        NSBezierPath::fillRect(NSRect::new(
            NSPoint::new(caret_x, top),
            NSSize::new(CARET_WIDTH, line_height),
        ));
        cursor_x - x + CARET_WIDTH
    }
}
