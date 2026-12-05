//! 输入方案与辅码装配：热加载时仅重读改变的码表，用户方案始终放在青墨独立目录。

use super::Host;
use crate::app::paths;
use qingjian_platform::{Config, code_tables::AuxCodeSources};

pub(super) fn bundled() -> Option<std::path::PathBuf> {
    paths::resources_dir().ok().map(|p| p.join("schemes"))
}
pub(super) fn aux_sources() -> AuxCodeSources {
    AuxCodeSources {
        bundled_codes: paths::resources_dir().ok().map(|p| p.join("codes")),
        user_codes: paths::user_data_dir().map(|p| p.join("codes")),
        bundled_schemes: bundled(),
        user_dir: paths::user_data_dir(),
    }
}
impl Host {
    pub(super) fn apply_input_schemes(&mut self, config: &Config) -> bool {
        self.engine
            .set_moqi_short_words(config.general.moqi_short_words);
        self.engine
            .set_moqi_super_two(config.general.moqi_super_two);
        self.engine
            .set_moqi_super_three(config.general.moqi_super_three);
        self.engine
            .set_moqi_super_four(config.general.moqi_super_four);
        self.engine
            .set_short_code_hints(config.general.short_code_hints);
        self.window.configure_input_feedback(
            (config.general.chord_enabled && config.general.chord_feedback)
                || config.general.flykey_feedback,
            config.general.chord_feedback_ms(),
            config.general.animations,
        );
        let sources = aux_sources();
        let files = sources.snapshot();
        let code = config.general.code();
        let pinyin = if config.general.scheme.trim().is_empty() {
            config.general.scheme().key().to_owned()
        } else {
            config.general.scheme.clone()
        };
        let rules = code
            .as_deref()
            .map(|id| config.code_rules(id))
            .unwrap_or_default();
        let desired = (
            pinyin,
            code,
            rules,
            config.dictionaries.clone(),
            config.general.moqi_flykeys,
            config.general.moqi_ambiguous_flykeys,
        );
        let changed = self.applied_input.as_ref() != Some(&desired) || self.scheme_files != files;
        if changed {
            self.window.clear_input_feedback();
            self.scheme_slot.apply(
                &mut self.engine,
                config,
                paths::user_data_dir().as_deref(),
                bundled().as_deref(),
            );
            tracing::info!(
                requested = config.general.moqi_ambiguous_flykeys,
                active = self
                    .engine
                    .shuangpin()
                    .is_some_and(|layout| layout.has_equivalences()),
                "输入方案双读状态已应用"
            );
            self.applied_input = Some(desired);
        }
        if self
            .applied_aux
            .as_ref()
            .is_none_or(|old| !old.same_tables(&config.aux_code))
            || self.scheme_files != files
        {
            self.engine.set_aux_codes(sources.load(&config.aux_code));
        }
        self.applied_aux = Some(config.aux_code.clone());
        self.engine.set_aux_enabled(config.aux_code.enabled);
        self.engine.set_positioned_aux(config.aux_code.positioned);
        self.engine
            .set_aux_commit_rules(config.aux_code.auto_commit, config.aux_code.top);
        if let Err(error) = self
            .engine
            .set_positioned_aux_keys(config.shortcut.positioned_aux)
        {
            tracing::error!(%error, "定位辅码快捷键配置无效");
        }
        self.engine.set_aux_match_mode(config.aux_code.match_mode);
        self.engine
            .set_aux_code_key(config.general.aux_code_key(), config.general.page_keys());
        self.engine.set_aux_show(config.general.aux_code_show);
        self.engine.set_aux_hint_mode(config.general.aux_hint);
        self.engine
            .set_aux_keep_empty(config.general.aux_code_keep_empty);
        self.scheme_files = files;
        changed
    }

    /// 方案改变后旧候选与迟到建议不再适用；按键保留，用新方案重建显示。
    pub(super) fn refresh_changed_input_scheme(&mut self) {
        self.rescore.stop();
        self.cancel_prediction();
        if !self.engine.is_composing()
            || self.translation.is_some()
            || self.engine.symbol_panel().is_some()
        {
            return;
        }
        let Ok(mut query) = self.engine.query() else {
            let raw = self.engine.raw_preedit();
            let cursor = raw.text[..raw.cursor_bytes].chars().count();
            self.reset_session(
                crate::candidates::Preedit::plain(&raw.text, cursor),
                Vec::new(),
            );
            self.render();
            return;
        };
        self.engine.annotate(&mut query.candidates);
        let preedit = crate::candidates::Preedit::from_marked(
            &query.marked_segments(),
            query.segments_cursor(),
        );
        self.reset_session(preedit, query.candidates.items);
        self.render();
        self.schedule_rescoring();
    }
    pub(super) fn reload_scheme_files(&mut self) {
        if super::dictionaries::dictionary_files() != self.dictionary_files {
            self.reload_dictionaries();
        }
        // 双拼文件小；形码由 SchemeSlot 比指纹，未改变不再读表。
        let changed = aux_sources().snapshot() != self.scheme_files;
        let config = self.settings.config().clone();
        if changed {
            self.apply_config(false);
        } else if self.apply_input_schemes(&config) {
            self.refresh_changed_input_scheme();
        }
    }
}
