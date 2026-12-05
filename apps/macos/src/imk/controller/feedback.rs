//! 并击与飞键共用一个成功浮窗；组合输入合并成一条转换链。

use qingjian_core::FlykeyFeedback;

use super::QingjianInputController;
use crate::host;

impl QingjianInputController {
    pub(super) fn show_input_feedback(
        &self,
        chord: Option<(&str, &str)>,
        flykey: Option<&FlykeyFeedback>,
    ) {
        let _latency = crate::imk::LatencySpan::new("view.input_feedback");
        // 更新 marked text 可能重入失焦回调，不能在失焦清理后再弹出旧会话提示。
        if !self.is_active() {
            return;
        }
        host::with(|h| {
            let general = &h.settings.config().general;
            let chord = chord.filter(|_| general.chord_enabled && general.chord_feedback);
            let flykey = flykey.filter(|_| general.flykey_feedback);
            if let Some((input, output)) = labels(chord, flykey) {
                h.window.show_input_feedback(&input, &output, h.anchor);
            }
        });
    }
}

fn labels(
    chord: Option<(&str, &str)>,
    flykey: Option<&FlykeyFeedback>,
) -> Option<(String, String)> {
    let chord = chord.map(|(raw, output)| {
        let input = raw
            .chars()
            .map(|key| key.to_string())
            .collect::<Vec<_>>()
            .join("+");
        (input, output)
    });
    match (chord, flykey) {
        (Some((input, keys)), Some(flykey)) => {
            let output = if keys == flykey.keys {
                flykey.pinyin.clone()
            } else {
                // 单键并击可能只补完已有声母；同时标出完整飞键，避免暗示单键能读整个音节。
                format!("{}={}", flykey.keys, flykey.pinyin)
            };
            Some((format!("{input} → {keys}"), output))
        }
        (Some((input, keys)), None) => Some((input, keys.to_owned())),
        (None, Some(flykey)) => Some((flykey.keys.clone(), flykey.pinyin.clone())),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::labels;
    use qingjian_core::FlykeyFeedback;

    #[test]
    fn enabled_feedbacks_share_one_label_and_disabled_parts_are_absent() {
        let flykey = FlykeyFeedback {
            keys: "yq".into(),
            pinyin: "yan".into(),
        };
        assert_eq!(
            labels(Some(("atjp", "yq")), Some(&flykey)),
            Some(("a+t+j+p → yq".into(), "yan".into()))
        );
        assert_eq!(
            labels(None, Some(&flykey)),
            Some(("yq".into(), "yan".into()))
        );
        assert_eq!(
            labels(Some(("ji", "e")), None),
            Some(("j+i".into(), "e".into()))
        );
        assert_eq!(labels(None, None), None);
        assert_eq!(
            labels(Some(("ap", "q")), Some(&flykey)),
            Some(("a+p → q".into(), "yq=yan".into()))
        );
    }

    #[test]
    fn ambiguous_labels_keep_both_readings_until_confirmation() {
        let feedback = FlykeyFeedback {
            keys: "jv".into(),
            pinyin: "ju／jiao".into(),
        };
        assert_eq!(
            labels(None, Some(&feedback)),
            Some(("jv".into(), "ju／jiao".into()))
        );
        assert_eq!(
            labels(Some(("ab", "jv")), Some(&feedback)),
            Some(("a+b → jv".into(), "ju／jiao".into()))
        );
    }
}
