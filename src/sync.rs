use crate::{config, utils};
use std::fs;
use std::path::Path;

/// images 目录 + 复制目标目录里已存在的图片文件名（含后缀）。
/// 下载前的去重判断要同时看这两处：images 里的文件复制到目标目录后会被删除，
/// 只看 images 会导致下次运行把已经复制过的图片重新下载一遍。
pub fn existing_image_names() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();

    if let Ok(dir) = utils::path::absolute_dir_path("images", None) {
        if let Ok(list) = utils::read_all_files::read_files_in_dir(&dir) {
            names.extend(list);
        }
    }

    if let Ok(Some(target)) = config::read_copy_dir() {
        if let Ok(list) = utils::read_all_files::read_files_in_dir(&target) {
            names.extend(list);
        }
    }

    names
}

/// 删除 images 中「目标目录已有一份、且大小完全一致」的文件。
/// 只删校验通过的，复制不完整或目标被删掉的会保留，避免误删。
fn remove_copied_sources(source: &Path, target: &Path) -> usize {
    let entries = match fs::read_dir(source) {
        Ok(entries) => entries,
        Err(_) => return 0,
    };

    let mut removed = 0usize;

    for entry in entries.flatten() {
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let dst_path = target.join(entry.file_name());

        let (src_meta, dst_meta) = match (fs::metadata(&path), fs::metadata(&dst_path)) {
            (Ok(src_meta), Ok(dst_meta)) => (src_meta, dst_meta),
            _ => continue,
        };

        if dst_meta.is_file() && dst_meta.len() > 0 && src_meta.len() == dst_meta.len() {
            if fs::remove_file(&path).is_ok() {
                removed += 1;
            }
        }
    }

    removed
}

/// 把 images 目录同步到 copy_dir.txt 配置的目标目录。
/// 目标目录已有同名（含后缀）文件时跳过复制；复制完成后清理 images 中的源文件。
pub fn copy_images_to_configured_dir() {
    let target = match config::read_copy_dir() {
        Ok(Some(target)) => target,
        Ok(None) => {
            println!("未配置图片复制目录，跳过复制");
            return;
        }
        Err(err) => {
            eprintln!("读取图片复制目录配置失败：{:#}", err);
            return;
        }
    };

    let source = match utils::path::absolute_dir_path("images", None) {
        Ok(source) => source,
        Err(err) => {
            eprintln!("获取 images 目录路径失败：{:#}", err);
            return;
        }
    };

    match utils::file::copy_dir_all(&source, &target) {
        Ok(stats) => {
            println!(
                "图片已复制到：{}（新增 {} 张，跳过 {} 张已存在）",
                target.display(),
                stats.copied,
                stats.skipped
            );

            let removed = remove_copied_sources(&source, &target);
            println!("已清理 images 中 {} 张复制完成的图片", removed);
        }
        Err(err) => eprintln!(
            "复制图片失败（{} -> {}）：{}",
            source.display(),
            target.display(),
            err
        ),
    }
}
