use crate::config::DEFAULT_JSON_FILE;
use crate::utils::path::absolute_dir_path;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs;
use std::fs::File;
use std::path::Path;

#[derive(Debug, Deserialize, serde::Serialize)]
pub struct DownloadedYearAndMonth {
    pub year: i32,
    pub month: i32,
}

pub fn read_start_year_and_month() -> Result<DownloadedYearAndMonth> {
    let file_name = DEFAULT_JSON_FILE.to_string() + ".json";
    let path = absolute_dir_path("src", Some(file_name.as_str()))
        .with_context(|| format!("Read year and month error"))?;

    let json_content = fs::read_to_string(path)?;
    let value: DownloadedYearAndMonth = serde_json::from_str(&json_content).unwrap();

    let start_year_and_month = DownloadedYearAndMonth {
        year: value.year,
        month: value.month,
    };

    Ok(start_year_and_month)
}

pub fn write_start_year_and_month(year: &i32, month: &i32) -> Result<()> {
    let file_name = DEFAULT_JSON_FILE.to_string() + ".json";
    let path = absolute_dir_path("src", Some(file_name.as_str()))?;

    let year_and_month = DownloadedYearAndMonth {
        year: *year,
        month: *month,
    };

    let file = File::create(Path::new(&path))?;

    let _ = serde_json::to_writer_pretty(&file, &year_and_month)
        .with_context(|| format!("write json file error"));

    Ok(())
}
