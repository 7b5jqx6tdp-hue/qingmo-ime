//! 合并保持表优先级、合法多读音与音节规范化。

use super::*;

#[test]
fn first_table_wins_without_losing_other_readings() {
    let first = Dictionary::parse("行\txing\t40\n略\tlue\t9\n").unwrap();
    let second = Dictionary::parse("行\txing\t999\n行\thang\t12\n略\tlve\t999\n").unwrap();
    let mut seen = HashSet::new();
    let mut tsv = String::new();
    append(&first, &mut seen, &mut tsv);
    append(&second, &mut seen, &mut tsv);
    let merged = Dictionary::parse(&tsv).unwrap();
    assert_eq!(merged.len(), 3);
    assert_eq!(merged.lookup(&["xing"], false)[0].frequency, 40);
    assert_eq!(merged.lookup(&["hang"], false)[0].text, "行");
    assert_eq!(merged.lookup(&["lve"], false)[0].frequency, 9);
}
