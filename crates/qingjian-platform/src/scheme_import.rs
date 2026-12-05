//! 方案导入与双拼副本：先校验，在临时目录组装，最后重命名；同名方案不覆盖。

use crate::{Scheme, aux_schemes, code_schemes, shuangpin_schemes};
use qingjian_dictionary::{AuxCodeTable, CodeTable};
use std::path::{Component, Path, PathBuf};

/// 已校验的导入结果，供设置页显示和定位文件。
#[derive(Debug)]
pub struct ImportedScheme {
    pub id: String,

    pub name: String,

    pub path: PathBuf,

    /// 双拼为可达性提示，形码为条数说明。
    pub detail: String,
}

/// 从目录（scheme.toml + 码表）、scheme.toml 或形码 TSV 导入；不替换已有目录。
pub fn import(source: &Path, user: &Path) -> Result<ImportedScheme, String> {
    let directory = if source.is_dir() {
        Some(source)
    } else if source.file_name().is_some_and(|n| n == "scheme.toml") {
        source.parent()
    } else {
        None
    };
    let (descriptor, table, stem) = match directory {
        Some(dir) => {
            let text =
                std::fs::read_to_string(dir.join("scheme.toml")).map_err(|e| e.to_string())?;
            let value: toml::Value = toml::from_str(&text).map_err(|e| e.to_string())?;
            let kind = value
                .get("type")
                .and_then(toml::Value::as_str)
                .unwrap_or("code");
            let table = if kind == "shuangpin" {
                None
            } else {
                let name = value
                    .get("table")
                    .and_then(toml::Value::as_str)
                    .unwrap_or("table.tsv");
                Some(read_resource(dir, name)?)
            };
            (
                text,
                table,
                dir.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("my-scheme")
                    .to_owned(),
            )
        }
        None => {
            let text = std::fs::read_to_string(source).map_err(|e| e.to_string())?;
            let table = CodeTable::parse(&text).map_err(|e| e.to_string())?;
            if table.is_empty() {
                return Err(
                    "码表没有可输入的字母编码；请使用「词、Tab、编码、Tab、词频」格式".into(),
                );
            }
            let name = source
                .file_stem()
                .and_then(|n| n.to_str())
                .unwrap_or("我的形码");
            let mut document = toml_edit::DocumentMut::new();
            document["name"] = toml_edit::value(name);
            document["table"] = toml_edit::value("table.tsv");
            (
                document.to_string(),
                Some((PathBuf::from("table.tsv"), text.into_bytes())),
                name.to_owned(),
            )
        }
    };
    let mut extras = Vec::new();
    if let Some(dir) = directory {
        let value: toml::Value = toml::from_str(&descriptor).map_err(|e| e.to_string())?;
        if let Some(name) = value.get("decomposition").and_then(toml::Value::as_str) {
            extras.push(read_resource(dir, name)?);
        }
        // 只保留公开的来源及许可旁文件，不递归复制未知文件或个人数据。
        for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if entry.path().is_file()
                && (name.starts_with("LICENSE")
                    || matches!(
                        name.as_ref(),
                        "SOURCE.md" | "SOURCE.json" | "SOURCE-HEADERS.md"
                    ))
            {
                extras.push(read_resource(dir, &name)?);
            }
        }
    }
    install(user, &stem, &descriptor, table.as_ref(), &extras)
}

fn read_resource(dir: &Path, name: &str) -> Result<(PathBuf, Vec<u8>), String> {
    let relative = Path::new(name);
    if relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err("资源文件名必须是方案目录内的相对路径".into());
    }
    let actual = dir
        .join(relative)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !actual.starts_with(dir.canonicalize().map_err(|e| e.to_string())?) {
        return Err("资源必须位于方案目录内".into());
    }
    Ok((
        relative.to_path_buf(),
        std::fs::read(actual).map_err(|e| e.to_string())?,
    ))
}

