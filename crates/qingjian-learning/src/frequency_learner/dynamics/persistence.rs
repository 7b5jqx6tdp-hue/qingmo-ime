//! 版本化动态记录的严格元数据检查与原子保存；损坏文件不被空表覆盖。

use super::{Dynamics, valid};
use qingjian_core::{DynamicEntry, storage::write_atomic};
use std::io::{self, Write};
use std::path::Path;

const HEADER: &str = "# qingmo-dynamics-v1";

impl Dynamics {
    pub fn parse(source: &str) -> io::Result<Self> {
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid dynamics v1 data");
        let mut lines = source.lines();
        if lines.next() != Some(HEADER) {
            return Err(invalid());
        }
        let fields: Vec<_> = lines.next().ok_or_else(invalid)?.split('\t').collect();
        if fields.len() != 4 || fields[0] != "# state" {
            return Err(invalid());
        }
        let mut state = Self {
            tick: fields[1].parse().map_err(|_| invalid())?,
            mapped: fields[2].parse().map_err(|_| invalid())?,
            unresolved: fields[3].parse().map_err(|_| invalid())?,
            initialized: true,
            ..Self::default()
        };
        for line in lines.filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let f: Vec<_> = line.split('\t').collect();
            if f.len() != 5 || !valid(f[1], f[0]) {
                return Err(invalid());
            }
            let entry = DynamicEntry {
                commits: f[2].parse().map_err(|_| invalid())?,
                tick: f[3].parse().map_err(|_| invalid())?,
                activity: f[4].parse().map_err(|_| invalid())?,
            };
            if entry.commits == i64::MIN
                || entry.tick > state.tick
                || !entry.activity.is_finite()
                || entry.activity < 0.0
                || state
                    .entries
                    .insert((f[0].into(), f[1].into()), entry)
                    .is_some()
            {
                return Err(invalid());
            }
        }
        Ok(state)
    }

    pub fn save(&mut self, path: &Path) -> io::Result<()> {
        write_atomic(path, |file| {
            writeln!(file, "{HEADER}")?;
            writeln!(
                file,
                "# state\t{}\t{}\t{}",
                self.tick, self.mapped, self.unresolved
            )?;
            writeln!(file, "# pinyin\ttext\tcommits\ttick\tactivity")?;
            for ((pinyin, text), entry) in &self.entries {
                writeln!(
                    file,
                    "{pinyin}\t{text}\t{}\t{}\t{:.17e}",
                    entry.commits, entry.tick, entry.activity
                )?;
            }
            Ok(())
        })?;
        self.dirty = false;
        Ok(())
    }
}
