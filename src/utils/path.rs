use std::{env, path::PathBuf};

pub fn absolute_dir_path(
    dir_path: &str,
    filename: Option<&str>,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mut path = env::current_dir()?;
    path.push(dir_path);

    match filename {
        Some(s) => {
            path.push(s);
            Ok(path)
        }
        None => Ok(path),
    }
}
