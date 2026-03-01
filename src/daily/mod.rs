use crate::download::download_images;
use crate::utils::{
    path::absolute_dir_path, read_all_files::read_files_in_dir, url::get_id_from_url,
};
use reqwest;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ImageElement {
    startdate: String,
    fullstartdate: String,
    enddate: String,
    url: String,
    urlbase: String,
    copyright: String,
    copyrightlink: String,
    title: String,
    quiz: String,
    wp: bool,
    hsh: String,
    drk: i32,
    top: i32,
    bot: i32,
    hs: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ApiResult {
    images: Vec<ImageElement>,
}

const DEFAULT_VALUE: ApiResult = ApiResult { images: Vec::new() };

fn get_url(idx: i32) -> String {
    format!(
        "https://www.bing.com/HPImageArchive.aspx?format=js&idx={}&n=1&mkt=en-US",
        idx
    )
    .to_string()
}

// 下载必应壁纸每日更新的，向前获取1000条，遇到已经下载的就停止
pub async fn download_daily() {
    let downloaded_files = read_files_in_dir(absolute_dir_path("images", None).unwrap()).unwrap();

    let mut img_links: Vec<String> = Vec::new();

    let mut idx: i32 = 0;

    loop {
        let url: String = get_url(idx);

        println!("获取bing壁纸daily url: {}", url);

        match reqwest::get(&url).await {
            Ok(response) => {
                let result: ApiResult = response.json().await.unwrap_or_else(|_e| DEFAULT_VALUE);
                let img = &result.images[0];
                let image_link = format!(
                    "https://cn.bing.com{}_UHD.jpg&pid=hp&w=3840&h=2160&rs=1&c=4",
                    img.urlbase.to_string()
                );

                let id = get_id_from_url(&img.urlbase);

                match id {
                    Ok(_id) => {
                        println!("获取bing壁纸daily id: {}", _id);

                        if img_links.contains(&image_link) {
                            break;
                        }

                        img_links.push(image_link);

                        let format_id = &format!("{}.jpg", _id);

                        if downloaded_files.contains(format_id) {
                            break;
                        }
                    }
                    Err(e) => {
                        println!("解析id错误: {}", e);
                    }
                }

                idx = idx + 1;
            }
            Err(e) => {
                println!("获取bing壁纸daily错误: {}", e);
            }
        }
    }

    let mut un_downloaded_links = Vec::new();

    for link in img_links {
        let img_id = get_id_from_url(&link).unwrap_or_default();

        if img_id.is_empty() {
            continue;
        }

        if downloaded_files.contains(&img_id) {
            continue;
        } else {
            un_downloaded_links.push(link);
        }
    }

    download_images(un_downloaded_links).await.unwrap();

    ()
}
