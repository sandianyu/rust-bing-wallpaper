use crate::utils::{path::absolute_dir_path, read_all_files::read_files_path_dir};
use anyhow::Context;
use image::GenericImageView;
use std::fs;
use std::path::Path;

pub fn is_image_header_valid<P: AsRef<Path>>(path: P) -> Result<bool, String> {
    let file = fs::File::open(path).map_err(|e| format!("打开文件失败: {}", e))?;
    let reader = image::io::Reader::new(std::io::BufReader::new(file));
    let format = reader
        .with_guessed_format()
        .map_err(|e| format!("判断格式失败: {}", e))?;

    Ok(format.format().is_some()) // 能识别格式 = 头部正常
}

/// 判断图片文件是否完整（可正常解析）
/// 参数：图片文件路径
/// 返回：Ok(true) = 完整；Ok(false) = 不完整；Err = 读取/解析错误
fn is_image_complete<P: AsRef<Path>>(path: P) -> Result<bool, String> {
    // 1. 基础文件验证：检查文件是否存在、是否为空
    let path = path.as_ref();
    if !path.exists() {
        return Err(format!("文件不存在: {:?}", path));
    }
    let metadata = fs::metadata(path).map_err(|e| format!("读取文件元数据失败: {}", e))?;
    if metadata.len() == 0 {
        return Ok(false); // 空文件，肯定不完整
    }

    // 2. 图片格式验证：解析图片并读取像素（验证完整性）
    match image::open(path) {
        Ok(img) => {
            // 读取所有像素（触发完整解析，避免仅解析头部误判）
            // 遍历像素：即使图片头部正常，像素数据损坏也会panic，这里捕获
            let _ = img.pixels().count(); // 读取像素总数，无报错则完整
            Ok(true)
        }
        Err(e) => {
            // 解析失败 = 图片损坏/格式错误
            println!("图片解析失败: {}", e);
            Ok(false)
        }
    }
}

pub fn verify_image() {
    let files_path = read_files_path_dir(absolute_dir_path("images", None).unwrap());

    match files_path {
        Ok(files_path) => {
            for path in files_path {
                let path_display = &path.display();

                match is_image_complete(&path) {
                    Ok(complete) => {
                        println!(
                            "{}: {}",
                            path_display,
                            if complete { "完整" } else { "不完整" }
                        )
                    }
                    Err(e) => println!("{}: 验证失败 - {}", path_display, e),
                }
            }
        }
        Err(e) => print!("Read file path error: {}", e),
    }
}

// 删除一些下载失败的图片，目前看来这些图片是少于2k的
// TODO：优化判断图片是否下载失败的逻辑
pub fn delete_imgs_less_than_size(size: u64) {
    let files_path = read_files_path_dir(absolute_dir_path("images", None).unwrap());

    match files_path {
        Ok(files_path) => {
            for path in files_path {
                let file_size: u64 = 1024 * size;
                let metadata = fs::metadata(&path);

                match metadata {
                    Ok(file_metadata) => {
                        let len = file_metadata.len();

                        if len < file_size {
                            println!("删除文件：{}", &path.display());

                            let _ = fs::remove_file(&path)
                                .with_context(|| format!("Remove file error: {}", path.display()));
                        }
                    }
                    Err(e) => {
                        print!("Read file metadata error: {}", e);
                    }
                }
            }
        }
        Err(e) => print!("Read file path error: {}", e),
    }
}
