#[path = "../config.rs"]
mod config;
#[path = "../download/mod.rs"]
mod download;
#[path = "../utils/mod.rs"]
mod utils;
#[path = "../verify_image/mod.rs"]
mod verify_image;
#[path = "../wdbyte/mod.rs"]
mod wdbyte;

#[tokio::main]
async fn main() {
    let _ = utils::file::create_images_folder();

    wdbyte::download_byte_images().await;
    verify_image::delete_imgs_less_than_size(100);

    let _ = utils::file::copy_image_to_external();
}
