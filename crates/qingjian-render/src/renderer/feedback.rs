//! 成功反馈按确认过的独立视觉规格绘制；内容矩形与柔和阴影留边分别返回。

use super::{Rendered, Renderer};
use crate::canvas::Canvas;
use crate::text::TextStyle;
use crate::theme::{FamilyId, FontWeight};
use crate::{Color, FontSpec, RenderError, Theme};
use std::path::PathBuf;

const MONO: [&str; 5] = [
    ".SF NS Mono",
    "SF Mono",
    "Menlo",
    "Consolas",
    "DejaVu Sans Mono",
];

impl Renderer {
    /// 由平台在配置阶段提供字体文件，按键处理不加载字体。
    pub fn load_feedback_fonts(&mut self, mut files: impl FnMut(&str) -> Vec<PathBuf>) {
        for name in MONO {
            if !self.text.has_family(name) {
                self.text.load_fonts(&files(name));
            }
            if self.text.has_family(name) {
                break;
            }
        }
    }

    pub fn render_feedback(
        &mut self,
        input: &str,
        output: &str,
        theme: &Theme,
        scale: f32,
    ) -> Result<Rendered, RenderError> {
        let mono = MONO
            .into_iter()
            .find(|name| self.text.has_family(name))
            .unwrap_or(".SF NS");
        let ui = [".SF NS", "Segoe UI", "DejaVu Sans"]
            .into_iter()
            .find(|name| self.text.has_family(name))
            .unwrap_or(mono);
        let mut text = self.text.named_families(&[mono, ui]);
        // 徽标使用独立浅深色与等宽字体，不继承状态条分隔线或候选字体。
        let (paper, ink, muted, line, shadow) = if theme.is_dark() {
            (
                Color::rgb(30, 40, 43),
                Color::rgb(198, 225, 228),
                Color::rgb(155, 184, 191),
                Color::rgb(59, 83, 91),
                Color::gray(0, 96),
            )
        } else {
            (
                Color::rgb(251, 252, 251),
                Color::rgb(49, 91, 98),
                Color::rgb(103, 130, 138),
                Color::rgb(220, 231, 232),
                Color::rgba(23, 62, 73, 32),
            )
        };
        let left = TextStyle::new(
            FontSpec::new(12.0, 24.0).scaled(scale),
            12.0,
            muted,
            theme.text_gamma(),
        );
        let mut arrow_font = FontSpec::new(13.0, 24.0);
        arrow_font.family = FamilyId(1);
        let arrow = TextStyle::new(arrow_font.scaled(scale), 13.0, muted, theme.text_gamma());
        let mut right_font = FontSpec::new(15.0, 24.0);
        right_font.weight = FontWeight(500);
        let right = TextStyle::new(right_font.scaled(scale), 15.0, ink, theme.text_gamma());
        let left_width = text.measure(input, &left).width;
        let arrow_width = text.measure("→", &arrow).width;
        let width = (left_width + arrow_width + text.measure(output, &right).width + 44.0 * scale)
            .ceil() as u32;
        let height = (34.0 * scale).ceil() as u32;
        let pad = (24.0 * scale).ceil() as u32;
        let (w, h) = (width + pad * 2, height + pad * 2);
        let (x, y) = (pad as f32, pad as f32);
        let mut mask = Canvas::new(w, h)?;
        mask.fill_round_rect(
            x,
            y + 3.0 * scale,
            width as f32,
            height as f32,
            9.0 * scale,
            Color::gray(255, 255),
        );
        let mask = mask.into_pixmap();
        let mut alpha: Vec<u8> = mask.pixels().iter().map(|p| p.alpha()).collect();
        crate::shadow::blur(&mut alpha, w as usize, h as usize, 10.0 * scale);
        let mut layer = crate::Pixmap::new(w, h).ok_or(RenderError::InvalidSize {
            width: w,
            height: h,
        })?;
        for (pixel, alpha) in layer.pixels_mut().iter_mut().zip(alpha) {
            *pixel = shadow.premultiplied(alpha);
        }
        let mut canvas = Canvas::from_pixmap(layer);
        canvas.fill_round_rect(x, y, width as f32, height as f32, 9.0 * scale, line);
        canvas.fill_round_rect(
            x + scale,
            y + scale,
            width as f32 - 2.0 * scale,
            height as f32 - 2.0 * scale,
            8.0 * scale,
            paper,
        );
        let text_y = y + 5.0 * scale;
        let text_x = x + 13.0 * scale;
        text.draw(&mut canvas, input, &left, text_x, text_y);
        text.draw(
            &mut canvas,
            "→",
            &arrow,
            text_x + left_width + 9.0 * scale,
            text_y,
        );
        text.draw(
            &mut canvas,
            output,
            &right,
            text_x + left_width + arrow_width + 18.0 * scale,
            text_y,
        );
        Ok(Rendered {
            pixmap: canvas.into_pixmap(),
            content_x: pad,
            content_y: pad,
            content_width: width,
            content_height: height,
            scale,
            next_frame: None,
            hits: Vec::new(),
        })
    }
}
