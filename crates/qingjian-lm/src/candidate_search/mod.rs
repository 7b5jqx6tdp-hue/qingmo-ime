//! 可选候选补充的加载与资源定位，供各平台共用；不改变主语言模型。

mod controller;
mod state;

#[cfg(test)]
mod tests;

pub use controller::CandidateSearch;
pub use state::SearchState;

use std::path::{Path, PathBuf};

/// 用户资源优先；`bundled_models` 是各平台资源内的 models 目录。
pub fn find_candidate_search(user: Option<&Path>, bundled_models: &Path) -> Option<PathBuf> {
    user.map(|root| root.join("models/candidate-search/lm.qj"))
        .into_iter()
        .chain(std::iter::once(
            bundled_models.join("candidate-search/lm.qj"),
        ))
        .find(|path| path.is_file())
}