fn install(
    user: &Path,
    stem: &str,
    descriptor: &str,
    table: Option<&(PathBuf, Vec<u8>)>,
    extras: &[(PathBuf, Vec<u8>)],
) -> Result<ImportedScheme, String> {
    let dir = user.join("schemes");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let base = normalized_id(stem);
    let mut id = base.clone();
    let mut suffix = 2;
    while dir.join(&id).exists() {
        id = format!("{base}-{suffix}");
        suffix += 1;
    }
    let staging = dir.join(format!(
        ".import-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    std::fs::create_dir(&staging).map_err(|e| e.to_string())?;
    // 解析器按目录名验证 id，真正校验放到暂存目录下同名子目录。
    let candidate = staging.join(&id);
    let result = (|| {
        std::fs::create_dir(&candidate).map_err(|e| e.to_string())?;
        std::fs::write(candidate.join("scheme.toml"), descriptor).map_err(|e| e.to_string())?;
        for (relative, bytes) in table.into_iter().chain(extras) {
            let path = candidate.join(relative);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(path, bytes).map_err(|e| e.to_string())?;
        }
        let value: toml::Value = toml::from_str(descriptor).map_err(|e| e.to_string())?;
        let kind = value
            .get("type")
            .and_then(toml::Value::as_str)
            .unwrap_or("code");
        let (name, detail) = match kind {
            "shuangpin" => {
                let scheme = shuangpin_schemes::from_dir(&candidate)
                    .ok_or("双拼键位不合法，请检查声母、韵母和零声母的写法")?;
                let missing = scheme.layout.check()?;
                (
                    scheme.label,
                    if missing.is_empty() {
                        "全部音节可输入".into()
                    } else {
                        format!("这些音节没有键位：{}", missing.join("、"))
                    },
                )
            }
            "aux" => {
                let scheme = aux_schemes::from_dir(&candidate).ok_or("辅码方案或词码规则不合法")?;
                let table = AuxCodeTable::from_path(&scheme.table).map_err(|e| e.to_string())?;
                if table.is_empty() {
                    return Err("辅码表为空".into());
                }
                let count = table.len();
                if let Some(path) = &scheme.decomposition {
                    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                    qingjian_dictionary::AuxHintedTable::new(table)
                        .set_hints(&source)
                        .map_err(|e| e.to_string())?;
                }
                (scheme.label, format!("{count} 条辅码"))
            }
            "" | "code" => {
                let scheme = code_schemes::from_dir(&candidate)
                    .ok_or("形码方案不合法，请检查码表路径与码长")?;
                let loaded = scheme.load().map_err(|e| e.to_string())?;
                if loaded.table.is_empty() || loaded.code_length == 0 {
                    return Err("形码码表为空，或满码长度为零".into());
                }
                (
                    scheme.label,
                    format!(
                        "{} 条编码，满码 {} 键",
                        loaded.table.len(),
                        loaded.code_length
                    ),
                )
            }
            _ => return Err("type 只能是 code、shuangpin 或 aux".into()),
        };
        let destination = dir.join(&id);
        std::fs::rename(&candidate, &destination).map_err(|e| e.to_string())?;
        Ok(ImportedScheme {
            id,
            name,
            path: destination,
            detail,
        })
    })();
    let _ = std::fs::remove_dir_all(staging);
    result
}

/// 以当前内置方案为底子生成可编辑副本；当前已为自定义方案时复制其描述。
pub fn duplicate_shuangpin(
    key: &str,
    user: &Path,
    bundled: Option<&Path>,
) -> Result<ImportedScheme, String> {
    let (base, document) = if let Ok(Scheme::Shuangpin(scheme)) = key.parse::<Scheme>() {
        let mut doc = toml_edit::DocumentMut::new();
        doc["type"] = toml_edit::value("shuangpin");
        doc["name"] = toml_edit::value(format!("我的{}", scheme.label()));
        doc["base"] = toml_edit::value(scheme.key());
        (
            format!("my-{}", scheme.key()),
            doc.to_string()
                + "\n# 在 [finals]、[initials]、[zero] 中写需要修改的键位；写法见使用说明。\n",
        )
    } else if shuangpin_schemes::find(key, Some(user), bundled).is_some() {
        let path = user.join("schemes").join(key).join("scheme.toml");
        (
            format!("{key}-copy"),
            std::fs::read_to_string(path).map_err(|e| e.to_string())?,
        )
    } else {
        return Err("请先选择一套双拼方案，再创建副本".into());
    };
    install(user, &base, &document, None, &[])
}

fn normalized_id(stem: &str) -> String {
    let mut base: String = stem
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'))
        .take(40)
        .collect();
    if !code_schemes::is_valid_id(&base) {
        base = format!("user-{}", if base.is_empty() { "scheme" } else { &base });
    }
    base
}
