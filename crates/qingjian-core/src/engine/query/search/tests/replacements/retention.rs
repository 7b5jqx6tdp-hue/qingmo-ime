//! 同一文本既能由旧边界召回又能由新替换提出，仍归原来源和显示名额。

use crate::Engine;
use crate::sentence::NoLanguageModel;
use qingjian_dictionary::Dictionary;

#[test]
fn a_replacement_does_not_take_ownership_of_an_existing_boundary_candidate() {
    let mut data =
        "歌词\tge ci\t1000000\n个词\tge ci\t100\n包含\tbao han\t100\n这个词\tzhe ge ci\t100\n"
            .to_owned();
    for (index, word) in ["包含这", "包涵这", "包汉这", "包寒这", "包韩这", "包翰这"]
        .iter()
        .enumerate()
    {
        data.push_str(&format!(
            "{word}\tbao han zhe\t{}\n",
            1000000 - index * 100000
        ));
    }
    let mut engine = Engine::new(Dictionary::parse(&data).unwrap())
        .with_sentence_scorer(
            Box::new(super::scorer::Scorer(true, "包含这个词")),
            Some(1.0),
            None,
            None,
        )
        .with_search_model(Box::new(NoLanguageModel), "test");
    engine.set_input("baohanzhegeci");
    let query = engine.query().unwrap();
    let selected = &query.candidates.items[0];
    assert_eq!(selected.text, "包含这个词");
    assert_eq!(
        engine.sentence_search_evidence(selected).unwrap().source,
        "相邻词边界补充"
    );
    assert_eq!(
        query
            .candidates
            .items
            .iter()
            .filter(|c| c.text == selected.text)
            .count(),
        1
    );
}
