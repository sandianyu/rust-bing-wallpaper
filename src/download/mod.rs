use crate::utils::path;
use crate::utils::url::get_id_from_url;
use anyhow::{Context, Result};
use reqwest;
use reqwest::Client;
use std::fs::File;
use std::io::Write;

pub async fn download_image(client: Client, url: &str, filename: &str) -> () {
    let client_response = client.get(url).send().await;

    match client_response {
        Ok(client_response) => match client_response.bytes().await {
            Ok(response_bytes) => {
                let save_path = path::absolute_dir_path("images", Some(filename)).unwrap();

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

    let mut tasks = Vec::new();

    for url in urls {
        let client_clone = client.clone();
        let img_id = get_id_from_url(&url).unwrap();

        let task: tokio::task::JoinHandle<()> = tokio::task::spawn(async move {
            download_image(client_clone, &url.to_string(), &img_id).await
        });

        tasks.push(task);
    }

    for task in tasks {
        task.await.unwrap()
    }

    Ok(())
}
