//! 导入必须先完整校验、保留同名方案，并阻止码表路径逃出方案目录。
use qingjian_platform::{aux_schemes, scheme_import, shuangpin_schemes};
use std::path::PathBuf;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "qingmo-import-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn importing_auxiliary_scheme_copies_and_validates_decomposition() {
    let root = scratch("decomposition");
    let dir = root.join("aux");
    let user = root.join("user");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(
        dir.join("scheme.toml"),
        "type='aux'\ndecomposition='hints.tsv'\n",
    )
    .unwrap();
    std::fs::write(dir.join("table.tsv"), "章\tlu\n").unwrap();
    std::fs::write(dir.join("hints.tsv"), "章\tlu\t立十\t立日十\n").unwrap();
    std::fs::write(dir.join("LICENSE.txt"), "original notice").unwrap();
    let imported = scheme_import::import(&dir, &user).unwrap();
    assert_eq!(
        std::fs::read_to_string(imported.path.join("LICENSE.txt")).unwrap(),
        "original notice"
    );
    assert_eq!(
        std::fs::read_to_string(imported.path.join("hints.tsv")).unwrap(),
        "章\tlu\t立十\t立日十\n"
    );
    std::fs::write(dir.join("hints.tsv"), "章\tzz\t立十\t立日十\n").unwrap();
    assert!(scheme_import::import(&dir, &user).is_err());
    std::fs::write(
        dir.join("scheme.toml"),
        "type='aux'\ndecomposition='../outside.tsv'\n",
    )
    .unwrap();
    std::fs::write(root.join("outside.tsv"), "章\tlu\t立十\t立日十\n").unwrap();
    assert!(scheme_import::import(&dir, &user).is_err());
    assert_eq!(std::fs::read_dir(user.join("schemes")).unwrap().count(), 1);
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn importing_twice_preserves_the_first_scheme() {
    let root = scratch("copy");
    let source = root.join("mine.tsv");
    let user = root.join("user");
    std::fs::write(&source, "设计\tabcd\t100\n").unwrap();
    let first = scheme_import::import(&source, &user).unwrap();
    std::fs::write(&source, "青墨\tqqqq\t100\n").unwrap();
    let second = scheme_import::import(&source, &user).unwrap();
    assert_ne!(first.id, second.id);
    assert!(
        std::fs::read_to_string(first.path.join("table.tsv"))
            .unwrap()
            .contains("设计")
    );
    assert!(
        std::fs::read_to_string(second.path.join("table.tsv"))
            .unwrap()
            .contains("青墨")
    );
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn malformed_and_escaping_sources_do_not_replace_existing_files() {
    let root = scratch("reject");
    let user = root.join("user");
    let dir = root.join("bad");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(root.join("outside.tsv"), "设计\tabcd\t1\n").unwrap();
    std::fs::write(dir.join("scheme.toml"), "table='../outside.tsv'\n").unwrap();
    assert!(scheme_import::import(&dir, &user).is_err());
    assert!(!user.exists());
    std::fs::write(
        dir.join("scheme.toml"),
        "type='shuangpin'\nbase='ziranma'\n[finals]\nk='not-a-final'\n",
    )
    .unwrap();
    assert!(scheme_import::import(&dir, &user).is_err());
    assert_eq!(std::fs::read_dir(user.join("schemes")).unwrap().count(), 0);
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn copied_builtin_keeps_the_same_typing_and_aux_rules_are_loaded() {
    let root = scratch("usable");
    let user = root.join("user");
    let copied = scheme_import::duplicate_shuangpin("ziranma", &user, None).unwrap();
    let layout = shuangpin_schemes::find(&copied.id, Some(&user), None)
        .unwrap()
        .layout;
    assert_eq!(layout.decode("ueji").pinyin(), "she'ji");
    let dir = root.join("aux");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("scheme.toml"), "type='aux'\n[words]\n2='AaBa'\n").unwrap();
    std::fs::write(dir.join("table.tsv"), "设\ts\n计\tj\n").unwrap();
    let imported = scheme_import::import(&dir, &user).unwrap();
    assert!(aux_schemes::from_dir(&imported.path).is_some());
    std::fs::remove_dir_all(root).unwrap();
}
