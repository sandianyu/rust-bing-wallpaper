mod bimg;
mod config;
mod daily;
mod download;
mod utils;
mod verify_image;
mod wdbyte;

#[tokio::main]
async fn main() {
    println!("rust-bing-wallpaper - Available tasks:");
    println!("  cargo run --bin bimg_task   - Download Bing images");
    println!("  cargo run --bin wdbyte_task - Download Wdbyte images");
    println!("  cargo run --bin daily_task  - Download daily images");
}
