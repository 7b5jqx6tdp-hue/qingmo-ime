//! 并击徽标是独立静态位图，不替换候选场景；检查深浅色、Retina 和候选绘制隔离。

use qingjian_render::{FontLibrary, Layout, Renderer, Theme, sample};

#[test]
fn feedback_bitmaps_are_compact_and_do_not_replace_candidate_rendering() {
    let Ok(library) = FontLibrary::system("zh-CN") else {
        return;
    };
    let mut renderer = Renderer::new(library);
    renderer.load_feedback_fonts(|name| {
        if cfg!(target_os = "macos") {
            vec![std::path::PathBuf::from(if name == "Menlo" {
                "/System/Library/Fonts/Menlo.ttc"
            } else {
                "/System/Library/Fonts/SFNSMono.ttf"
            })]
        } else {
            Vec::new()
        }
    });
    let frame = sample::nihao();
    let output = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(&output).unwrap();
    for dark in [false, true] {
        let theme = Theme::light().with_dark(dark).with_animations(false);
        let before = renderer
            .render(&frame, Layout::Vertical, &theme, 2.0)
            .unwrap();
        let badge = renderer.render_feedback("j+i", "e", &theme, 2.0).unwrap();
        assert_eq!(badge.content_height, 68);
        assert!(badge.pixmap.height() > badge.content_height);
        assert!(badge.content_width > 100 && badge.content_width < 400);
        let pixel = |x: u32, y: u32| badge.pixmap.pixel(x, y).unwrap();
        let paper = pixel(badge.content_x + 18, badge.content_y + 34);
        let edge = pixel(badge.content_x + badge.content_width / 2, badge.content_y);
        let expected_paper = if dark { (30, 40, 43) } else { (251, 252, 251) };
        let expected_edge = if dark { (59, 83, 91) } else { (220, 231, 232) };
        assert_eq!((paper.red(), paper.green(), paper.blue()), expected_paper);
        assert_eq!((edge.red(), edge.green(), edge.blue()), expected_edge);
        assert!(badge.hits.is_empty());
        assert!(badge.next_frame.is_none());
        badge
            .pixmap
            .save_png(output.join(if dark {
                "feedback-dark.png"
            } else {
                "feedback-light.png"
            }))
            .unwrap();
        let after = renderer
            .render(&frame, Layout::Vertical, &theme, 2.0)
            .unwrap();
        assert_eq!(before.pixmap.data(), after.pixmap.data());
        assert_eq!(before.hits, after.hits);
        let single = renderer.render_feedback("j+i", "e", &theme, 1.0).unwrap();
        assert_eq!(single.content_height, 34);
        assert!((single.content_width as f32 - badge.content_width as f32 / 2.0).abs() <= 2.0);
    }
}

#[test]
fn feedback_must_not_change_fonts_when_a_retained_candidate_animation_ticks() {
    use std::time::{Duration, Instant};
    let now = Instant::now();
    let theme = Theme::light();
    let make = || {
        let mut renderer = Renderer::new(FontLibrary::system("zh-CN").unwrap());
        renderer.load_feedback_fonts(|_| {
            if cfg!(target_os = "macos") {
                vec![std::path::PathBuf::from(
                    "/System/Library/Fonts/SFNSMono.ttf",
                )]
            } else {
                Vec::new()
            }
        });
        renderer
    };
    let mut reference = make();
    let mut actual = make();
    for renderer in [&mut reference, &mut actual] {
        let mut frame = sample::nihao();
        renderer
            .render_at(&frame, Layout::Vertical, &theme, 2.0, now)
            .unwrap();
        frame.highlighted = Some(1);
        renderer
            .render_at(
                &frame,
                Layout::Vertical,
                &theme,
                2.0,
                now + Duration::from_millis(16),
            )
            .unwrap();
    }
    actual.render_feedback("j+i", "e", &theme, 2.0).unwrap();
    let expected = reference
        .tick_at(now + Duration::from_millis(48))
        .unwrap()
        .expect("样例应包含动画帧");
    let got = actual
        .tick_at(now + Duration::from_millis(48))
        .unwrap()
        .expect("反馈不得结束候选动画");
    assert!(
        got.pixmap.data() == expected.pixmap.data(),
        "反馈字体泄漏进候选的动画重画"
    );
}
