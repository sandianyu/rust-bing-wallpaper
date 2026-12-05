use rust_bing_wallpaper::{bimg, daily, sync, verify_image};
use std::fs;
use std::io;
use std::path::Path;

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

    sync::copy_images_to_configured_dir();

    ()
}
