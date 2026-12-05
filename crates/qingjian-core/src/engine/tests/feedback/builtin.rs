//! 内置兼容按法与附加飞键共享反馈，不把普通双拼配对全报出来。

use super::*;

#[test]
fn natural_layout_builtin_alternatives_report_their_actual_reading() {
    for (keys, pinyin) in [
        ("jv", "ju"),
        ("qv", "qu"),
        ("xv", "xu"),
        ("yv", "yu"),
        ("aj", "an"),
        ("ak", "ao"),
        ("al", "ai"),
        ("ef", "en"),
        ("ez", "ei"),
        ("ob", "ou"),
    ] {
        let mut engine = Engine::new(Dictionary::default());
        engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
        let mut chars = keys.chars();
        assert_eq!(engine.push_with_feedback(chars.next().unwrap()), None);
        let feedback = engine.push_with_feedback(chars.next().unwrap()).unwrap();
        assert_eq!(
            (feedback.keys.as_str(), feedback.pinyin.as_str()),
            (keys, pinyin)
        );
        assert_eq!(engine.composition().text(), keys);
    }
}

#[test]
fn ordinary_primary_spellings_and_unfinished_keys_do_not_report_aliases() {
    let mut engine = engine();
    for keys in [
        "ju", "qu", "xu", "yu", "an", "ao", "ai", "en", "ei", "ou", "jx", "ni",
    ] {
        engine.clear();
        for c in keys.chars() {
            assert_eq!(engine.push_with_feedback(c), None, "{keys}");
        }
    }
}

#[test]
fn all_builtin_compatibility_spellings_are_reported_using_the_active_layout() {
    let expected = [10, 10, 21, 15, 4, 21, 8, 14, 4];
    for (scheme, expected) in ShuangpinScheme::ALL.into_iter().zip(expected) {
        let mut engine = Engine::new(Dictionary::default());
        engine.set_shuangpin(Some(scheme));
        let layout = scheme.layout();
        let mut count = 0;
        for a in 'a'..='z' {
            for b in ('a'..='z').chain([';']) {
                engine.clear();
                assert!(engine.push_with_feedback(a).is_none());
                if let Some(feedback) = engine.push_with_feedback(b) {
                    let raw: String = [a, b].iter().collect();
                    assert_eq!(feedback.keys, raw);
                    assert_eq!(layout.decode(&raw).pinyin(), feedback.pinyin);
                    assert_ne!(layout.encode(&feedback.pinyin), Some([a, b]));
                    assert_eq!(engine.composition().text(), raw);
                    count += 1;
                }
            }
        }
        assert_eq!(count, expected, "{}", scheme.key());
    }
}
