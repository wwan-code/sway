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
    let mut entries: Vec<_> = Preset::builtins().into_iter().map(|preset| Entry { id: format!("builtin:{}", Preset::file_stem(&preset.name)), preset, builtin: true }).collect();
    entries.extend(Preset::load_all(&directory()).into_iter().map(|(id, preset)| Entry { id, preset, builtin: false }));
    entries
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
