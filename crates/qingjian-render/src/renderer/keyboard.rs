//! 键位提示的独立静态位图；复用现有字体和画布，不改变候选窗的场景与动画状态。

use super::{Rendered, Renderer};
use crate::text::TextStyle;
use crate::{Color, FontSpec, Keyboard, KeycapState, Theme, canvas::Canvas};

impl Renderer {
    pub fn render_keyboard(
        &mut self,
        keyboard: &Keyboard,
        theme: &Theme,
        scale: f32,
        zoom: f32,
    ) -> Result<Rendered, crate::RenderError> {
        let s = scale * zoom.clamp(0.5, 2.0);
        let width = (640.0 * s).ceil() as u32;
        let root_rows = keyboard
            .rows
            .iter()
            .flatten()
            .map(|cap| cap.roots.len().div_ceil(3))
            .max()
            .unwrap_or(0);
        let key_height = (28.0 + root_rows as f32 * 18.0).max(76.0);
        let row_height = key_height + 6.0;
        let height = ((20.0 + keyboard.rows.len() as f32 * row_height) * s).ceil() as u32;
        let mut canvas = Canvas::new(width, height)?;
        self.text.use_families(theme.families());
        let spec = &theme.file().status;
        let background = theme.color(&spec.background);
        let foreground = theme.color(&spec.normal);
        let accent = theme.color(&spec.emphasized);
        canvas.fill_round_rect(0.0, 0.0, width as f32, height as f32, 10.0 * s, background);
        let key_font = TextStyle::new(
            FontSpec::new(13.0, 16.0).scaled(s),
            13.0,
            foreground,
            theme.text_gamma(),
        );
        let accent_font = TextStyle::new(
            FontSpec::new(12.0, 15.0).scaled(s),
            12.0,
            accent,
            theme.text_gamma(),
        );
        let dim = Color::rgba(foreground.r, foreground.g, foreground.b, 100);
        let dim_font = TextStyle::new(
            FontSpec::new(12.0, 15.0).scaled(s),
            12.0,
            dim,
            theme.text_gamma(),
        );
        for (row, keys) in keyboard.rows.iter().enumerate() {
            let offset = [0.0, 0.3, 0.8].get(row).copied().unwrap_or(0.0);
            for (col, cap) in keys.iter().enumerate() {
                let x = (10.0 + (col as f32 + offset) * 62.0) * s;
                let y = (9.0 + row as f32 * row_height) * s;
                let highlighted = matches!(cap.state, KeycapState::Pressed | KeycapState::Next(_));
                let fill = if highlighted {
                    Color::rgba(accent.r, accent.g, accent.b, 55)
                } else {
                    Color::rgba(foreground.r, foreground.g, foreground.b, 12)
                };
                canvas.fill_round_rect(x, y, 58.0 * s, key_height * s, 5.0 * s, fill);
                self.text
                    .draw(&mut canvas, &cap.label, &key_font, x + 4.0 * s, y + 3.0 * s);
                if let Some(corner) = &cap.corner {
                    self.text
                        .draw(&mut canvas, corner, &accent_font, x + 32.0 * s, y + 3.0 * s);
                }
                if !cap.roots.is_empty() {
                    let cols = 3usize;
                    for (i, root) in cap.roots.iter().enumerate() {
                        root.draw(
                            &mut canvas,
                            x + (3.0 + (i % cols) as f32 * 18.0) * s,
                            y + (22.0 + (i / cols) as f32 * 18.0) * s,
                            17.0 * s,
                            foreground,
                        );
                    }
                } else {
                    let lines = match &cap.state {
                        KeycapState::Next(value) => vec![value.clone()],
                        _ => cap.lines.clone(),
                    };
                    let style = if matches!(cap.state, KeycapState::Dimmed) {
                        &dim_font
                    } else {
                        &accent_font
                    };
                    for (i, line) in lines.iter().take(3).enumerate() {
                        self.text.draw(
                            &mut canvas,
                            line,
                            style,
                            x + 4.0 * s,
                            y + (23.0 + i as f32 * 16.0) * s,
                        );
                    }
                }
            }
        }
        Ok(Rendered {
            pixmap: canvas.into_pixmap(),
            content_x: 0,
            content_y: 0,
            content_width: width,
            content_height: height,
            scale,
            next_frame: None,
            hits: Vec::new(),
        })
    }
}
