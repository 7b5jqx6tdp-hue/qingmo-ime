//! 跨平台候选管理策略；固定位置短语置顶时不覆盖其他条目。
mod action;
mod outcome;
use crate::Config;
pub use action::CandidateAction;
pub use outcome::ActionOutcome;
use qingjian_core::{Candidate, CandidateKind, CustomPhrase, Engine, custom_phrase};
use std::path::Path;

pub fn actions(
    engine: &Engine,
    candidate: &Candidate,
    phrases: &[CustomPhrase],
) -> Vec<CandidateAction> {
    let mut actions = Vec::new();
    if let Some((code, text)) = engine.pin_target(candidate) {
        if !phrases
            .iter()
            .any(|p| p.code == code && p.text == text && p.enabled && p.position == 1)
        {
            actions.push(CandidateAction::Pin);
        }
        if matches!(candidate.kind, CandidateKind::Custom(_)) && phrases.iter().any(|p| p.code == code && p.text == text && matches!(candidate.kind, CandidateKind::Custom(position) if p.position == position)) { actions.push(CandidateAction::Unpin); }
    }
    if engine.demotable(candidate) {
        actions.push(CandidateAction::Demote);
        if engine.demotion(candidate) > 0 {
            actions.push(CandidateAction::Undemote);
        }
    }
    if candidate.kind.forgettable() {
        actions.push(CandidateAction::Forget);
    }
    actions
}

pub fn perform(
    action: CandidateAction,
    engine: &mut Engine,
    candidate: &Candidate,
    path: Option<&Path>,
    phrases: &[CustomPhrase],
) -> ActionOutcome {
    let result = |notice: String| ActionOutcome {
        notice,
        phrases_changed: false,
    };
    match action {
        CandidateAction::Pin | CandidateAction::Unpin => {
            let Some((code, text)) = engine.pin_target(candidate) else {
                return result("这里不能保存自定义短语".into());
            };
            let Some(path) = path else {
                return result("没有可写的配置文件，操作未保存".into());
            };
            match Config::load(path) {
                Ok(latest) if latest.custom_phrases == phrases => {}
                Ok(_) => return result("短语已在其他地方修改，请刷新后重试".into()),
                Err(error) => return result(format!("配置无法读取：{error}")),
            }
            let mut next = phrases.to_vec();
            if action == CandidateAction::Pin {
                if let Err(error) = custom_phrase::pin(&mut next, &code, &text) {
                    return result(error);
                }
            } else {
                next.retain(|p| !(p.code == code && p.text == text && matches!(candidate.kind, CandidateKind::Custom(position) if p.position == position)));
            }
            if let Err(error) = Config::set_custom_phrases(path, &next) {
                return result(format!("没有保存成功：{error}"));
            }
            ActionOutcome {
                notice: if action == CandidateAction::Pin {
                    format!("输入 {code} 时，「{text}」排第一")
                } else {
                    format!("已移除自定义短语「{text}」")
                },
                phrases_changed: true,
            }
        }
        CandidateAction::Demote => {
            engine.demote(candidate);
            result(format!("「{}」在当前输入码下后移一位", candidate.text))
        }
        CandidateAction::Undemote => {
            engine.undemote(candidate);
            result(format!("已恢复「{}」的原来排序", candidate.text))
        }
        CandidateAction::Forget => {
            let forgotten = engine.forget(candidate);
            result(if forgotten.user_word {
                format!("已删除用户词「{}」", candidate.text)
            } else if forgotten.learning {
                format!("已清除「{}」的学习记录，静态词库仍保留", candidate.text)
            } else {
                "这是静态词库候选，没有可清除的学习记录；需要后移时请选择“向后移一位”".into()
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CandidateAction;
    use qingjian_core::{CustomPhrase, custom_phrase};
    fn phrase(text: &str, position: usize) -> CustomPhrase {
        CustomPhrase {
            code: "qm".into(),
            text: text.into(),
            position,
            enabled: true,
        }
    }
    #[test]
    fn pin_preserves_other_fixed_positions_and_refuses_to_drop_a_full_slot() {
        let mut phrases = vec![phrase("原第一位", 1), phrase("第二位", 2)];
        custom_phrase::pin(&mut phrases, "qm", "新置顶").unwrap();
        assert_eq!(
            phrases
                .iter()
                .find(|p| p.text == "原第一位")
                .unwrap()
                .position,
            3
        );
        assert_eq!(
            phrases
                .iter()
                .find(|p| p.text == "第二位")
                .unwrap()
                .position,
            2
        );
        custom_phrase::validate_phrases(&phrases).unwrap();
        let mut full: Vec<_> = (1..=9).map(|i| phrase(&format!("词{i}"), i)).collect();
        let old = full.clone();
        assert!(custom_phrase::pin(&mut full, "qm", "新词").is_err());
        assert_eq!(full, old);
        custom_phrase::pin(&mut full, "qm", "词9").unwrap();
        assert_eq!(full.iter().find(|p| p.text == "词9").unwrap().position, 1);
        custom_phrase::validate_phrases(&full).unwrap();
    }
    #[test]
    fn action_tags_round_trip() {
        for action in CandidateAction::ALL {
            assert_eq!(CandidateAction::from_id(action.id()), Some(action));
        }
        assert_eq!(CandidateAction::from_id(0), None);
    }
}
