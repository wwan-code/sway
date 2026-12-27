//! Tra cứu manifest gói biểu tượng và kiểm tra đường dẫn, không phụ thuộc Windows.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pack {
    pub version: u8,
    pub icons: BTreeMap<String, String>,
    pub icons_light: BTreeMap<String, String>,
    pub icons_dark: BTreeMap<String, String>,
}
impl Pack {
    pub fn parse(text: &str) -> Option<Self> {
        toml::from_str(text).ok().filter(|pack: &Self| pack.version == 1)
    }
}

/// Ưu tiên ánh xạ theo app id rồi tên exe; biến thể giao diện được ưu tiên hơn ánh xạ chung.
pub fn resolve<'a>(pack: &'a Pack, app: &str, exe: &str, dark: bool) -> Option<&'a str> {
    let theme = if dark { &pack.icons_dark } else { &pack.icons_light };
    let base = exe.rsplit(['\\', '/']).next().unwrap_or(exe);
    fn find<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
        map.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)).map(|(_, path)| path.as_str())
    }
    find(theme, app).or_else(|| find(theme, base)).or_else(|| find(&pack.icons, app)).or_else(|| find(&pack.icons, base))
}

/// Chỉ nhận đường dẫn tương đối với các thành phần thông thường. Bên gọi còn kiểm tra đường dẫn chuẩn trước khi đọc.
pub fn relative_path(path: &str) -> Option<PathBuf> {
    let path = Path::new(path);
    if path.as_os_str().is_empty() || path.is_absolute() {
        return None;
    }
    let mut clean = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => clean.push(part),
            _ => return None,
        }
    }
    Some(clean)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
        entries.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
    }

    #[test]
    fn theme_mapping_precedes_generic_mapping_and_matches_app_or_exe() {
        let pack = Pack {
            version: 1,
            icons: map(&[("Browser", "browser.png"), ("editor.exe", "editor.png")]),
            icons_light: map(&[("Browser", "browser-light.png")]),
            icons_dark: map(&[("Browser", "browser-dark.png")]),
        };
        assert_eq!(resolve(&pack, "Browser", r"C:\Apps\browser.exe", true), Some("browser-dark.png"));
        assert_eq!(resolve(&pack, "Browser", r"C:\Apps\browser.exe", false), Some("browser-light.png"));
        assert_eq!(resolve(&pack, "Editor", r"C:\Apps\EDITOR.EXE", true), Some("editor.png"));
        let pack = Pack { version: 1, icons: map(&[("Browser", "generic-app.png")]), icons_light: map(&[("browser.exe", "light-exe.png")]), ..Pack::default() };
        assert_eq!(resolve(&pack, "Browser", "browser.exe", false), Some("light-exe.png"));
    }

    #[test]
    fn pack_paths_cannot_escape_the_pack_directory() {
        assert_eq!(relative_path("icons/app.png"), Some(PathBuf::from("icons/app.png")));
        assert!(relative_path("../outside.png").is_none());
        assert!(relative_path(r"..\outside.png").is_none());
        assert!(relative_path(r"C:\outside.png").is_none());
        assert!(relative_path("").is_none());
    }

    #[test]
    fn pack_requires_version_one() {
        assert!(Pack::parse("version = 1").is_some());
        assert!(Pack::parse("version = 2").is_none());
    }
}
