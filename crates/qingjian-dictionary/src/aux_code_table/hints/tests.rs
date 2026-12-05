//! 拆分资源的绑定、原子替换与旧码表兼容。

use crate::{AuxCodeLookup, AuxCodeTable, AuxHintedTable, AuxWordRules};

#[test]
fn hints_follow_the_exact_character_and_code_without_changing_lookup() {
    let table = AuxCodeTable::parse("章\tlu\n章\tzz\n树\tmc\n𠮷\ttk\n")
        .unwrap()
        .with_word_rules(AuxWordRules::parse([(2, "AaBa")]).unwrap());
    let mut table = AuxHintedTable::new(table);
    assert_eq!(
        table
            .set_hints("章\tlu\t立十\t立日十\n树\tmc\t木寸\t木又寸\n𠮷\ttk\t土口\t土口\n")
            .unwrap(),
        3
    );
    assert_eq!(table.decomposition("章", "lu", false), Some("立十"));
    assert_eq!(table.decomposition("章", "lu", true), Some("立日十"));
    assert_eq!(table.decomposition("章", "zz", true), None);
    assert_eq!(table.decomposition("章树", "lm", true), None);
    assert_eq!(table.decomposition("𠮷", "tk", true), Some("土口"));
    assert_eq!(table.code_with_prefix("章", "z").as_deref(), Some("zz"));
    assert_eq!(table.code_with_prefix("章树", "l").as_deref(), Some("lm"));
}

#[test]
fn bad_resource_cannot_replace_previous_valid_hints() {
    let mut table = AuxHintedTable::new(AuxCodeTable::parse("章\tlu\n").unwrap());
    table.set_hints("章\tlu\t立十\t立日十\n").unwrap();
    for bad in [
        "章\txx\t立十\t立日十\n",
        "章章\tlu\t立十\t立日十\n",
        "章\tlu\t立十\n",
        "章\tlu\t立十\t立日十\n章\tlu\t其他\t另一拆分\n",
    ] {
        assert!(table.set_hints(bad).is_err());
        assert_eq!(table.decomposition("章", "lu", true), Some("立日十"));
        assert_eq!(table.code_with_prefix("章", "").as_deref(), Some("lu"));
    }
}
