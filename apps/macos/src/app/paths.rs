//! 数据文件位置：只读数据在 `.app/Contents/Resources/`，用户数据在 `~/Library/Application Support/Qingmo/`。

use std::io::Write;
use std::path::PathBuf;

use objc2_foundation::NSBundle;

use crate::error::HostError;

/// 主 bundle 的 Resources 目录。
pub fn resources_dir() -> Result<PathBuf, HostError> {
    NSBundle::mainBundle()
        .resourcePath()
        .map(|p| PathBuf::from(p.to_string()))
        .ok_or(HostError::NoResources)
}

/// 首次启动导入随包的交互设置与主题；create_new 保证不覆盖用户后来的修改。
pub fn seed_personalization() -> Result<(), HostError> {
    let Some(user) = user_data_dir() else {
        return Ok(());
    };
    let bundled = resources_dir()?.join("personalization");
    for (source, destination) in [
        ("config.toml", "config.toml"),
        ("themes/qingmo/theme.json", "themes/qingmo/theme.json"),
        (
            "themes/qingmo/images/ink-landscape.svg",
            "themes/qingmo/images/ink-landscape.svg",
        ),
    ] {
        let destination = user.join(destination);
        if destination.exists() {
            continue;
        }
        let bytes = std::fs::read(bundled.join(source))?;
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&destination)
        {
            Ok(mut file) => file.write_all(&bytes)?,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

/// 某个资源文件的完整路径，不存在时报错而不是等到读取时才炸。
pub fn resource(name: &str) -> Result<PathBuf, HostError> {
    let path = resources_dir()?.join(name);
    if path.is_file() {
        Ok(path)
    } else {
        Err(HostError::MissingResource(path))
    }
}

/// 随包的领域词库目录：`.app/Contents/Resources/dicts/`；包里没有就是 `None`。
pub fn bundled_dicts_dir() -> Option<PathBuf> {
    let dir = resources_dir().ok()?.join("dicts");
    dir.is_dir().then_some(dir)
}

/// 配置文件：`~/Library/Application Support/Qingmo/config.toml`。
pub fn config_file() -> Option<PathBuf> {
    user_data_dir().map(|dir| dir.join("config.toml"))
}

/// 用户数据目录，不存在则创建。
pub fn user_data_dir() -> Option<PathBuf> {
    // 独立设置检查可使用绝对路径的临时目录，不读写正在运行的输入法学习数据。
    let dir = std::env::var_os("QINGMO_SETTINGS_QA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            Some(
                PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support/Qingmo"),
            )
        })?;
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// 用户主题目录：`~/Library/Application Support/Qingmo/themes/`，一个主题一个子目录（`<id>/theme.json`），不存在则创建。
pub fn themes_dir() -> Option<PathBuf> {
    let dir = user_data_dir()?.join("themes");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// 附加词库目录：`~/Library/Application Support/Qingmo/dicts/`，不存在则创建。
pub fn dicts_dir() -> Option<PathBuf> {
    let dir = user_data_dir()?.join("dicts");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// 含章·知微（`.qjm` 单文件，或开发时的三件套目录）：
/// 用户目录 `models/hanzhang-zhiwei/` 优先，兼容旧 `model/`；否则用包里的同名目录。
pub fn model_path() -> Option<PathBuf> {
    let user = user_data_dir()?;
    for dir in ["models/hanzhang-zhiwei", "model"] {
        if let Some(found) = qingjian_neural::find_model(&user.join(dir)) {
            return Some(found);
        }
    }
    qingjian_neural::find_model(&resources_dir().ok()?.join("models/hanzhang-zhiwei"))
}

/// 含章·通变（P2C，带噪拼音 → 汉字）：用户新目录优先，兼容旧 `model-p2c/`。
pub fn p2c_model_path() -> Option<PathBuf> {
    let user = user_data_dir()?;
    for dir in ["models/hanzhang-tongbian", "model-p2c"] {
        if let Some(found) = qingjian_neural::find_model(&user.join(dir)) {
            return Some(found);
        }
    }
    qingjian_neural::find_model(&resources_dir().ok()?.join("models/hanzhang-tongbian"))
}

/// 候选补充资源独立存放，避免被旧主语言模型自动发现。
pub fn candidate_search_path() -> Option<PathBuf> {
    qingjian_lm::find_candidate_search(
        user_data_dir().as_deref(),
        &resources_dir().ok()?.join("models"),
    )
}
