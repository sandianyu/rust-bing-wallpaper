pub mod read_all_files;
pub mod read_json;

pub fn to_double_month_number(month: i32) -> String {
    if month < 10 {
        format!("{}{}", "0", month.to_string())
    } else {
        month.to_string()
    }
}

pub mod file;
pub mod path;
pub mod url;
