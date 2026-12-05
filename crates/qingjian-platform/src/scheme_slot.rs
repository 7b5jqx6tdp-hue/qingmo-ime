//! 壳手里「现在装着哪套方案」：按配置的两条轴装配引擎，形码方案与码表文件都没变时不重读码表。
//!
//! 每次配置热加载都会走到这里，而大多数时候改的是别的设置；8.9 万条的码表每次重读一遍是白花的。
//! 用户双拼方案只是一张小键位表，每次都重新读，变了才换进引擎。

use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use qingjian_core::Engine;

use crate::code_schemes::{self, CodeSchemeEntry};
use crate::shuangpin_schemes::{self, ShuangpinSchemeEntry};
use crate::{Config, DictionariesConfig, Scheme};

/// 码表与各本形码词库的修改时间与长度：都没变就当没改。
type Stamp = Vec<(Option<SystemTime>, u64)>;

/// 当前装上的用户双拼方案与形码方案（含码表文件的指纹）；没选或没装上为 `None`。
#[derive(Debug, Default)]
pub struct SchemeSlot {
    shuangpin: Option<ShuangpinSchemeEntry>,

    code: Option<(CodeSchemeEntry, Stamp)>,
}

impl SchemeSlot {
    /// 按配置装配引擎：拼音侧（`[general] scheme`：全拼 / 双拼 / 用户双拼 / 注音 / 关）与
    /// 形码侧（`[general] code`，加上 `[code.<id>]` 里用户改的规则）。两边都开就是混输，见 `Engine::query_mixed`。
    ///
    /// 选了的方案找不到或读不了时警告并退回拼音（配置说五笔、引擎一个字都打不出更糟）；用户双拼找不到退回全拼。
    /// 每次都重新找方案（用户可能刚换了方案、刚放进新方案），但找到的形码方案与装着的是同一套、码表文件也没动时不重读，
    /// 只改规则。`bundled` 是随包的 `schemes` 目录。
    pub fn apply(
        &mut self,
        engine: &mut Engine,
        config: &Config,
        user_dir: Option<&Path>,
        bundled: Option<&Path>,
    ) {
        let pinyin = config.general.scheme();
        let shuangpin = config.general.custom_shuangpin();
        self.apply_shuangpin(engine, pinyin, shuangpin.as_deref(), user_dir, bundled);
        if config.general.moqi_flykeys
            && shuangpin.is_none()
            && pinyin == Scheme::Shuangpin(qingjian_core::ShuangpinScheme::Ziranma)
            && let Some(layout) = engine.shuangpin()
        {
            match layout
                .clone()
                .with_flykeys(qingjian_core::shuangpin::MOQI_ZIRANMA_FLYKEYS)
            {
                Ok(layout) => {
                    let layout =
                        if config.general.moqi_ambiguous_flykeys && config.general.code().is_none()
                        {
                            match layout.clone().with_equivalences(
                                qingjian_core::shuangpin::MOQI_ZIRANMA_EQUIVALENCES,
                            ) {
                                Ok(layout) => layout,
                                Err(error) => {
                                    tracing::error!(%error, "自然码双读规则不合法，保留无冲突飞键");
                                    layout
                                }
                            }
                        } else {
                            layout
                        };
                    engine.set_shuangpin_layout(Some(Arc::new(layout)));
                }
                Err(error) => tracing::error!(%error, "自然码飞键规则不合法，保留原双拼"),
            }
        }
        engine.set_zhuyin_mode(pinyin == Scheme::Zhuyin);
        self.apply_code(engine, config, user_dir, bundled);
        // 拼音侧关掉且形码装上了才是「只用形码」；两边都没有时留拼音兜底（否则一个候选都没有）
        engine.set_phonetic(pinyin.is_on() || self.code.is_none());
    }

