use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

/// 提取文件名（含扩展名），None 时返回默认值
pub fn get_file_name(path: &Path) -> Option<String> {
    path.file_name()
        .map(OsStr::to_string_lossy)
        .map(|s| s.into_owned())
}

/// 读取指定目录下的所有文件（仅当前目录，不递归子文件夹）
pub fn read_files_in_dir<P: AsRef<Path>>(dir_path: P) -> Result<Vec<String>, std::io::Error> {
    let mut files_name = Vec::new();

    // 遍历目录中的所有条目
    for entry in fs::read_dir(dir_path)? {
        let entry = entry?; // 处理迭代器中的错误
        let path = entry.path();

        // 只保留文件（排除文件夹、符号链接等）
        if path.is_file() {
            let file_name = get_file_name(&path);

            match file_name {
                Some(file_name) => files_name.push(file_name),
                None => (),
            }
        }
    }

    Ok(files_name)
}

/// 读取指定目录下的所有文件（仅当前目录，不递归子文件夹）
pub fn read_files_path_dir<P: AsRef<Path>>(dir_path: P) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut files_path = Vec::new();

    // 遍历目录中的所有条目
    for entry in fs::read_dir(dir_path)? {
        let entry = entry?; // 处理迭代器中的错误
        let path = entry.path();

        // 只保留文件（排除文件夹、符号链接等）
        if path.is_file() {
            let file_path = path;

            files_path.push(file_path);
        }
    }

    Ok(files_path)
}
