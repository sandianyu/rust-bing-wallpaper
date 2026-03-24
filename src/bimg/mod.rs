use crate::download::download_images;
use crate::utils::{
    path::absolute_dir_path, read_all_files::read_files_in_dir, url::get_id_from_url,
};
use anyhow::Result;
use reqwest;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Content {
    copyright: String,
    copyrightlink: String,
    created_time: String,
    datetime: String,
    hsh: String,
    id: i32,
    title: String,
    url: String,
}

#[derive(Debug, Deserialize)]
pub struct ApiResult {
    data: Vec<Content>,
    msg: String,
    code: i32,
    total: usize,
}

#[derive(Debug, Deserialize)]
pub struct ImageResult {
    links: Vec<String>,
    page: i32,
}

const DEFAULT_VALUE: ApiResult = ApiResult {
    data: Vec::new(),
    msg: String::new(),
    code: 200,
    total: 0,
};

pub fn get_url(page: &i32, limit: &i32) -> String {
    let url = format!(
        "https://api.bimg.cc/all?page={}&limit={}&order=desc&uhd=true",
        page, limit
    );

    url
}

pub async fn get_all_images() -> Result<ImageResult> {
    let mut page = 1;
    let limit = 100;
    let mut img_links: Vec<String> = Vec::new();

    loop {
        let url: String = get_url(&page, &limit);

        println!("读取第 {} 页", page);

        match reqwest::get(&url).await {
            Ok(response) => {
                let result: ApiResult = response.json().await.unwrap_or_else(|_e| DEFAULT_VALUE);

                img_links.append(
                    &mut result
                        .data
                        .iter()
                        .map(|element| element.url.to_string())
                        .collect(),
                );

                if result.data.len() < limit as usize {
                    break;
                }

                page = page + 1;
            }
            Err(e) => {
                println!("读取第 {} 页错误：{}", page, e);
            }
        }
    }

    let result: ImageResult = ImageResult {
        links: img_links,
        page: page,
    };

    Ok(result)
}

// 下载壁纸: https://www.bimg.cc
pub async fn download_bimg() {
    let downloaded_files = read_files_in_dir(absolute_dir_path("images", None).unwrap()).unwrap();
    let img_result = get_all_images().await.unwrap();

    let mut un_downloaded_links = Vec::new();

    let img_links = img_result.links;

    for link in img_links {
        let replaced_link = link.replace("https://bing.com", "https://cn.bing.com");

        let img_id = get_id_from_url(&replaced_link).unwrap_or_default();

        if img_id.is_empty() {
            continue;
        }

        if downloaded_files.contains(&img_id) {
            continue;
        } else {
            un_downloaded_links.push(replaced_link);
        }
    }

    download_images(un_downloaded_links).await.unwrap();

    ()
}
