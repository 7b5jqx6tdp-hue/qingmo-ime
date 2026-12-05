//! 按输入顺序合并已注音词库，同词同读音保留第一份权重。

use std::collections::HashSet;
use std::fmt::Write;
use std::path::{Path, PathBuf};

use qingjian_dictionary::Dictionary;
use qingjian_format::Metadata;

use crate::error::ConvertError;

pub fn merge(inputs: &[PathBuf], out_dir: &Path) -> Result<(), ConvertError> {
    let mut seen = HashSet::new();
    let mut tsv = String::new();
    let mut report = Vec::new();
    let tables_dir = out_dir.join("rime-ice");
    std::fs::create_dir_all(&tables_dir)?;
    for input in inputs {
        let dictionary = Dictionary::from_path(input)?;
        let stem = input.file_stem().unwrap_or_default().to_string_lossy();
        // 重写可分选词库的来源信息，避免快照里的个人路径进入发布包。
        let metadata = Metadata {
            name: dictionary.metadata().map_or_else(
                || format!("雾凇拼音 · {stem}"),
                |metadata| metadata.name.clone(),
            ),
            license: "GPL-3.0-only".to_owned(),
            attribution: "iDvel 与雾凇拼音贡献者；自动注音使用 Rime".to_owned(),
            source: format!(
                "https://github.com/iDvel/rime-ice/blob/main/cn_dicts/{stem}.dict.yaml"
            ),
            version: "snapshot-2026-10-18".to_owned(),
            ..Metadata::default()
        };
        let temporary = tables_dir.join(format!("{stem}.qj.new"));
        dictionary.write_qj(&temporary, &metadata)?;
        std::fs::rename(temporary, tables_dir.join(format!("{stem}.qj")))?;
        let before = seen.len();
        append(&dictionary, &mut seen, &mut tsv);
        report.push(serde_json::json!({
            "table": input.file_stem().unwrap_or_default().to_string_lossy(),
            "input_entries": dictionary.len(),
            "retained_entries": seen.len() - before,
            "duplicate_entries": dictionary.len() - (seen.len() - before),
        }));
    }
    if seen.is_empty() {
        return Err(ConvertError::Format {
            path: out_dir.to_path_buf(),
            line: 0,
            reason: "no usable dictionary entries".to_owned(),
        });
    }
    let dictionary = Dictionary::parse(&tsv)?;
    let metadata = Metadata {
        name: "青墨·雾凇拼音".to_owned(),
        license: "GPL-3.0-only".to_owned(),
        attribution: "iDvel 与雾凇拼音贡献者；自动注音使用 Rime".to_owned(),
        source: "https://github.com/iDvel/rime-ice".to_owned(),
        version: "snapshot-2026-10-18".to_owned(),
        generator: format!("qingmo merge {}", env!("CARGO_PKG_VERSION")),
        ..Metadata::default()
    };
    let temporary = out_dir.join("qingmo-dict.qj.new");
    dictionary.write_qj(&temporary, &metadata)?;
    std::fs::rename(temporary, out_dir.join("qingmo-dict.qj"))?;
    std::fs::write(
        out_dir.join("merge-report.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "entries": dictionary.len(), "tables": report,
            "duplicates": "first table wins by (text, canonical reading)",
        }))?,
    )?;
    tracing::info!(entries = dictionary.len(), "雾凇主词库已生成");
    Ok(())
}

fn append(dictionary: &Dictionary, seen: &mut HashSet<(String, String)>, tsv: &mut String) {
    for entry in dictionary.entries() {
        if seen.insert((entry.text.to_owned(), entry.pinyin.to_owned())) {
            writeln!(tsv, "{}\t{}\t{}", entry.text, entry.pinyin, entry.frequency)
                .expect("writing to String cannot fail");
        }
    }
}

#[cfg(test)]
mod tests;
