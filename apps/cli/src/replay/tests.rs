//! 回放使用条目自身约束，旧条目不继承上一条的位置码，非法锚点不能静默放宽。

use qingjian_core::Engine;
use qingjian_dictionary::{AuxCodeTable, Dictionary};
use std::{
    fs,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn replay_restores_each_entries_constraints_and_rejects_invalid_alignment() {
    let mut engine = Engine::new(Dictionary::parse("站\tzhan\t9000\n展\tzhan\t100\n").unwrap())
        .with_aux_codes(vec![Arc::new(
            AuxCodeTable::parse("站\tly\n展\tuc\n").unwrap(),
        )]);
    engine.set_aux_enabled(true);
    let path = std::env::temp_dir().join(format!(
        "qingmo-positioned-replay-{}-{}.jsonl",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let old = serde_json::json!({"event":"commit","id":1,"scope":"vj","keys":"vj","pinyin":"zhan","corrected":false,"text":"站","source":"word","index":0,"top":["站"],"scheme":"ziranma","english":false});
    let mut constrained = old.clone();
    constrained["text"] = "展".into();
    constrained["positioned_aux"] =
        serde_json::json!([{"input_span":{"start":0,"end":2},"prefix":"uc"}]);
    let mut invalid = constrained.clone();
    invalid["positioned_aux"][0]["input_span"]["end"] = 1.into();
    fs::write(&path, format!("{constrained}\n{old}\n{invalid}\n")).unwrap();
    let report = super::run(&mut engine, &path, 3, None, None).unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(report.word.top1, 2);
    assert_eq!(report.word.unparsable, 1);
    assert_eq!(report.unparsable, 0);
    assert!(report.misses.is_empty());
}