    fn apply_shuangpin(
        &mut self,
        engine: &mut Engine,
        pinyin: Scheme,
        id: Option<&str>,
        user_dir: Option<&Path>,
        bundled: Option<&Path>,
    ) {
        let wanted = match (pinyin, id) {
            (_, Some(id)) => {
                let found = shuangpin_schemes::find(id, user_dir, bundled);
                if found.is_none() {
                    tracing::warn!(id, "选了双拼方案但找不到，按全拼输入");
                }
                found
            }
            _ => None,
        };
        if wanted.is_some() && wanted == self.shuangpin {
            return;
        }
        match &wanted {
            Some(entry) => {
                tracing::info!(id = %entry.id, "双拼方案已载入");
                engine.set_shuangpin_layout(Some(Arc::clone(&entry.layout)));
            }
            None => engine.set_shuangpin(pinyin.shuangpin()),
        }
        self.shuangpin = wanted;
    }

    fn apply_code(
        &mut self,
        engine: &mut Engine,
        config: &Config,
        user_dir: Option<&Path>,
        bundled: Option<&Path>,
    ) {
        let entry = config.general.code().and_then(|id| {
            let found = code_schemes::find(&id, user_dir, bundled);
            if found.is_none() {
                tracing::warn!(id, "选了形码方案但找不到，仍按拼音输入");
            }
            found.map(|mut entry| {
                entry
                    .words
                    .retain(|path| is_enabled(&config.dictionaries, path));
                entry.with_rules(config.code_rules(&id))
            })
        });
        let wanted = entry.map(|entry| {
            let stamp = stamp(&entry);
            (entry, stamp)
        });
        if let (Some((entry, stamp)), Some((loaded, loaded_stamp))) = (&wanted, &self.code)
            && same_table(entry, loaded)
            && stamp == loaded_stamp
            && engine.code_scheme().is_some()
        {
            engine.set_code_rules(entry.auto_commit, entry.top);
            self.code = wanted;
            return;
        }
        self.code = wanted.and_then(|(entry, stamp)| match entry.load() {
            Ok(scheme) => {
                tracing::info!(
                    id = %entry.id,
                    table = %entry.table.display(),
                    words = entry.words.len(),
                    entries = scheme.table.len(),
                    "形码方案已载入"
                );
                engine.set_code_scheme(Some(scheme));
                Some((entry, stamp))
            }
            Err(error) => {
                tracing::error!(%error, table = %entry.table.display(), "形码码表读不了，仍按拼音输入");
                None
            }
        });
        if self.code.is_none() {
            engine.set_code_scheme(None);
        }
    }

    /// 装上的用户双拼方案的名字。
    pub fn shuangpin_label(&self) -> Option<&str> {
        self.shuangpin.as_ref().map(|entry| entry.label.as_str())
    }

    /// 装上的形码方案的名字。
    pub fn code_label(&self) -> Option<&str> {
        self.code.as_ref().map(|(entry, _)| entry.label.as_str())
    }

    /// 状态条上的方案名，见 [`scheme_label`]。
    pub fn scheme_label(&self, pinyin: Scheme) -> String {
        let mut parts = Vec::new();
        if let Some(code) = self.code_label() {
            parts.push(code);
        }
        if pinyin.is_on() {
            parts.push(self.shuangpin_label().unwrap_or(pinyin.label()));
        }
        parts.join(" + ")
    }

    /// 主题显示的方案名，见 [`scheme_name`]。
    pub fn scheme_name(&self, pinyin: Scheme) -> String {
        self.scheme_label(pinyin)
    }
}

/// 换了这几项才要重读码表；只改规则不用。
fn same_table(a: &CodeSchemeEntry, b: &CodeSchemeEntry) -> bool {
    a.id == b.id && a.table == b.table && a.words == b.words && a.code_length == b.code_length
}

/// 形码词库与拼音词库共用 `[dictionaries] disabled`，按文件名开关。
fn is_enabled(config: &DictionariesConfig, path: &Path) -> bool {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .is_none_or(|stem| config.is_enabled(stem))
}

fn stamp(entry: &CodeSchemeEntry) -> Stamp {
    std::iter::once(&entry.table)
        .chain(&entry.words)
        .map(|path| {
            std::fs::metadata(path).map_or((None, 0), |metadata| {
                (metadata.modified().ok(), metadata.len())
            })
        })
        .collect()
}
