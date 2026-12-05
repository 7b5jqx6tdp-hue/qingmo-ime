//! 本地整句模型：后台加载、停顿后请求重排、结果到了重画当前页。
//!
//! 按键回调里永远只跑词级模型；模型的意见在停键 80 毫秒后请求、二三十毫秒后到，只换候选窗口里的整句候选，
//! 用户翻过页或动过高亮就不打扰。前文优先用应用里光标前的文字（`refresh` 每次查询前给 Engine），应用给不出退回本会话历史。

use std::sync::mpsc::{TryRecvError, channel};

use qingjian_core::sentence::SentenceScorer;
use qingjian_neural::{CharScorer, NeuralError, P2cScorer};
use qingjian_platform::LocalModelKind;

mod rescore_monitor;
mod settings;
mod state;

pub(super) use rescore_monitor::RescoreMonitor;
pub(super) use state::ModelState;

use super::Host;
use crate::app::paths;
use crate::candidates::Preedit;

impl Host {
    pub fn application_context_needed(&self) -> bool {
        self.engine.auto_space()
            || (self
                .model_state
                .needs_application_context(&self.settings.config().model)
                && (self.engine.has_sentence_scorer() || self.model_loading()))
    }

    /// 在后台线程加载模型并预热（第一次前向要编译 Metal 内核，几百毫秒），加载完由 [`Self::attach_loaded_model`] 接上。
    /// 没有模型文件就什么都不做。
    pub(super) fn load_local_model(&mut self) {
        if self.model_loader.is_some() || self.engine.has_sentence_scorer() {
            return;
        }
        let choice = self
            .settings
            .config()
            .model
            .kind
            .select(paths::p2c_model_path(), paths::model_path());
        let Some((kind, path)) = choice else {
            self.model_state = ModelState::Missing(self.settings.config().model.kind);
            self.sync_model_state();
            return;
        };
        let p2c = kind == LocalModelKind::Tongbian;
        self.model_state = ModelState::Loading(kind);
        self.sync_model_state();
        let (tx, rx) = channel::<Result<Box<dyn SentenceScorer>, NeuralError>>();
        let spawned = std::thread::Builder::new()
            .name("qingjian-model-load".to_owned())
            .spawn(move || {
                let started = std::time::Instant::now();
                // 预热要走各自真正的前向：第一次前向要编译 Metal 内核，几百毫秒
                let loaded = CharScorer::load(&path).and_then(|scorer| {
                    if p2c {
                        let scorer = P2cScorer::new(scorer)
                            .ok_or(NeuralError::Corrupt("含章·通变模型缺少 <sep> 分隔符"))?;
                        scorer.0.score_p2c("ni", &["你"])?;
                        Ok(Box::new(scorer) as Box<dyn SentenceScorer>)
                    } else {
                        scorer.score("", &["的"])?;
                        Ok(Box::new(scorer) as Box<dyn SentenceScorer>)
                    }
                });
                if loaded.is_ok() {
                    tracing::info!(
                        path = %path.display(),
                        kind = if p2c { "含章·通变" } else { "含章·知微" },
                        total_ms = started.elapsed().as_millis(),
                        "本地模型已加载并预热"
                    );
                }
                let _ = tx.send(loaded);
            });
        match spawned {
            Ok(_) => {
                self.model_loader = Some(rx);
                self.rescore.watch_loading();
            }
            Err(error) => {
                tracing::warn!(%error, "起不了模型加载线程，本地整句模型不用");
                self.model_state = ModelState::Failed(error.to_string());
                self.sync_model_state();
            }
        }
    }

