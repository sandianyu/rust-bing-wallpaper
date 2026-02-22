mod bimg;
mod config;
mod download;
mod utils;
mod wdbyte;

use std::env;
use std::path::Path;
use utils::file::copy_dir_all;

fn copy_image_to_external() -> Result<(), anyhow::Error> {
    let root_dir = env::current_dir()?;
    let source = root_dir.join("images");

    print!("source dest_dir: {}", source.display());
    let dist_path = Path::new("D:/wallpaper");

    copy_dir_all(source, dist_path).unwrap();

    Ok(())
}

#[tokio::main]
async fn main() {
    tokio::spawn(async {
        bimg::download_bimg().await;
        wdbyte::download_wdbyte_images().await;
    })
    .await
    .unwrap_or_else(|e| {
        println!("错误：{},", e);
    });

    copy_image_to_external().unwrap();

    ()
}
