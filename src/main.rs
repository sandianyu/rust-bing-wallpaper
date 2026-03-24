mod bimg;
mod config;
mod daily;
mod download;
mod utils;
mod verify_image;
mod wdbyte;

use std::env;
use std::fs;
use std::io;
use std::path::Path;
use utils::file::copy_dir_all;

fn copy_image_to_external() -> Result<(), anyhow::Error> {
    let root_dir = env::current_dir()?;
    let source = root_dir.join("images");

    print!("source dest_dir: {}", source.display());
    let dist_path = Path::new("E:/wallpaper");

    copy_dir_all(source, dist_path).unwrap();

    Ok(())
}

fn create_images_folder() -> io::Result<()> {
    let path: &Path = Path::new("images");

    fs::create_dir_all(&path)?;

    Ok(())
}

#[tokio::main]
async fn main() {
    let _ = create_images_folder();

    let bimg_task = tokio::spawn(async {
        bimg::download_bimg().await;
        verify_image::delete_imgs_less_than_size(100);
    });

    // let wdbyte_task = tokio::spawn(async {
    //     wdbyte::download_byte_images().await;
    //     verify_image::delete_imgs_less_than_size(100);
    // });

    let daily_task = tokio::spawn(async {
        daily::download_daily().await;
        verify_image::delete_imgs_less_than_size(100);
    });

    // let _ = tokio::join!(bimg_task, wdbyte_task, daily_task);
    let _ = tokio::join!(bimg_task, daily_task);

    let _ = copy_image_to_external();

    ()
}
