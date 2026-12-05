//! 动态状态的事务、持久化、迁移与回退出口；全部在临时目录运行。

use qingjian_core::{EntryUpdate, Learner};
use qingjian_dictionary::Dictionary;
use qingjian_learning::FrequencyLearner;
use std::path::PathBuf;

fn update(text: &str, pinyin: &str, commits: i32) -> EntryUpdate {
    EntryUpdate {
        text: text.into(),
        pinyin: pinyin.into(),
        commits,
        new_word: true,
    }
}

fn directory(label: &str) -> PathBuf {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("qingmo-{label}-{}-{unique}", std::process::id()));
    std::fs::create_dir(&path).unwrap();
    path
}

#[test]
fn undo_replays_later_events_and_removes_new_words() {
    let mut learner = FrequencyLearner::default();
    let first = learner
        .record_phonetic(&[update("实事", "shi shi", 1)])
        .unwrap();
    learner
        .record_phonetic(&[update("事实", "shi shi", 1)])
        .unwrap();
    learner.undo_phonetic(first);
    let mut expected = FrequencyLearner::default();
    expected.record_phonetic(&[update("事实", "shi shi", 1)]);
    assert_eq!(
        learner.dynamic_weight("事实", "shi shi"),
        expected.dynamic_weight("事实", "shi shi")
    );
    assert_eq!(learner.dynamic_weight("实事", "shi shi"), None);
    assert!(
        !learner
            .user_words()
            .unwrap()
            .entries()
            .any(|h| h.text == "实事")
    );
}

#[test]
fn readings_components_and_tombstones_are_distinct_and_round_trip() {
    let dir = directory("dynamics-roundtrip");
    let mut learner = FrequencyLearner::from_path(dir.join("user.tsv")).unwrap();
    learner.record_phonetic(&[update("重", "zhong", 1), update("重", "chong", 0)]);
    let strong = learner.dynamic_weight("重", "zhong").unwrap();
    let component = learner.dynamic_weight("重", "chong").unwrap();
    assert!(strong > component);
    let read = |l: &FrequencyLearner| {
        l.user_words()
            .unwrap()
            .entries()
            .filter(|h| h.text == "重")
            .count()
    };
    assert_eq!(read(&learner), 2);
    learner.flush();
    let mut loaded = FrequencyLearner::from_path(dir.join("user.tsv")).unwrap();
    assert_eq!(read(&loaded), 2);
    assert_eq!(loaded.dynamic_weight("重", "zhong"), Some(strong));
    assert!(loaded.forget("重").learning);
    assert!(loaded.user_words().is_none());
    loaded.flush();
    let mut loaded = FrequencyLearner::from_path(dir.join("user.tsv")).unwrap();
    assert!(loaded.dynamic_weight("重", "zhong").is_none());
    loaded.record_phonetic(&[update("重", "zhong", 1)]);
    assert!(loaded.dynamic_weight("重", "zhong").is_some());
    assert!(loaded.dynamic_weight("重", "chong").is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn seeds_only_unambiguous_choices_once_and_exports_separately() {
    let dir = directory("dynamics-seed");
    let path = dir.join("user.tsv");
    std::fs::write(&path, "实事\t9999\n").unwrap();
    std::fs::write(
        dir.join("user-choices.tsv"),
        "shishi\t实事\t3\nmgs\t美国式\t2\nch\t重行\t1\nunknown\t无解\t8\n",
    )
    .unwrap();
    let dict = Dictionary::parse(
        "实事\tshi shi\t1\n美国式\tmei guo shi\t1\n重行\tchong hang\t1\n重行\tchong heng\t1\n",
    )
    .unwrap();
    let mut learner = FrequencyLearner::from_path(&path).unwrap();
    learner.initialize_phonetic(&[&dict]);
    learner.initialize_phonetic(&[&dict]);
    learner.flush();
    let contents = std::fs::read_to_string(dir.join("user-dynamics-v1.tsv")).unwrap();
    assert!(contents.contains("# state\t5\t2\t2\n"), "{contents}");
    assert!(contents.contains("shi shi\t实事\t3\t0\t0.00000000000000000e0"));
    assert!(learner.dynamic_weight("实事", "shi shi").is_some());
    assert!(learner.dynamic_weight("重行", "chong hang").is_none());
    learner.record_phonetic(&[update("青墨", "qing mo", 1)]);
    learner.export_legacy(&dir.join("rollback")).unwrap();
    assert!(
        learner.export_legacy(&dir.join("rollback")).is_err(),
        "拒绝覆盖已有目录"
    );
    let old = FrequencyLearner::from_path(dir.join("rollback/user.tsv")).unwrap();
    assert_eq!(old.choice_weight("qingmo", "青墨"), 1);
    assert!(
        old.user_words()
            .unwrap()
            .entries()
            .any(|h| h.text == "青墨")
    );
    assert_eq!(
        std::fs::read_to_string(&path).unwrap().lines().last(),
        Some("实事\t9999")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn corrupt_state_is_rejected_and_left_untouched() {
    let dir = directory("dynamics-corrupt");
    let path = dir.join("user-dynamics-v1.tsv");
    for text in [
        "",
        "# qingmo-dynamics-v2\n",
        "# qingmo-dynamics-v1\n# state\t2\t0\t0\nshi shi\t事实\t1\t3\t1\n",
        "# qingmo-dynamics-v1\n# state\t2\t0\t0\nshi shi\t事实\t1\t1\tNaN\n",
    ] {
        std::fs::write(&path, text).unwrap();
        assert!(FrequencyLearner::from_path(dir.join("user.tsv")).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    }
    std::fs::remove_dir_all(dir).unwrap();
}
