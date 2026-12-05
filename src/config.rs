use anyhow::{Context, Result};
use std::fs;
use std::io;
use std::path::PathBuf;

pub const DEFAULT_JSON_FILE: &str = "downloaded_year_and_month";
pub const COPY_DIR_FILE: &str = "copy_dir.txt";

/// 从 copy_dir.txt 读取图片复制目标目录。
/// 忽略空行和以 # 开头的注释行，取第一条有效路径。
pub fn read_copy_dir() -> Result<Option<PathBuf>> {
    let content = match fs::read_to_string(COPY_DIR_FILE) {
        Ok(content) => content,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => {
            return Err(err).with_context(|| format!("读取 {} 失败", COPY_DIR_FILE));
        }
    };

    let raw_path = content
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'));

    Ok(raw_path.map(normalize_copy_path))
}

/// WSL/Linux 下将 `D:\wallpaper` 这类 Windows 路径转换为 `/mnt/d/wallpaper`。
/// Windows 本机运行时保持原样。
fn normalize_copy_path(raw_path: &str) -> PathBuf {
    let is_windows_drive_path = raw_path.as_bytes().get(1) == Some(&b':')
        && matches!(raw_path.as_bytes().first(), Some(c) if c.is_ascii_alphabetic())
        && matches!(raw_path.as_bytes().get(2), Some(b'\\' | b'/'));

    if !cfg!(windows) && is_windows_drive_path {
        let drive = raw_path[..1].to_ascii_lowercase();
        let rest = raw_path[3..].replace('\\', "/");
        return PathBuf::from(format!("/mnt/{}/{}", drive, rest));
    }

    PathBuf::from(raw_path)
}
