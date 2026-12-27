//! Where pictures come from. A key is an app id, a path, or one of these prefixes.
use smooth_core::icon_pack::Pack;
use smooth_platform::image::Pixels;
use smooth_platform::{apps, image, wins};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

/// Pixels of an app icon; depends on how fine the screens are.
pub static SIZE: AtomicI32 = AtomicI32::new(64);

/// Pictures that came with notifications.
pub const FACE: &str = "face:";

/// Pictures to look at closely: only a few of them are kept.
pub const BIG: &str = "big:";

/// Slow; runs on a worker thread. `window` is one of the app's, if it has any.
pub fn load(key: &str, window: Option<isize>) -> Option<Pixels> {
    if let Some(p) = key.strip_prefix("preview:") {
        return apps::preview(p, 256);
    }
    if let Some(p) = key.strip_prefix(BIG) {
        return image::load(p, crate::jobs::BIG).ok().or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix("wall:") {
        return image::load(p, 280).ok();
    }
    if let Some(p) = key.strip_prefix(FACE) {
        return image::load(p, 128).ok();
    }
    if key.starts_with("tray:") || key.is_empty() {
        return None;
    }
    let ext = std::path::Path::new(key).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // An icon chosen by the user.
    if std::path::Path::new(key).is_absolute() && ["png", "jpg", "jpeg", "ico", "webp", "bmp"].contains(&ext.as_str()) {
        return image::load(key, 96).ok();
    }
    // Without an icon in the program Windows would only give a blank one.
    let own = window.filter(|_| ext == "exe" && !apps::has_icon(key)).and_then(wins::icon);
    own.or_else(|| apps::icon(key, SIZE.load(Relaxed))).or_else(|| apps::sender_icon(key))
}

/// Tên các gói biểu tượng đã cài trong thư mục dữ liệu.
pub fn pack_names() -> Vec<String> {
    let dir = smooth_platform::util::data_dir().join("icon-packs");
    let mut names: Vec<_> = std::fs::read_dir(dir)
        .ok()
        .into_iter()
        .flat_map(|entries| entries.filter_map(Result::ok))
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()) && entry.path().join("pack.toml").is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| smooth_core::icon_pack::relative_path(name).is_some_and(|p| p.components().count() == 1))
        .collect();
    names.sort_unstable();
    names
}

/// Đọc và kiểm tra một gói. Đường dẫn được đổi sang tên tuyệt đối chuẩn một lần, ngoài lúc vẽ giao diện.
pub fn load_pack(name: &str) -> Option<Pack> {
    let relative = smooth_core::icon_pack::relative_path(name).filter(|p| p.components().count() == 1)?;
    let root = smooth_platform::util::data_dir().join("icon-packs").join(relative).canonicalize().ok()?;
    let manifest = std::fs::read_to_string(root.join("pack.toml")).ok()?;
    let mut pack = Pack::parse(&manifest)?;
    for map in [&mut pack.icons, &mut pack.icons_light, &mut pack.icons_dark] {
        let mut safe = BTreeMap::new();
        for (key, path) in std::mem::take(map) {
            let Some(relative) = smooth_core::icon_pack::relative_path(&path) else { continue };
            let Ok(file) = root.join(relative).canonicalize() else { continue };
            if file.starts_with(&root) && file.is_file() {
                safe.insert(key, file.to_string_lossy().into_owned());
            }
        }
        *map = safe;
    }
    Some(pack)
}

/// Sao chép ảnh đã chọn vào thư mục dữ liệu Smooth bằng thao tác ghi nguyên tử.
pub fn copy_selected(key: &str, source: &str) -> Option<String> {
    copy_selected_to(&smooth_platform::util::data_dir().join("icons"), key, source)
}

fn copy_selected_to(dir: &Path, key: &str, source: &str) -> Option<String> {
    use std::hash::{Hash, Hasher};
    let ext = Path::new(source).extension()?.to_str()?.to_ascii_lowercase();
    if !["png", "jpg", "jpeg", "ico", "webp", "bmp"].contains(&ext.as_str()) {
        return None;
    }
    let bytes = std::fs::read(source).ok()?;
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut hash);
    let path = dir.join(format!("{:016x}.{ext}", hash.finish()));
    if Path::new(source) == path {
        return Some(path.to_string_lossy().into_owned());
    }
    smooth_core::store::write_atomic(&path, &bytes).ok()?;
    Some(path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_icons_survive_removing_the_original_file() {
        let dir = std::env::temp_dir().join(format!("smooth-icon-copy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("source.png");
        let stored = dir.join("icons");
        std::fs::write(&original, b"image bytes").unwrap();
        let saved = copy_selected_to(&stored, "app-id", original.to_str().unwrap()).unwrap();
        std::fs::remove_file(original).unwrap();
        assert_eq!(std::fs::read(saved).unwrap(), b"image bytes");
        let _ = std::fs::remove_dir_all(dir);
    }
}
