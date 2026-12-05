use std::path::Path;
use std::{fs, io};

/// 复制统计：新增复制了多少个文件，跳过多少个已存在的文件
#[derive(Debug, Default, Clone, Copy)]
pub struct CopyStats {
    pub copied: usize,
    pub skipped: usize,
}

impl CopyStats {
    fn merge(&mut self, other: CopyStats) {
        self.copied += other.copied;
        self.skipped += other.skipped;
    }
}

/// 递归复制目录。目标目录已存在同名（含后缀）文件时跳过，不覆盖。
pub fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> io::Result<CopyStats> {
    fs::create_dir_all(&dst)?;

    let mut stats = CopyStats::default();

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dst_path = dst.as_ref().join(entry.file_name());

        if ty.is_dir() {
            stats.merge(copy_dir_all(entry.path(), dst_path)?);
        } else {
            if dst_path.is_file() {
                stats.skipped += 1;
                continue;
            }

            fs::copy(entry.path(), dst_path)?;
            stats.copied += 1;
        }
    }

    Ok(stats)
}
