//! 本地模型真实加载状态；配置勾选不等于已经加载成功。

use qingjian_platform::{LocalModelConfig, LocalModelKind};

#[derive(Debug, Default)]
pub(in crate::host) enum ModelState {
    #[default]
    Disabled,
    Missing(LocalModelKind),
    Loading(LocalModelKind),
    Ready(LocalModelKind),
    Failed(String),
}

impl ModelState {
    /// 是否值得为模型向应用同步读取前文；加载中也可为首轮预先准备。
    pub fn needs_application_context(&self, config: &LocalModelConfig) -> bool {
        config.enabled
            && config.strength > 0
            && config.context_chars > 0
            && matches!(
                self,
                Self::Ready(LocalModelKind::Zhiwei) | Self::Loading(LocalModelKind::Zhiwei)
            )
    }

    pub fn label(&self, strength: u8) -> String {
        match self {
            Self::Disabled => "本地模型已关闭，使用词库候选。".into(),
            Self::Missing(LocalModelKind::Auto) => "未找到本地模型，继续使用词库候选。".into(),
            Self::Missing(kind) => format!("{}未安装，继续使用词库候选。", kind.label()),
            Self::Loading(kind) => format!("{}正在后台加载与预热，输入照常可用。", kind.label()),
            Self::Ready(kind) if strength == 0 => {
                format!("{}已加载；影响为 0，暂停重排。", kind.label())
            }
            Self::Ready(kind) => format!("{}已启用；全程离线，停顿后重排。", kind.label()),
            Self::Failed(error) => format!("模型未启用，已回到词库候选：{error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ModelState;
    use qingjian_platform::{LocalModelConfig, LocalModelKind};

    #[test]
    fn unused_context_never_requests_a_client_roundtrip() {
        let mut config = LocalModelConfig {
            enabled: true,
            strength: 75,
            ..LocalModelConfig::default()
        };
        for state in [
            ModelState::Loading(LocalModelKind::Zhiwei),
            ModelState::Ready(LocalModelKind::Zhiwei),
        ] {
            assert!(state.needs_application_context(&config));
            config.context_chars = 0;
            assert!(
                !state.needs_application_context(&config),
                "0字前文不应读取应用"
            );
            config.context_chars = 64;
            config.strength = 0;
            assert!(
                !state.needs_application_context(&config),
                "暂停重排不应为模型读取应用"
            );
            config.strength = 75;
            config.enabled = false;
            assert!(!state.needs_application_context(&config));
            config.enabled = true;
        }
        for state in [
            ModelState::Disabled,
            ModelState::Failed("offline".into()),
            ModelState::Missing(LocalModelKind::Zhiwei),
            ModelState::Ready(LocalModelKind::Tongbian),
            ModelState::Loading(LocalModelKind::Tongbian),
        ] {
            assert!(!state.needs_application_context(&config));
        }
    }

    #[test]
    fn zero_strength_reports_paused_after_loading() {
        let state = ModelState::Ready(LocalModelKind::Zhiwei);
        assert!(state.label(0).contains("暂停重排"));
        assert!(!state.label(0).contains("停顿后重排"));
        assert!(state.label(75).contains("停顿后重排"));
    }

    #[test]
    fn zero_strength_does_not_hide_loading_or_failure() {
        assert!(
            ModelState::Loading(LocalModelKind::Tongbian)
                .label(0)
                .contains("加载")
        );
        assert!(
            ModelState::Failed("test failure".into())
                .label(0)
                .contains("test failure")
        );
        assert!(ModelState::Disabled.label(0).contains("已关闭"));
    }
}
