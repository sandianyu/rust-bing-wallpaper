use anyhow::Ok;
use serde::Deserialize;
use std::fs;
use std::fs::File;
use std::path::Path;
use std::{env, path::PathBuf};

pub const DEFAULT_JSON_FILE: &str = "downloaded_page";

#[derive(Debug, Deserialize, serde::Serialize)]
pub struct DownloadedPage {
    pub page: i32,
}

fn get_json_path() -> Result<PathBuf, anyhow::Error> {
    let file_name = DEFAULT_JSON_FILE.to_string() + ".json";

    let mut path = env::current_dir()?;
    path.push("src");
    path.push("bimg");
    path.push(file_name);

    Ok(path)
}

pub fn read_page() -> Result<i32, anyhow::Error> {
    let path = get_json_path().unwrap();

    let json_content = fs::read_to_string(path).unwrap();
    let value: DownloadedPage = serde_json::from_str(&json_content).unwrap();

    let downloaded_page = DownloadedPage { page: value.page };

    Ok(downloaded_page.page)
}

pub fn write_page(page: &i32) -> Result<(), anyhow::Error> {
    let path = get_json_path().unwrap();

    let json_content = DownloadedPage { page: *page };

    let file = File::create(Path::new(&path))?;
    serde_json::to_writer_pretty(file, &json_content)?;

    Ok(())
}
