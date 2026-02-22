use crate::download::download_images;
use crate::utils::{
    path::absolute_dir_path, read_all_files::read_files_in_dir, read_json, to_double_month_number,
    url::get_id_from_url,
};
use anyhow::Result;
use chrono::prelude::*;
use reqwest;
use reqwest::Error as ReqwestError;
use scraper::{Html, Selector};
use thiserror::Error;

// 自定义错误类型，统一处理爬虫中的各种错误
#[derive(Error, Debug)]
pub enum SpiderError {
    #[error("网络请求错误: {0}")]
    RequestError(#[from] ReqwestError),
}

// 生成每月bing的index url
pub fn get_paper_index_url(year: &i32, month: &i32) -> String {
    let default_url = "https://bing.wdbyte.com/";

    let year_str = year.to_string();
    let month_start = to_double_month_number(*month);

    default_url.to_string() + &year_str + "-" + &month_start + ".html"
}

// 爬取每月index页面的所有图片
pub async fn get_all_images_of_index_url(
    year: &i32,
    month: &i32,
) -> Result<Vec<String>, SpiderError> {
    let index_url: String = get_paper_index_url(year, month);
    let response: reqwest::Response = reqwest::get(index_url).await?;

    let mut all_links: Vec<String> = Vec::new();

    // 解析 HTML
    let html: String = response.text().await?;
    let document: Html = Html::parse_document(&html);
    let all_images_a_elements: Selector = Selector::parse(".w3-third > p > a").unwrap();

    for element in document.select(&all_images_a_elements) {
        let href: &str = element.attr("href").unwrap_or("no href");
        all_links.push(href.to_string());
    }

    Ok(all_links)
}

pub async fn get_all_images() -> Result<Vec<String>, SpiderError> {
    let start_year_and_month = read_json::read_start_year_and_month().unwrap();

    let mut year = start_year_and_month.year;
    let mut month = start_year_and_month.month;

    let now = Local::now();
    let now_year = now.year();
    let now_month = now.month();

    let mut img_links: Vec<String> = Vec::new();

    while year <= now_year {
        month = 1;

        if year > now_year {
            break;
        }

        while month <= 12 {
            if year == now_year && month == now_month as i32 {
                break;
            }

            let mut links = get_all_images_of_index_url(&year, &month).await.unwrap();

            img_links.append(&mut links);

            month = month + 1;
        }

        year = year + 1;
    }

    Ok(img_links)
}

// 下载https://bing.wdbyte.com里的壁纸
pub async fn download_wdbyte_images() {
    let downloaded_files = read_files_in_dir(absolute_dir_path("images", None).unwrap()).unwrap();
    let img_links = get_all_images().await.unwrap();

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
}
