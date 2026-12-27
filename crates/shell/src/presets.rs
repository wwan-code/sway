//! Tệp preset do người dùng lưu trong thư mục dữ liệu Smooth.
use smooth_core::preset::Preset;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Entry {
    pub id: String,
    pub preset: Preset,
    pub builtin: bool,
}

pub fn directory() -> PathBuf {
    smooth_platform::util::data_dir().join("presets")
}

pub fn list() -> Vec<Entry> {
    let saved = Preset::load_all(&directory());
    let shadowed: std::collections::HashSet<_> = saved.iter().map(|(id, _)| id.as_str()).collect();
    let mut entries: Vec<_> = Preset::builtins()
        .into_iter()
        .filter_map(|preset| {
            let stem = Preset::file_stem(&preset.name);
            (!shadowed.contains(stem.as_str())).then(|| Entry { id: format!("builtin:{stem}"), preset, builtin: true })
        })
        .collect();
    entries.extend(saved.into_iter().map(|(id, preset)| Entry { id, preset, builtin: false }));
    entries
}

/// Tìm preset theo id trong rules.toml; tệp người dùng có thể thay một preset dựng sẵn.
pub fn find_reference<'a>(entries: &'a [Entry], reference: &str) -> Option<&'a Entry> {
    entries.iter().find(|entry| !entry.builtin && entry.id == reference).or_else(|| entries.iter().find(|entry| entry.builtin && Preset::file_stem(&entry.preset.name) == reference))
}

/// Ghi thay đổi vào preset đang do rule dùng, tạo tệp shadow nếu preset dựng sẵn.
pub fn save_rule_edit(reference: &str, preset: &Preset, builtin: bool) -> std::io::Result<()> {
    let dir = directory();
    std::fs::create_dir_all(&dir)?;
    let path = Preset::file_path(&dir, reference).ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
    if builtin && path.exists() {
        return Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists));
    }
    preset.save(&path)
}

pub fn save_new(preset: &Preset) -> std::io::Result<String> {
    let dir = directory();
    std::fs::create_dir_all(&dir)?;
    let path = Preset::unique_path(&dir, &preset.name);
    preset.save(&path)?;
    Ok(path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default().into())
}

pub fn rename(id: &str, preset: &Preset) -> std::io::Result<String> {
    let dir = directory();
    let old = Preset::file_path(&dir, id).filter(|path| path.is_file()).ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
    preset.save(&old)?;
    Ok(id.into())
}

pub fn delete(id: &str) -> std::io::Result<()> {
    let path = Preset::file_path(&directory(), id).filter(|path| path.is_file()).ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
    std::fs::remove_file(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_user_preset_shadows_a_builtin_rule_reference() {
        let built_in = Entry { id: "builtin:preset-focus".into(), preset: Preset::builtins().into_iter().find(|preset| preset.name == "Focus").unwrap(), builtin: true };
        assert!(find_reference(std::slice::from_ref(&built_in), "preset-focus").unwrap().builtin);
        let user = Entry { id: "preset-focus".into(), preset: Preset::from_config("Custom Focus", &smooth_core::config::Config::default()), builtin: false };
        let entries = [built_in, user];
        let selected = find_reference(&entries, "preset-focus").unwrap();
        assert!(!selected.builtin);
        assert_eq!(selected.preset.name, "Custom Focus");
    }
}
