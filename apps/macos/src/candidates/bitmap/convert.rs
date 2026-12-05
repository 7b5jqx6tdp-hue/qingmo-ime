//! 壳的帧类型 → 渲染器的帧类型。两边字段一一对应，spike 定型后壳直接用渲染器的类型，这层就没了。

use crate::candidates::frame::Frame;
use crate::candidates::preedit::{Preedit, PreeditStyle};
use crate::candidates::row::{Row, Tone};

pub(super) fn frame(frame: &Frame) -> qingjian_render::Frame {
    qingjian_render::Frame {
        preedit: frame.preedit.as_ref().map(preedit),
        rows: frame.rows.iter().map(row).collect(),
        highlighted: Some(frame.highlighted),
        columns: frame.columns,
        column_ems: frame.column_ems.clone(),
        footer: frame.footer.clone(),
        sentence: frame.sentence.clone(),
        status: frame.status.clone(),
        mode: frame.mode.clone(),
    }
}

fn preedit(preedit: &Preedit) -> qingjian_render::Preedit {
    qingjian_render::Preedit {
        segments: preedit
            .segments
            .iter()
            .map(|segment| qingjian_render::PreeditSegment {
                text: segment.text.clone(),
                style: match segment.style {
                    PreeditStyle::Typed => qingjian_render::PreeditStyle::Typed,
                    PreeditStyle::Rest => qingjian_render::PreeditStyle::Rest,
                    PreeditStyle::Struck => qingjian_render::PreeditStyle::Struck,
                    PreeditStyle::AuxCode => qingjian_render::PreeditStyle::AuxCode,
                },
            })
            .collect(),
        cursor: preedit.cursor,
    }
}

fn row(row: &Row) -> qingjian_render::Row {
    qingjian_render::Row {
        index: row.index.clone(),
        text: row.text.clone(),
        code: None,
        annotation: row
            .annotation
            .iter()
            .map(|(text, tone)| {
                let tone = match tone {
                    Tone::Gloss => qingjian_render::Tone::Gloss,
                    Tone::Fresh => qingjian_render::Tone::Fresh,
                    Tone::Faint => qingjian_render::Tone::Faint,
                    Tone::Pos => qingjian_render::Tone::Pos,
                    Tone::Separator => qingjian_render::Tone::Separator,
                };
                (text.clone(), tone)
            })
            .collect(),
        cloud: row.cloud,
    }
}

#[cfg(test)]
mod tests {
    use super::preedit;
    use crate::candidates::preedit::Preedit;
    use qingjian_core::{MarkedKind, MarkedSegment};

    #[test]
    fn local_auxiliary_style_and_mid_sentence_cursor_reach_the_renderer() {
        let marked = [
            MarkedSegment::new("shi", MarkedKind::Typed),
            MarkedSegment::new("[oc]", MarkedKind::AuxCode),
            MarkedSegment::new("'zai", MarkedKind::Typed),
        ];
        let native = Preedit::from_marked(&marked, 6).unwrap();
        let frame = preedit(&native);
        assert_eq!(frame.before_cursor(), "shi[oc");
        assert_eq!(frame.text(), "shi[oc]'zai");
        assert_eq!(
            frame.segments[1].style,
            qingjian_render::PreeditStyle::AuxCode
        );
    }
}
