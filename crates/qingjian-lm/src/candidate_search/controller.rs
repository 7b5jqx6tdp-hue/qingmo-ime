//! 后台映射候选补充模型；关闭或改资源时丢弃旧通道，迟到结果不会重新启用。

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use qingjian_core::Engine;

use super::SearchState;
use crate::BigramModel;

#[derive(Default)]
pub struct CandidateSearch {
    enabled: bool,

    use_order: bool,

    path: Option<PathBuf>,

    result: Option<Receiver<Result<BigramModel, String>>>,

    state: SearchState,
}

impl CandidateSearch {
    pub fn configure(
        &mut self,
        engine: &mut Engine,
        enabled: bool,
        use_order: bool,
        path: Option<PathBuf>,
    ) {
        let path = if use_order { path } else { None };
        if self.enabled == enabled && self.use_order == use_order && self.path == path {
            return;
        }
        self.enabled = enabled;
        self.use_order = use_order;
        self.path = path.clone();
        self.result = None;
        engine.set_search_model(None, "");
        engine.set_dictionary_sentence_search(enabled && !use_order);
        self.state = if !enabled {
            SearchState::Disabled
        } else if !use_order {
            SearchState::DictionaryReady
        } else if let Some(path) = path {
            let (tx, rx) = channel();
            match std::thread::Builder::new()
                .name("qingmo-candidate-search".into())
                .spawn(move || {
                    let loaded = BigramModel::from_path(&path).map_err(|error| error.to_string());
                    let _ = tx.send(loaded);
                }) {
                Ok(_) => {
                    self.result = Some(rx);
                    SearchState::Loading
                }
                Err(error) => SearchState::Failed(error.to_string()),
            }
        } else {
            SearchState::Missing
        };
        tracing::info!(state = %self.state.label(), "候选补充状态");
    }

    /// 状态发生变化才返回 true；不等待线程，也不主动替换可见候选。
    pub fn poll(&mut self, engine: &mut Engine) -> bool {
        let Some(rx) = &self.result else {
            return false;
        };
        self.state = match rx.try_recv() {
            Ok(Ok(model)) => {
                engine.set_search_model(Some(Box::new(model)), "词序候选补充");
                SearchState::Ready
            }
            Ok(Err(error)) => SearchState::Failed(error),
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => SearchState::Failed("加载线程已退出".into()),
        };
        self.result = None;
        tracing::info!(state = %self.state.label(), "候选补充状态");
        true
    }

    pub fn loading(&self) -> bool {
        self.result.is_some()
    }

    pub fn state(&self) -> &SearchState {
        &self.state
    }
}
