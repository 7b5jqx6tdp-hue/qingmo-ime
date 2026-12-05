//! 补充召回真实加载状态；配置开关和资源可用性分别表达。

#[derive(Debug, Default, PartialEq, Eq)]
pub enum SearchState {
    #[default]
    Disabled,

    Missing,

    Loading,

    Ready,

    DictionaryReady,

    Failed(String),
}

impl SearchState {
    pub fn label(&self) -> String {
        match self {
            Self::Disabled => "长句候选补充已关闭。".into(),
            Self::Missing => "未安装候选补充资源，继续使用原候选。".into(),
            Self::Loading => "候选补充资源正在后台加载，输入照常可用。".into(),
            Self::DictionaryReady => "仅用当前词库补充候选，未加载额外词序资源。".into(),
            Self::Ready => "长句候选补充已就绪，在本地模型参与重排时生效。".into(),
            Self::Failed(error) => format!("候选补充未启用，保留原候选：{error}"),
        }
    }
}
