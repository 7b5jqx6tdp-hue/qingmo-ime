//! 候选分页、固定位置与云端槽位的布局测试。

use super::{CandidateLayout, Cell};
use crate::candidate::{Candidate, CandidateKind};

fn local(text: &str) -> Candidate {
    Candidate {
        text: text.into(),
        kind: CandidateKind::Chinese,
        syllables: vec!["zhang".into(), "tao".into()],
        reading: None,
        translation: None,
        aux_code: None,
        aux_hint: None,
    }
}

fn cloud(text: &str) -> Candidate {
    Candidate {
        kind: CandidateKind::Cloud,
        ..local(text)
    }
}

fn texts(cells: &[Cell<'_>]) -> Vec<String> {
    cells
        .iter()
        .map(|cell| match cell {
            Cell::Local(c) => c.text.clone(),
            Cell::Cloud(c) => format!("☁{}", c.text),
            Cell::Empty => "<empty>".into(),
        })
        .collect()
}

fn many(count: usize) -> Vec<Candidate> {
    (0..count).map(|i| local(&format!("本{i}"))).collect()
}

#[test]
fn cloud_words_take_the_end_of_the_first_page_and_only_bump_those_cells() {
    let mut layout = CandidateLayout::new(many(12), 9, 3);
    assert_eq!(
        texts(&layout.page(0)),
        [
            "本0", "本1", "本2", "本3", "本4", "本5", "本6", "本7", "本8"
        ]
    );
    assert_eq!(layout.pages(), 2);

    // 四条云端词只取前三条；前六格不动，原来 7–9 格的本地候选挪到第二页开头
    let filled = layout.set_cloud(vec![cloud("云0"), cloud("云1"), cloud("云2"), cloud("云3")]);
    assert_eq!(filled, 3);
    assert_eq!(
        texts(&layout.page(0)),
        [
            "本0", "本1", "本2", "本3", "本4", "本5", "☁云0", "☁云1", "☁云2"
        ]
    );
    assert_eq!(
        texts(&layout.page(1)),
        ["本6", "本7", "本8", "本9", "本10", "本11"]
    );
    assert_eq!(layout.candidate(6).unwrap().text, "云0");
    assert_eq!(layout.candidate(9).unwrap().text, "本6");
}

#[test]
fn duplicates_of_local_candidates_are_dropped_and_fewer_words_take_fewer_cells() {
    let mut layout = CandidateLayout::new(many(4), 9, 2);
    assert_eq!(layout.set_cloud(vec![cloud("本2"), cloud("云0")]), 1);
    assert_eq!(texts(&layout.page(0)), ["本0", "本1", "本2", "本3", "☁云0"]);
    assert_eq!(layout.local()[2].kind, CandidateKind::Chinese);
    assert_eq!(layout.pages(), 1);
}

#[test]
fn no_words_means_nothing_changes() {
    let mut layout = CandidateLayout::new(many(12), 9, 2);
    assert_eq!(layout.set_cloud(Vec::new()), 0);
    assert_eq!(layout.page(0).len(), 9);
    assert_eq!(texts(&layout.page(1)), ["本9", "本10", "本11"]);
}

#[test]
fn zero_slots_means_no_cloud_cells_at_all() {
    let mut layout = CandidateLayout::new(many(3), 9, 0);
    assert_eq!(layout.set_cloud(vec![cloud("云0")]), 0);
    assert_eq!(texts(&layout.page(0)), ["本0", "本1", "本2"]);
}

#[test]
fn without_local_candidates_the_whole_page_goes_to_the_cloud() {
    let mut layout = CandidateLayout::new(Vec::new(), 9, 2);
    assert_eq!(
        layout.set_cloud(vec![cloud("森"), cloud("淼"), cloud("焱")]),
        3
    );
    assert_eq!(texts(&layout.page(0)), ["☁森", "☁淼", "☁焱"]);
    assert_eq!(layout.candidate(0).unwrap().text, "森");
}

#[test]
fn slots_never_push_the_first_local_candidate_off_the_first_page() {
    let mut layout = CandidateLayout::new(many(5), 3, 5);
    assert_eq!(layout.capacity(), 2);
    layout.set_cloud(vec![cloud("云0"), cloud("云1"), cloud("云2")]);
    assert_eq!(texts(&layout.page(0)), ["本0", "☁云0", "☁云1"]);
    assert_eq!(texts(&layout.page(1)), ["本1", "本2", "本3"]);
}

#[test]
fn sparse_custom_positions_are_layout_cells_not_candidates() {
    let fixed = Candidate {
        kind: CandidateKind::Custom(3),
        ..local("短语")
    };
    let mut layout = CandidateLayout::new(vec![fixed, local("普通")], 5, 2);
    assert_eq!(layout.local().len(), 2);
    assert_eq!(texts(&layout.page(0)), ["普通", "<empty>", "短语"]);
    assert!(layout.candidate(1).is_none());
    assert_eq!(layout.set_cloud(vec![cloud("云")]), 1);
    assert_eq!(texts(&layout.page(0)), ["普通", "<empty>", "短语", "☁云"]);
}

#[test]
fn ninth_position_stays_on_second_page_without_cloud_displacement() {
    let mut layout = CandidateLayout::new(
        vec![Candidate {
            kind: CandidateKind::Custom(9),
            ..local("第九")
        }],
        5,
        2,
    );
    assert_eq!(layout.pages(), 2);
    assert_eq!(layout.capacity(), 0);
    assert_eq!(layout.set_cloud(vec![cloud("云")]), 0);
    assert_eq!(layout.candidate(8).unwrap().text, "第九");
    assert!(layout.candidate(7).is_none());
}

fn emoji(text: &str) -> Candidate {
    Candidate {
        kind: CandidateKind::Emoji,
        reading: Some("本0".into()),
        ..local(text)
    }
}

#[test]
fn one_two_or_three_emoji_fill_the_ninth_slot_backwards() {
    for count in 0..=3 {
        let mut items = many(12);
        items.splice(1..1, ["😀", "😄", "🤣"].into_iter().take(count).map(emoji));
        let layout = CandidateLayout::new(items, 9, 0);
        let first = layout.page(0);
        assert_eq!(first.len(), 9);
        for (index, cell) in first.iter().enumerate() {
            assert_eq!(
                cell.candidate().unwrap().kind == CandidateKind::Emoji,
                index >= 9 - count
            );
        }
        let ordinary: Vec<_> = layout
            .cells()
            .iter()
            .filter_map(|cell| cell.candidate())
            .filter(|c| c.kind != CandidateKind::Emoji)
            .map(|c| c.text.clone())
            .collect();
        assert_eq!(
            ordinary,
            (0..12).map(|i| format!("本{i}")).collect::<Vec<_>>()
        );
        assert_eq!(layout.len(), 12 + count);
    }
}

#[test]
fn short_pages_put_emoji_at_the_actual_end_without_empty_slots() {
    let layout = CandidateLayout::new(vec![local("哭"), emoji("😢"), emoji("😭")], 9, 0);
    assert_eq!(texts(&layout.page(0)), ["哭", "😢", "😭"]);
    assert_eq!(layout.len(), 3);
    assert_eq!(layout.pages(), 1);
}

#[test]
fn small_pages_keep_words_selectable_and_emoji_contiguous() {
    let mut items = many(3);
    items.splice(1..1, ["😀", "😄", "🤣"].into_iter().map(emoji));
    let layout = CandidateLayout::new(items.clone(), 2, 0);
    assert_eq!(texts(&layout.page(0)), ["本0", "😀"]);
    assert_eq!(texts(&layout.page(1)), ["本1", "😄"]);
    assert_eq!(texts(&layout.page(2)), ["本2", "🤣"]);
    let single = CandidateLayout::new(items, 1, 0);
    assert_eq!(
        texts(&single.cells()),
        ["本0", "本1", "本2", "😀", "😄", "🤣"]
    );
}

#[test]
fn cloud_comes_before_emoji_and_leaves_the_reported_prefix_unchanged() {
    let mut items = many(12);
    items.splice(1..1, ["😀", "😄", "🤣"].into_iter().map(emoji));
    let mut layout = CandidateLayout::new(items, 9, 2);
    assert_eq!(layout.capacity(), 2);
    assert_eq!(layout.cloud_insertion_start(), 4);
    let before = texts(&layout.page(0));
    assert_eq!(layout.set_cloud(vec![cloud("云0"), cloud("云1")]), 2);
    assert_eq!(
        texts(&layout.page(0)),
        ["本0", "本1", "本2", "本3", "☁云0", "☁云1", "😀", "😄", "🤣"]
    );
    assert_eq!(&texts(&layout.page(0))[..4], &before[..4]);
    assert_eq!(layout.candidate(6).unwrap().text, "😀");
    assert_eq!(layout.candidate(9).unwrap().text, "本4");
    assert_eq!(layout.len(), 17);
    assert_eq!(layout.pages(), 2);
}

#[test]
fn short_pages_and_large_cloud_limits_preserve_the_first_word() {
    let mut layout = CandidateLayout::new(vec![local("词"), emoji("😀"), emoji("😄")], 9, 20);
    assert_eq!(layout.capacity(), 6);
    assert_eq!(layout.cloud_insertion_start(), 1);
    layout.set_cloud((0..9).map(|i| cloud(&format!("云{i}"))).collect());
    assert_eq!(
        texts(&layout.page(0)),
        [
            "词", "☁云0", "☁云1", "☁云2", "☁云3", "☁云4", "☁云5", "😀", "😄"
        ]
    );
}

#[test]
fn fixed_phrases_keep_their_slots_and_move_excess_emoji_to_the_next_page() {
    for position in [7, 8, 9] {
        let mut items = many(12);
        items.insert(
            0,
            Candidate {
                kind: CandidateKind::Custom(position),
                ..local("固定")
            },
        );
        items.splice(2..2, ["😀", "😄", "🤣"].into_iter().map(emoji));
        let layout = CandidateLayout::new(items, 9, 2);
        assert_eq!(layout.candidate(position - 1).unwrap().text, "固定");
        assert_eq!(
            layout
                .page(0)
                .iter()
                .filter(|c| c.candidate().unwrap().kind == CandidateKind::Emoji)
                .count(),
            9 - position
        );
        assert_eq!(
            layout
                .cells()
                .iter()
                .filter(|c| c.candidate().unwrap().kind == CandidateKind::Emoji)
                .count(),
            3
        );
        assert_eq!(layout.len(), 16);
    }
    let mut layout = CandidateLayout::new(
        vec![
            Candidate {
                kind: CandidateKind::Custom(3),
                ..local("固定")
            },
            emoji("😀"),
            emoji("😄"),
            emoji("🤣"),
        ],
        9,
        3,
    );
    assert_eq!(
        texts(&layout.page(0)),
        ["<empty>", "<empty>", "固定", "😀", "😄", "🤣"]
    );
    assert_eq!(layout.capacity(), 3);
    layout.set_cloud(vec![cloud("云0"), cloud("云1"), cloud("云2")]);
    assert_eq!(
        texts(&layout.page(0)),
        [
            "<empty>", "<empty>", "固定", "☁云0", "☁云1", "☁云2", "😀", "😄", "🤣"
        ]
    );
}

#[test]
fn kaomoji_symbols_and_panel_items_keep_their_original_order() {
    let items = vec![
        local("哭"),
        emoji("😢"),
        Candidate {
            kind: CandidateKind::Kaomoji,
            ..local("(T_T)")
        },
        Candidate {
            kind: CandidateKind::Symbol,
            ..local("≈")
        },
        emoji("😭"),
        local("普通"),
    ];
    let layout = CandidateLayout::new(items.clone(), 9, 0);
    assert_eq!(
        texts(&layout.page(0)),
        ["哭", "(T_T)", "≈", "普通", "😢", "😭"]
    );
    let panel = CandidateLayout::for_panel(items, 9);
    assert_eq!(
        texts(&panel.page(0)),
        ["哭", "😢", "(T_T)", "≈", "😭", "普通"]
    );
    let panel = CandidateLayout::for_panel(
        ["😀", "😄", "🤣", "😢", "😭"]
            .into_iter()
            .map(emoji)
            .collect(),
        9,
    );
    assert_eq!(texts(&panel.page(0)), ["😀", "😄", "🤣", "😢", "😭"]);
}

#[test]
fn selecting_a_relocated_emoji_preserves_partial_composition() {
    use crate::{Engine, emoji::EmojiTable};
    use qingjian_dictionary::Dictionary;

    let dictionary = Dictionary::parse("开发\tkai fa\t100\n开\tkai\t80\n者\tzhe\t50\n").unwrap();
    let table = EmojiTable::parse("开发\t👨‍💻 🛠️\n开\t🔓\n").unwrap();
    let mut engine = Engine::new(dictionary).with_emoji(table);
    engine.set_input("kaifazhe");
    let layout = CandidateLayout::new(engine.query().unwrap().candidates.items, 9, 0);
    let cells = layout.page(0);
    let first_emoji = cells
        .iter()
        .position(|c| c.candidate().unwrap().kind == CandidateKind::Emoji)
        .unwrap();
    let candidate = layout.candidate(first_emoji).unwrap();
    assert_eq!(candidate.text, "👨‍💻");
    assert_eq!(engine.commit(candidate), "👨‍💻");
    assert_eq!(engine.composition().text(), "zhe");
}
