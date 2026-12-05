//! 后台重组主词库；同一时间只跑一个任务，连续勾选只接纳最后一份配置。

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use qingjian_dictionary::{Dictionary, DictionaryError};
use qingjian_platform::rime_ice;

use crate::app::paths;
use crate::host::Host;

pub struct DictionaryLoader {
    pub disabled: Vec<String>,

    receiver: Receiver<Result<Dictionary, DictionaryError>>,
}

impl DictionaryLoader {
    pub fn start(resources: PathBuf, disabled: Vec<String>) -> std::io::Result<Self> {
        let (sender, receiver) = channel();
        let selection = disabled.clone();
        std::thread::Builder::new()
            .name("qingmo-dictionary-load".to_owned())
            .spawn(move || {
                let _ = sender.send(rime_ice::load(&resources, &selection));
            })?;
        Ok(Self { disabled, receiver })
    }
}

impl Host {
    pub(super) fn reload_rime_dictionary(&mut self) {
        if self.dictionary_loader.is_some() {
            return;
        }
        let disabled = rime_ice::disabled_ids(&self.settings.config().dictionaries.rime_disabled);
        if disabled == self.applied_rime {
            return;
        }
        let result = paths::resources_dir()
            .map_err(|error| error.to_string())
            .and_then(|resources| {
                DictionaryLoader::start(resources, disabled).map_err(|error| error.to_string())
            });
        match result {
            Ok(loader) => {
                self.dictionary_loader = Some(loader);
                self.dictionary_monitor.start();
                self.preferences
                    .set_dictionary_status("正在应用词库选择，完成前继续使用原词库…");
            }
            Err(error) => {
                tracing::warn!(%error, "无法启动词库重组，保留原词库");
                self.preferences
                    .set_dictionary_status("词库选择未能应用，仍使用原词库；请重试。");
            }
        }
    }

    pub fn poll_dictionary_load(&mut self) {
        let Some(loader) = &self.dictionary_loader else {
            self.dictionary_monitor.stop();
            return;
        };
        let result = match loader.receiver.try_recv() {
            Ok(result) => result.map_err(|error| error.to_string()),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("词库加载线程已退出".to_owned()),
        };
        let loaded = self.dictionary_loader.take().expect("加载任务仍存在");
        self.dictionary_monitor.stop();
        let current = rime_ice::disabled_ids(&self.settings.config().dictionaries.rime_disabled);
        if loaded.disabled != current {
            self.preferences.set_dictionary_status("");
            self.reload_rime_dictionary();
            return;
        }
        match result {
            Ok(dictionary) => {
                tracing::info!(entries = dictionary.len(), "雾凇词库选择已生效");
                self.engine.set_dictionary(dictionary);
                self.applied_rime = current;
                self.preferences
                    .set_dictionary_status("词库选择已生效，下次输入使用新词库。");
            }
            Err(error) => {
                tracing::warn!(%error, "词库重组失败，保留原词库");
                self.preferences
                    .set_dictionary_status("词库加载失败，仍使用原词库；请重试或恢复文件。");
            }
        }
    }
}