    /// 加载线程有结果了就接到 Engine 上；每次查询和加载定时器都会看一眼，不阻塞。
    pub fn attach_loaded_model(&mut self) {
        if self.candidate_search.poll(&mut self.engine) {
            self.rescore_current_round();
            self.sync_model_state();
        }
        let Some(rx) = &self.model_loader else {
            if !self.candidate_search.loading() {
                self.rescore.stop_watching();
            }
            return;
        };
        match rx.try_recv() {
            Ok(Ok(scorer)) => {
                self.engine.set_async_sentence_scorer(Some(scorer));
                if let ModelState::Loading(kind) = &self.model_state {
                    self.model_state = ModelState::Ready(*kind);
                }
                self.model_loader = None;
                if !self.candidate_search.loading() {
                    self.rescore.stop_watching();
                }
                // 模型上线了：日志里补一条会话信息，之后的条目知道重排开着
                let version = self.version.clone();
                self.engine.log_session(&version, "macos");
                self.rescore_current_round();
                self.sync_model_state();
            }
            Ok(Err(error)) => {
                tracing::warn!(%error, "本地模型加载失败，不重排");
                self.model_loader = None;
                if !self.candidate_search.loading() {
                    self.rescore.stop_watching();
                }
                self.model_state = ModelState::Failed(error.to_string());
                self.sync_model_state();
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.model_loader = None;
                if !self.candidate_search.loading() {
                    self.rescore.stop_watching();
                }
                self.model_state = ModelState::Failed("加载线程已退出".into());
                self.sync_model_state();
            }
        }
    }

    /// 模型接上时用户正在组句：这一轮的查询从没见过打分器，不补查一次就永远错过重排。
    /// 补查只为攒下整句路径、起防抖，不动画面；用户已翻页或动过高亮就不打扰。
    fn rescore_current_round(&mut self) {
        if !self.engine.is_composing()
            || self.translation.is_some()
            || self.session.page != 0
            || self.session.navigated
        {
            return;
        }
        if self.engine.prepare_rescoring().is_ok() {
            tracing::info!("模型接上时正在组句，补一轮重排");
            self.schedule_rescoring();
        }
    }

    /// 模型还在后台加载。
    pub fn model_loading(&self) -> bool {
        self.model_loader.is_some() || self.candidate_search.loading()
    }

    /// 卸掉模型（配置关掉）。
    pub(super) fn unload_local_model(&mut self) {
        self.model_loader = None;
        self.engine.set_async_sentence_scorer(None);
        if !self.candidate_search.loading() {
            self.rescore.stop_watching();
        }
        self.rescore.stop();
        self.model_state = ModelState::Disabled;
        self.sync_model_state();
    }

    pub(super) fn sync_model_state(&self) {
        let mut label = self
            .model_state
            .label(self.settings.config().model.strength);
        if self.settings.config().model.candidate_search {
            label.push('\n');
            label.push_str(&self.candidate_search.state().label());
        }
        self.preferences.set_model_status(&label);
    }

    /// 每次查询之后：有整句路径等着打分就起防抖计时。
    pub fn schedule_rescoring(&mut self) {
        if self.engine.rescoring_pending() {
            self.rescore.schedule();
        }
    }

    /// 防抖到点：把攒着的整句路径送去后台，开始轮询。
    pub fn start_rescoring(&mut self) {
        if !self.engine.is_composing() {
            self.rescore.stop();
            return;
        }
        if self.engine.request_rescoring() || self.engine.rescoring_inflight() {
            self.rescore.start_polling();
        }
    }

    /// 轮询到点：分回来了就重查一次、重画当前页；用户已翻页或动过高亮就只留着分不动画面。
    pub fn poll_rescoring(&mut self) {
        let _latency = crate::imk::LatencySpan::new("model.poll_and_apply");
        if !self.engine.is_composing() || self.translation.is_some() {
            self.rescore.stop();
            return;
        }
        if !self.engine.poll_rescoring() {
            // 等太久多半是前文变了（上屏后接着打下一段）、结果作废；真卡住也只是这轮不重排
            if self
                .rescore
                .expired(std::time::Duration::from_millis(u64::from(
                    self.settings.config().model.max_delay_ms,
                )))
            {
                tracing::debug!("等本地整句模型超时，本轮不重排");
                self.rescore.stop();
            }
            return;
        }
        self.rescore.stop();
        // 符号面板开着时格子里是面板条目，不拿重排结果换掉
        if self.session.page != 0 || self.session.navigated || self.engine.symbol_panel().is_some()
        {
            return;
        }
        let Ok(mut query) = self.engine.query() else {
            return;
        };
        self.engine.annotate(&mut query.candidates);
        let preedit = Preedit::from_marked(&query.marked_segments(), query.segments_cursor());
        let cloud = self.session.layout.cloud().to_vec();
        self.reset_session(preedit, query.candidates.items);
        if !cloud.is_empty() {
            self.session.layout.set_cloud(cloud);
        }
        self.render();
        self.schedule_rescoring();
    }
}
