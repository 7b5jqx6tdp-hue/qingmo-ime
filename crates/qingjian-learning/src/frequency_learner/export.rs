//! 将新动态词典导出为独立旧版兼容目录；不覆盖日用学习表。

use super::FrequencyLearner;
use crate::LearningError;
use qingjian_core::storage::write_atomic;
use std::io::{self, Write};
use std::path::Path;

impl FrequencyLearner {
    /// 输出是旧数据加新词的兼容快照；旧版无法表示 tick、活跃度和删除标记。
    pub fn export_legacy(&self, directory: &Path) -> Result<usize, LearningError> {
        std::fs::create_dir(directory)?;
        if !self.dynamics.initialized {
            std::fs::remove_dir(directory)?;
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "dynamics state has not been initialized",
            )
            .into());
        }
        let mut counts = self.counts.clone();
        let mut words = self.words.clone();
        let mut choices = self.choices.clone();
        let mut exported = 0;
        for ((pinyin, text), entry) in &self.dynamics.entries {
            if entry.commits < 0 {
                words.remove(text);
                continue;
            }
            if entry.commits == 0 {
                continue;
            }
            let count = u32::try_from(entry.commits).unwrap_or(u32::MAX);
            counts
                .entry(text.clone())
                .and_modify(|n| *n = (*n).max(count))
                .or_insert(count);
            words.insert(text.clone(), pinyin.clone());
            choices
                .entry(pinyin.replace(' ', ""))
                .or_default()
                .entry(text.clone())
                .and_modify(|c| c.count = c.count.max(count))
                .or_insert_with(|| super::Choice::new(count, super::today()));
            exported += 1;
        }
        write_atomic(&directory.join("user.tsv"), |f| {
            for (text, count) in &counts {
                writeln!(f, "{text}\t{count}")?;
            }
            Ok(())
        })?;
        write_atomic(&directory.join("user-words.tsv"), |f| {
            for (text, pinyin) in &words {
                writeln!(f, "{text}\t{pinyin}\t100")?;
            }
            Ok(())
        })?;
        write_atomic(&directory.join("user-choices.tsv"), |f| {
            for (input, texts) in &choices {
                for (text, count) in texts {
                    writeln!(f, "{input}\t{text}\t{}\t{}", count.count, count.last_used)?;
                }
            }
            Ok(())
        })?;
        if let Some(path) = &self.path {
            for name in ["user-english.tsv", "user-ngram.tsv", "user-typos.tsv"] {
                let source = path.with_file_name(name);
                if source.is_file() {
                    std::fs::copy(source, directory.join(name))?;
                }
            }
        }
        Ok(exported)
    }
}
