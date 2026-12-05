//! 词码推导的边界与组合测试。

use super::*;
use crate::AuxCodeLookup;
use crate::AuxCodeTable;

fn table(rules: &[(usize, &str)]) -> AuxCodeTable {
    AuxCodeTable::parse("开\tkd\n发\tfy\n发\tfz\n展\tzs\n开发\tkx\n")
        .unwrap()
        .with_word_rules(WordRules::parse(rules.iter().copied()).unwrap())
}

#[test]
fn words_take_codes_from_their_characters() {
    let table = table(&[(2, "AaBa"), (3, "AaBaZz")]);
    assert_eq!(table.code_with_prefix("发展", "").as_deref(), Some("fz"));
    assert_eq!(
        table.code_with_prefix("展开发", "zk").as_deref(),
        Some("zky")
    );
    assert_eq!(AuxCodeLookup::codes_of(&table, "展发"), ["zf"]);
    assert_eq!(table.code_with_prefix("发展", "zz"), None);
}

#[test]
fn listed_words_keep_their_own_codes() {
    let table = table(&[(2, "AaBa")]);
    assert_eq!(table.code_with_prefix("开发", "kf"), None);
    assert_eq!(table.code_with_prefix("开发", "k").as_deref(), Some("kx"));
}

#[test]
fn the_longest_rule_covers_longer_words() {
    let table = table(&[(2, "AaZa")]);
    assert_eq!(
        table.code_with_prefix("开展发展", "").as_deref(),
        Some("kz")
    );
    assert_eq!(table.code_with_prefix("开", "").as_deref(), Some("kd"));
    assert_eq!(table.code_with_prefix("开没", ""), None);
}

#[test]
fn several_codes_make_several_word_codes() {
    let rules = WordRules::parse([(2, "AaBb")]).unwrap();
    let derived = rules.derive("展发", |c| match c {
        "展" => vec!["zs"],
        _ => vec!["fy", "fz"],
    });
    assert_eq!(derived, ["zy", "zz"]);
}

#[test]
fn back_picks_count_from_the_end() {
    let rules = WordRules::parse([(2, "ZzYa")]).unwrap();
    let derived = rules.derive("开展", |c| match c {
        "开" => vec!["kd"],
        _ => vec!["zs"],
    });
    assert_eq!(derived, ["sk"]);
}

#[test]
fn bad_formulas_are_rejected() {
    for (length, text) in [(1, "Aa"), (2, "aA"), (2, "AaB"), (2, "")] {
        assert!(
            WordRules::parse([(length, text)]).is_err(),
            "{length} = {text}"
        );
    }
}
