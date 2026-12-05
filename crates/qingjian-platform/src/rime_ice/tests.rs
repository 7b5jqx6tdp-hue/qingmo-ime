//! 验证开关装配、默认兼容，以及全关时不暗中回退到全量词库。

use std::path::Path;

use super::*;
use crate::Config;

fn write_dictionary(path: &Path, text: &str) {
    Dictionary::parse(text)
        .unwrap()
        .write_qj(path, &Default::default())
        .unwrap();
}

#[test]
fn selection_changes_coverage_and_keeps_remaining_overlapping_readings() {
    let resources = std::env::temp_dir().join(format!("qingmo-selection-{}", std::process::id()));
    let tables = resources.join("rime-ice");
    std::fs::create_dir_all(&tables).unwrap();
    for table in &TABLES {
        write_dictionary(&tables.join(format!("{}.qj", table.id)), "");
    }
    write_dictionary(&tables.join("8105.qj"), "行\txing\t40\n");
    write_dictionary(&tables.join("41448.qj"), "行\txing\t999\n行\thang\t12\n");
    write_dictionary(
        &resources.join("qingmo-dict.qj"),
        "行\txing\t40\n行\thang\t12\n",
    );
    assert_eq!(
        load(&resources, &[]).unwrap().lookup(&["xing"], false)[0].frequency,
        40
    );
    let remaining = load(&resources, &["8105".to_owned()]).unwrap();
    assert_eq!(remaining.lookup(&["xing"], false)[0].frequency, 999);
    assert_eq!(remaining.lookup(&["hang"], false)[0].text, "行");
    let all_disabled = TABLES
        .iter()
        .map(|table| table.id.to_owned())
        .collect::<Vec<_>>();
    assert!(load(&resources, &all_disabled).unwrap().is_empty());
    std::fs::remove_file(tables.join("41448.qj")).unwrap();
    assert!(load(&resources, &["8105".to_owned()]).is_err());
    std::fs::remove_dir_all(resources).unwrap();
}

#[test]
fn old_configuration_defaults_to_all_tables_and_keeps_import_switches_separate() {
    let old: Config = toml::from_str("[dictionaries]\ndisabled = ['base']\n").unwrap();
    assert!(disabled_ids(&old.dictionaries.rime_disabled).is_empty());
    assert!(!old.dictionaries.is_enabled("base"));
    let new: Config = toml::from_str("[dictionaries]\nrime_disabled = ['base']\n").unwrap();
    assert_eq!(disabled_ids(&new.dictionaries.rime_disabled), ["base"]);
    assert!(new.dictionaries.is_enabled("base"));
}
