//! 定位状态是可选扩展：旧协议帧及旧日志继续可读，新约束完整往返。

use qingjian_core::{InputLogEntry, PositionedAuxView};
use qingjian_platform::protocol::Frame;

#[test]
fn positioned_frame_roundtrips_and_old_frame_defaults_to_none() {
    let old = serde_json::to_value(Frame::default()).unwrap();
    assert!(old.get("positioned_aux").is_none());
    let decoded: Frame = serde_json::from_value(old).unwrap();
    assert!(decoded.positioned_aux.is_none());
    let frame = Frame {
        positioned_aux: Some(PositionedAuxView {
            prompt: "第 12 音节 · Enter 保存".into(),
            draft: Some("yu".into()),
            target: Some(12),
            summary: "3:pn  12:yu".into(),
        }),
        ..Frame::default()
    };
    assert_eq!(
        frame,
        serde_json::from_str(&serde_json::to_string(&frame).unwrap()).unwrap()
    );
}

#[test]
fn positioned_log_roundtrips_and_old_commit_defaults_to_empty() {
    let old = r#"{"event":"commit","id":1,"scope":"klfavj","keys":"klfavj","pinyin":"kai'fa'zhan","corrected":false,"text":"开发展","source":"sentence","index":0,"top":["开发展"],"scheme":"ziranma","english":false}"#;
    let InputLogEntry::Commit(entry) = serde_json::from_str(old).unwrap() else {
        panic!("expected commit");
    };
    assert!(entry.positioned_aux.is_empty());
    let mut value: serde_json::Value = serde_json::from_str(old).unwrap();
    value["positioned_aux"] = serde_json::json!([{"input_span":{"start":4,"end":6},"prefix":"uc"}]);
    let entry: InputLogEntry = serde_json::from_value(value).unwrap();
    assert_eq!(
        entry,
        serde_json::from_str(&serde_json::to_string(&entry).unwrap()).unwrap()
    );
}
