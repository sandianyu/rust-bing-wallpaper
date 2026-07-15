#[path = "../bimg/mod.rs"]
mod bimg;
#[path = "../config.rs"]
mod config;
#[path = "../download/mod.rs"]
mod download;
#[path = "../utils/mod.rs"]
mod utils;
#[path = "../verify_image/mod.rs"]
mod verify_image;

#[tokio::main]
async fn main() {
    let _ = utils::file::create_images_folder();

    bimg::download_bimg().await;
    verify_image::delete_imgs_less_than_size(100);

    let _ = utils::file::copy_image_to_external();
}
