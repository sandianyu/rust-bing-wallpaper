use std::path::Path;
use std::{fs, io};

pub fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            let dst_file = dst.as_ref().join(entry.file_name());
            if dst_file.exists() {
                continue;
            }
            fs::copy(entry.path(), &dst_file)?;
            println!("已复制: {}", dst_file.display());
        }
    }
    Ok(())
}

pub fn create_images_folder() -> io::Result<()> {
    fs::create_dir_all(Path::new("images"))?;
    Ok(())
}

pub fn copy_image_to_external() -> Result<(), anyhow::Error> {
    let root_dir = std::env::current_dir()?;
    let source = root_dir.join("images");
    let dist_path = Path::new("E:/wallpaper");
    copy_dir_all(source, dist_path)?;
    Ok(())
}
