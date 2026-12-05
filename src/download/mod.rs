use crate::config;
use crate::utils::path;
use crate::utils::url::get_id_from_url;
use anyhow::{Context, Result};
use reqwest;
use reqwest::Client;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

/// 文件存在且非空才算“已经下过”，0 字节的残留文件会被重新下载
fn exists_with_content(path: &Path) -> bool {
    match std::fs::metadata(path) {
        Ok(metadata) => metadata.is_file() && metadata.len() > 0,
        Err(_) => false,
    }
}

pub async fn download_image(
    client: Client,
    url: &str,
    filename: &str,
    copy_dir: Option<PathBuf>,
) -> () {
    let save_path = match path::absolute_dir_path("images", Some(filename)) {
        Ok(save_path) => save_path,
        Err(err) => {
            eprintln!("生成保存路径失败（{}）：{:#}", filename, err);
            return;
        }
    };

    // images 里已有同名文件（含后缀）就不再请求下载
    if exists_with_content(&save_path) {
        println!("已存在，跳过下载：{}", filename);
        return;
    }

    // 复制目录里已有同名文件也算下过：源文件可能已在上次复制后被清理
    if let Some(dir) = &copy_dir {
        if exists_with_content(&dir.join(filename)) {
            println!("复制目录中已存在，跳过下载：{}", filename);
            return;
        }
    }

    let client_response = client.get(url).send().await;

    match client_response {
        Ok(client_response) => match client_response.bytes().await {
            Ok(response_bytes) => {
                if let Some(parent) = save_path.parent() {
                    let _ = tokio::fs::create_dir_all(parent)
                        .await
                        .with_context(|| format!("创建目录失败：{}", parent.display()));
                }

                let file = File::create(&save_path)
                    .with_context(|| format!("创建文件失败：{}", save_path.display()));

                match file {
                    Ok(mut file) => {
                        let _ = file
                            .write_all(&response_bytes)
                            .with_context(|| format!("写入文件字节失败：{}", save_path.display()));
                    }
                    Err(_e) => {
                        println!("写入文件字节失败：{}", filename);
                    }
                }

                println!("下载成功：{}", filename);
            }
            Err(_e) => {
                print!("{}", format!("获取图片失败：{}", &url))
            }
        },
        Err(_e) => {
            print!("{}", format!("获取图片失败：{}", &url))
        }
    }
}

pub async fn download_images(urls: Vec<String>) -> Result<()> {
    let client = Client::new();
    // 只读一次配置，避免每张图都去读 copy_dir.txt
    let copy_dir = config::read_copy_dir().ok().flatten();

    let mut tasks = Vec::new();

    for url in urls {
        let client_clone = client.clone();
        let copy_dir_clone = copy_dir.clone();
        let img_id = get_id_from_url(&url).unwrap();

        let task: tokio::task::JoinHandle<()> = tokio::task::spawn(async move {
            download_image(client_clone, &url.to_string(), &img_id, copy_dir_clone).await
        });

        tasks.push(task);
    }

    for task in tasks {
        task.await.unwrap()
    }

    Ok(())
}
