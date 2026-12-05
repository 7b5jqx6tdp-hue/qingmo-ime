//! 回放期间按日志里记的方案装配引擎。
//!
//! 每条上屏的 `scheme` 字段写着当时用的是哪套方案（双拼的键、`zhuyin`、形码的 `wubi`、全拼为空），
//! 回放要照着还原，否则拿拼音的读法去喂形码的键、或者反过来，算出来的命中率没有意义。
//! 整份日志通常只有一套方案，所以只在方案串变化时才动码表——`Engine::set_code_table` 收所有权，
//! 换一次要克隆一份 8.9 万条的码表。

use qingjian_core::{CodeScheme, Engine};
use qingjian_dictionary::CodeTable;
use qingjian_platform::Scheme;
use qingjian_platform::{code_schemes, shuangpin_schemes};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// 按日志里的方案串装配引擎，并记住当前装的是哪套。
pub struct SchemeSwitcher {
    /// 当前已装配的方案串；没装过是 `None`。
    current: Option<String>,

    /// 日志里出现形码时用的码表；没给 `--wubi` 就是 `None`，那部分日志回放不了。
    table: Option<CodeTable>,

    user_dir: Option<PathBuf>,

    bundled: Option<PathBuf>,
}

impl SchemeSwitcher {
    pub fn new(table: Option<CodeTable>) -> Self {
        Self {
            current: None,
            table,
            user_dir: None,
            bundled: None,
        }
    }

    pub fn with_sources(mut self, user_dir: Option<&Path>) -> Self {
        self.user_dir = user_dir.map(Path::to_path_buf);
        self.bundled = Some(PathBuf::from("assets/schemes"));
        self
    }

    fn parts<'a>(&self, key: &'a str) -> (&'a str, Option<&'a str>) {
        if let Some((p, c)) = key.split_once('+') {
            return (p, Some(c));
        }
        if matches!(key, "wubi" | "wubi86")
            || code_schemes::find(key, self.user_dir.as_deref(), self.bundled.as_deref()).is_some()
        {
            ("none", Some(key))
        } else {
            (key, None)
        }
    }
    pub fn can_replay(&self, key: &str) -> bool {
        let (p, c) = self.parts(key);
        let pinyin = p.parse::<Scheme>().is_ok()
            || shuangpin_schemes::find(p, self.user_dir.as_deref(), self.bundled.as_deref())
                .is_some();
        let code = c.is_none_or(|id| {
            (id == "wubi" && self.table.is_some())
                || code_schemes::find(
                    if id == "wubi" { "wubi86" } else { id },
                    self.user_dir.as_deref(),
                    self.bundled.as_deref(),
                )
                .is_some()
        });
        pinyin && code
    }
    pub fn apply(&mut self, engine: &mut Engine, key: &str) {
        if self.current.as_deref() == Some(key) {
            return;
        }
        let (p, c) = self.parts(key);
        let scheme = p.parse::<Scheme>().unwrap_or_default();
        if let Some(entry) =
            shuangpin_schemes::find(p, self.user_dir.as_deref(), self.bundled.as_deref())
        {
            engine.set_shuangpin_layout(Some(Arc::clone(&entry.layout)));
        } else {
            engine.set_shuangpin(scheme.shuangpin());
        }
        engine.set_zhuyin_mode(scheme == Scheme::Zhuyin);
        engine.set_phonetic(scheme.is_on());
        let code = c.and_then(|id| {
            if id == "wubi" && self.table.is_some() {
                return self.table.clone().map(|t| CodeScheme::new("wubi", t));
            }
            code_schemes::find(
                if id == "wubi" { "wubi86" } else { id },
                self.user_dir.as_deref(),
                self.bundled.as_deref(),
            )
            .and_then(|e| e.load().ok())
        });
        engine.set_code_scheme(code);
        self.current = Some(key.to_owned());
    }
}

/// 日志里的方案串拆成「拼音侧方案 + 形码开没开」：
/// `"xiaohe+wubi"` → 小鹤 + 开；`"wubi"` → 拼音关 + 开；`""` → 全拼 + 关。
/// 空串与认不出来的写法都按全拼（老日志里没有这个字段）。
#[cfg(test)]
fn split(key: &str) -> (Scheme, bool) {
    if let Some(pinyin) = key.strip_suffix("+wubi") {
        return (pinyin.parse().unwrap_or_default(), true);
    }
    if key == "wubi" {
        return (Scheme::Off, true);
    }
    (key.parse().unwrap_or_default(), false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_which_schemes_need_a_table() {
        let without = SchemeSwitcher::new(None);
        assert!(without.can_replay(""));
        assert!(without.can_replay("xiaohe"));
        assert!(without.can_replay("zhuyin"));
        assert!(!without.can_replay("wubi"));

        let table = CodeTable::parse("一\tggll\t100\n").unwrap();
        assert!(SchemeSwitcher::new(Some(table)).can_replay("wubi"));
    }

    #[test]
    fn applying_a_code_scheme_hands_the_table_to_the_engine() {
        use qingjian_dictionary::Dictionary;

        let table = CodeTable::parse("一\tggll\t100\n").unwrap();
        let mut switcher = SchemeSwitcher::new(Some(table));
        let mut engine = Engine::new(Dictionary::parse("开\tkai\t100\n").unwrap());

        switcher.apply(&mut engine, "wubi");
        engine.set_input("ggll");
        assert_eq!(engine.query().unwrap().candidates.items[0].text, "一");

        // 切回全拼：码表卸掉，同一串编码不再出中文候选
        switcher.apply(&mut engine, "");
        engine.set_input("ggll");
        let texts: Vec<String> = engine
            .query()
            .map(|q| q.candidates.items.into_iter().map(|c| c.text).collect())
            .unwrap_or_default();
        assert!(!texts.contains(&"一".to_owned()));
    }

    #[test]
    fn scheme_strings_split_into_the_two_axes() {
        // 老日志没有 scheme 字段，解出来是全拼、不开形码
        assert_eq!(split(""), (Scheme::Pinyin, false));
        assert_eq!(split("没见过的写法"), (Scheme::Pinyin, false));
        assert_eq!(
            split("xiaohe"),
            (
                Scheme::Shuangpin(qingjian_core::ShuangpinScheme::Xiaohe),
                false
            )
        );
        // 只用形码
        assert_eq!(split("wubi"), (Scheme::Off, true));
        // 混输：拼音侧那部分照解，形码跟着开
        assert_eq!(
            split("xiaohe+wubi"),
            (
                Scheme::Shuangpin(qingjian_core::ShuangpinScheme::Xiaohe),
                true
            )
        );
        assert_eq!(split("pinyin+wubi"), (Scheme::Pinyin, true));
        assert_eq!(split("zhuyin+wubi"), (Scheme::Zhuyin, true));
    }
}
