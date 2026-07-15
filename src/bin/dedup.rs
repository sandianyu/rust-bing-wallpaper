use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn main() {
    dedup_dir(Path::new("images"));
    dedup_dir(Path::new("E:/wallpaper"));
}

fn dedup_dir(dir: &Path) {
    if !dir.exists() {
        println!("目录不存在，跳过: {}", dir.display());
        return;
    }

    let mut pairs: HashMap<String, (Option<String>, Option<String>)> = HashMap::new();

    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            println!("读取目录失败 [{}]: {}", dir.display(), e);
            return;
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let filename = path.file_name().unwrap().to_string_lossy().to_string();
        let upper = filename.to_uppercase();

        let result = if let Some(pos) = upper.find("_EN-US") {
            extract_base(&filename, pos, "_EN-US").map(|b| (b, "EN"))
        } else if let Some(pos) = upper.find("_ZH-CN") {
            extract_base(&filename, pos, "_ZH-CN").map(|b| (b, "ZH"))
        } else {
            None
        };

        let Some((base, tag)) = result else {
            continue;
        };

        let entry = pairs.entry(base).or_insert((None, None));
        if tag == "EN" {
            entry.0 = Some(filename);
        } else {
            entry.1 = Some(filename);
        }
    }

    let mut count = 0;
    for (_base, (en, zh)) in &pairs {
        if let (Some(en_name), Some(zh_name)) = (en, zh) {
            count += 1;
            let en_path = dir.join(en_name);
            match fs::remove_file(&en_path) {
                Ok(()) => println!(
                    "[{}] 已删除 [EN] {}，保留 [ZH] {}",
                    dir.display(),
                    en_name,
                    zh_name
                ),
                Err(e) => println!("[{}] 删除失败 [EN] {}: {}", dir.display(), en_name, e),
            }
        }
    }

    if count == 0 {
        println!("[{}] 未发现重复的 EN/ZH 图片对。", dir.display());
    } else {
        println!("[{}] 共删除 {} 组重复图片。\n", dir.display(), count);
    }
}

/// 从文件名中移除 `_EN-USxxxxx` / `_ZH-CNxxxxx` 语言段，返回 base_name
fn extract_base(filename: &str, pos: usize, tag: &str) -> Option<String> {
    let prefix = &filename[..pos];
    let after_tag = pos + tag.len();
    let rest = &filename[after_tag..];
    if let Some(next_underscore) = rest.find('_') {
        let suffix = &rest[next_underscore..];
        Some(prefix.to_string() + suffix)
    } else {
        Some(prefix.to_string())
    }
}
