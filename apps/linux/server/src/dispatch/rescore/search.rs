//! 候选补充开关适配；加载与失败回退由共用组件管理。

use std::path::PathBuf;

use qingjian_platform::LocalModelConfig;

use super::super::Router;

impl Router {
    pub fn configure_candidate_search(&mut self, path: Option<PathBuf>, config: &LocalModelConfig) {
        self.candidate_search.configure(
            &mut self.engine,
            config.enabled && config.candidate_search && config.strength > 0,
            config.candidate_search_source.uses_order(),
            path,
        );
    }
}
