// 仅下载 Bing 每日壁纸（daily）的静默版程序。
//
// 用法：
//   - 双击运行：下载结束后窗口立即关闭（Windows 下为 GUI 子系统，无控制台）
//   - 由计划任务定时调用：全程无窗口，日志写入 exe 同级的 logs 目录
//
// 工作目录固定为 exe 所在目录：images 存放图片，logs 存放日志，
// 若同级目录存在 copy_dir.txt，则下载完成后把新增图片复制到该目录。
#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_bing_wallpaper::{daily, sync, verify_image};
use std::fs;
use std::path::{Path, PathBuf};

/// 把标准输出/标准错误重定向到日志文件。
/// 后台静默运行时没有控制台，println! 会写到无效句柄，这里先接管输出。
#[cfg(windows)]
fn redirect_output_to_log(log_dir: &Path) {
    use std::os::windows::io::AsRawHandle;

    unsafe extern "system" {
        fn SetStdHandle(n_std_handle: u32, h_handle: *mut core::ffi::c_void) -> i32;
    }

    // STD_OUTPUT_HANDLE(-11) / STD_ERROR_HANDLE(-12)
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const STD_ERROR_HANDLE: u32 = -12i32 as u32;

    let _ = fs::create_dir_all(log_dir);

    let log_name = format!(
        "daily-{}.log",
        chrono::Local::now().format("%Y-%m-%d")
    );
    let log_path = log_dir.join(log_name);

    match fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
    {
        Ok(file) => {
            let handle = file.as_raw_handle();
            unsafe {
                SetStdHandle(STD_OUTPUT_HANDLE, handle as *mut core::ffi::c_void);
                SetStdHandle(STD_ERROR_HANDLE, handle as *mut core::ffi::c_void);
            }
            // 句柄被标准输出接管，不能让 file 提前关闭
            std::mem::forget(file);
        }
        Err(err) => {
            // 打不开日志也不影响下载，交给上层继续跑
            eprintln!("打开日志文件失败（{}）：{}", log_path.display(), err);
        }
    }
}

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

#[tokio::main]
async fn main() {
    let dir = exe_dir();

    #[cfg(windows)]
    redirect_output_to_log(&dir.join("logs"));

    // images / copy_dir.txt 都相对于 exe 所在目录
    if std::env::current_dir().ok().as_deref() != Some(dir.as_path()) {
        let _ = std::env::set_current_dir(&dir);
    }

    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    println!();
    println!("========== {} 开始 ==========", now);
    println!("工作目录：{}", dir.display());

    if let Err(err) = fs::create_dir_all("images") {
        eprintln!("创建 images 目录失败：{}", err);
        return;
    }

    daily::download_daily().await;
    verify_image::delete_imgs_less_than_size(100);
    sync::copy_images_to_configured_dir();

    println!(
        "========== {} 结束 ==========",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
    );
}
