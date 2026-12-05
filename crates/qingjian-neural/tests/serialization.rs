//! ZIP 9 兼容回归：NPZ 名称解码、合法张量往返与损坏文件的错误传播。

use std::path::PathBuf;

use candle_core::npy::NpzTensors;
use candle_core::{Device, Error, Result, Tensor};

struct TemporaryFile(PathBuf);

impl TemporaryFile {
    fn new(name: &str) -> Self {
        Self(std::env::temp_dir().join(format!(
            "qingmo-serialization-{name}-{}",
            std::process::id()
        )))
    }
}

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn write_tensor(file: &TemporaryFile, name: &str) -> Result<()> {
    let tensor = Tensor::new(&[2u32, 4, 6], &Device::Cpu)?;
    Tensor::write_npz(&[(name, &tensor)], &file.0)
}

fn assert_tensor(file: &TemporaryFile, name: &str) -> Result<()> {
    let loaded = Tensor::read_npz(&file.0)?;
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].0, name);
    assert_eq!(loaded[0].1.to_vec1::<u32>()?, vec![2, 4, 6]);

    let lazy = NpzTensors::new(&file.0)?;
    assert_eq!(
        lazy.names()
            .iter()
            .map(|name| name.as_str())
            .collect::<Vec<_>>(),
        vec![name]
    );
    let tensor = lazy.get(name)?.expect("tensor must remain indexed by name");
    assert_eq!(tensor.to_vec1::<u32>()?, vec![2, 4, 6]);
    Ok(())
}

#[test]
fn npz_preserves_ascii_and_utf8_names() -> Result<()> {
    let file = TemporaryFile::new("utf8");
    for name in ["weights", "données", "权重"] {
        write_tensor(&file, name)?;
        assert_tensor(&file, name)?;
    }
    Ok(())
}

#[test]
fn npz_decodes_cp437_names() -> Result<()> {
    let file = TemporaryFile::new("cp437");
    write_tensor(&file, "a")?;
    let mut bytes = std::fs::read(&file.0)?;
    // 同时改本地文件头与中央目录；CP437 的 0x82 对应 é。
    let positions: Vec<_> = bytes
        .windows(5)
        .enumerate()
        .filter_map(|(index, bytes)| (bytes == b"a.npy").then_some(index))
        .collect();
    assert_eq!(positions.len(), 2);
    for index in positions {
        bytes[index] = 0x82;
    }
    std::fs::write(&file.0, bytes)?;
    assert_tensor(&file, "é")
}

#[test]
fn invalid_npz_preserves_zip_errors() -> Result<()> {
    let file = TemporaryFile::new("invalid-npz");
    std::fs::write(&file.0, b"not a zip archive")?;
    assert!(matches!(Tensor::read_npz(&file.0), Err(Error::Zip(_))));
    assert!(matches!(NpzTensors::new(&file.0), Err(Error::Zip(_))));
    Ok(())
}

#[test]
fn invalid_pth_preserves_zip_errors() -> Result<()> {
    let file = TemporaryFile::new("invalid-pth");
    std::fs::write(&file.0, b"not a zip archive")?;
    assert!(matches!(
        candle_core::pickle::read_pth_tensor_info(&file.0, false, None),
        Err(Error::Zip(_))
    ));
    Ok(())
}
