use crate::config::DEFAULT_JSON_FILE;
use crate::utils::path::absolute_dir_path;
use serde::Deserialize;
use std::error::Error;
use std::fs;

#[derive(Debug, Deserialize)]
pub struct DownloadedYearAndMonth {
    pub year: i32,
    pub month: i32,
}

pub fn read_start_year_and_month() -> Result<DownloadedYearAndMonth, Box<dyn Error>> {
    let file_name = DEFAULT_JSON_FILE.to_string() + ".json";
    let path = absolute_dir_path("src", Some(file_name.as_str())).unwrap();

    let json_content = fs::read_to_string(path).unwrap();
    let value: DownloadedYearAndMonth = serde_json::from_str(&json_content).unwrap();

    let start_year_and_month = DownloadedYearAndMonth {
        year: value.year,
        month: value.month,
    };

    Ok(start_year_and_month)
}
