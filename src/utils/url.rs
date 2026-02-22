use regex::Regex;
use std::{error::Error, fmt::format};

pub fn get_id_from_url(url: &str) -> Result<String, Box<dyn Error>> {
    let re = Regex::new(r"id=([^&]+)").map_err(|e| format!("正则表达式编译失败：{}", e))?;

    let captures = re
        .captures(url)
        .ok_or(format!("URL 中未找到 id 参数: {}", url))?;

    let id_value = captures
        .get(1)
        .ok_or("匹配到 id 参数，但未提取到具体值（URL 格式异常）")?
        .as_str();

    Ok(id_value.to_string())
}
