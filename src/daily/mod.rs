use crate::download::download_images;
use crate::sync::existing_image_names;
use crate::utils::url::get_id_from_url;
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
    let downloaded_files = existing_image_names();

    let mut img_links: Vec<String> = Vec::new();

    let mut idx: i32 = 0;
    // 连续请求失败次数，避免网络异常时无限空转（后台静默运行场景必须兜底）
    let mut consecutive_errors: u32 = 0;

    loop {
        let url: String = get_url(idx);

        println!("获取bing壁纸daily url: {}", url);

        match reqwest::get(&url).await {
            Ok(response) => {
                let result: ApiResult = response.json().await.unwrap_or_else(|_e| DEFAULT_VALUE);

                if result.images.is_empty() {
                    println!("daily 接口返回空数据，结束本次抓取");
                    break;
                }

                consecutive_errors = 0;

                let img = &result.images[0];
                let image_link = format!(
                    "https://cn.bing.com{}_UHD.jpg&pid=hp&w=3840&h=2160&rs=1&c=4",
                    img.urlbase.to_string()
                );

                let id = get_id_from_url(&img.urlbase);

                match id {
                    Ok(_id) => {
                        println!("获取bing壁纸daily id: {}", _id);

                        // 实际保存的文件名带 _UHD 后缀，同时兼容旧的 .jpg 命名
                        let uhd_name = format!("{}_UHD.jpg", _id);
                        let jpg_name = format!("{}.jpg", _id);

                        if downloaded_files.contains(&uhd_name) || downloaded_files.contains(&jpg_name)
                        {
                            println!("已存在，停止继续向前获取：{}", uhd_name);
                            break;
                        }

                        if img_links.contains(&image_link) {
                            break;
                        }

                        img_links.push(image_link);
                    }
                    Err(e) => {
                        println!("解析id错误: {}", e);
                    }
                }

                idx = idx + 1;
            }
            Err(e) => {
                consecutive_errors += 1;
                println!("获取bing壁纸daily错误（第 {} 次）: {}", consecutive_errors, e);

                if consecutive_errors >= 5 {
                    println!("连续失败 5 次，结束本次抓取");
                    break;
                }

                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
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
