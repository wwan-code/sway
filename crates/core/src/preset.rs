//! Ảnh chụp thưa các cài đặt mà preset được phép điều khiển.
use crate::config::{BarAlign, BarBalance, BarDensity, Config, Edge, Glass, Hide, Island, MotionSpeed, MotionStyle, Size, Theme};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preset {
    pub version: u8,
    pub name: String,
    pub general: PresetGeneral,
    pub look: PresetLook,
    pub bar: PresetBar,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PresetGeneral {
    pub size: Option<Size>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PresetLook {
    pub theme: Option<Theme>,
    pub tint: Option<f32>,
    pub accent: Option<String>,
    pub glass: Option<Glass>,
    pub style: Option<MotionStyle>,
    pub speed: Option<MotionSpeed>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PresetBar {
    pub align: Option<BarAlign>,
    pub balance: Option<BarBalance>,
    pub density: Option<BarDensity>,
    pub order: Option<Vec<Island>>,
    pub collapsed: Option<Vec<Island>>,
    pub edge: Option<Edge>,
    pub icon_size: Option<f32>,
    pub magnify: Option<bool>,
    pub lift_on_hover: Option<bool>,
    pub hide: Option<Hide>,
    pub reserve_space: Option<bool>,
}

impl Default for Preset {
    fn default() -> Self {
        Self { version: 1, name: String::new(), general: PresetGeneral::default(), look: PresetLook::default(), bar: PresetBar::default() }
    }
}

impl Preset {
    /// Đọc preset phiên bản 1; trường không hỗ trợ bị bỏ qua, trường thiếu giữ nguyên base.
    pub fn parse(text: &str) -> Option<Self> {
        let root = text.parse::<toml::Table>().ok()?;
        if root.get("version").and_then(toml::Value::as_integer) != Some(1) {
            return None;
        }
        let mut preset: Self = toml::from_str(text).ok()?;
        preset.name = preset.name.trim().to_owned();
        if preset.name.is_empty() {
            return None;
        }
        preset.repair();
        Some(preset)
    }

    /// Lấy các trường được phép từ cấu hình hiện tại.
    pub fn from_config(name: impl Into<String>, config: &Config) -> Self {
        Self {
            version: 1,
            name: name.into().trim().to_owned(),
            general: PresetGeneral { size: Some(config.general.size) },
            look: PresetLook {
                theme: Some(config.look.theme),
                tint: Some(config.look.tint),
                accent: Some(config.look.accent.clone()),
                glass: Some(config.look.glass),
                style: Some(config.look.style),
                speed: Some(config.look.speed),
            },
            bar: PresetBar {
                align: Some(config.bar.align),
                balance: Some(config.bar.balance),
                density: Some(config.bar.density),
                order: Some(config.bar.order.clone()),
                collapsed: Some(config.bar.collapsed.clone()),
                edge: Some(config.bar.edge),
                icon_size: Some(config.bar.icon_size),
                magnify: Some(config.bar.magnify),
                lift_on_hover: Some(config.bar.lift_on_hover),
                hide: Some(config.bar.hide),
                reserve_space: Some(config.bar.reserve_space),
            },
        }
    }

    /// Chỉ ghi đè các trường có trong preset rồi chạy repair của cấu hình.
    pub fn apply(&self, base: &Config) -> Config {
        let mut config = base.clone();
        self.apply_to(&mut config);
        config.repair();
        config
    }

    fn apply_to(&self, config: &mut Config) {
        if let Some(value) = self.general.size {
            config.general.size = value;
        }
        if let Some(value) = self.look.theme {
            config.look.theme = value;
        }
        if let Some(value) = self.look.tint {
            config.look.tint = value;
        }
        if let Some(value) = &self.look.accent {
            config.look.accent.clone_from(value);
        }
        if let Some(value) = self.look.glass {
            config.look.glass = value;
        }
        if let Some(value) = self.look.style {
            config.look.style = value;
        }
        if let Some(value) = self.look.speed {
            config.look.speed = value;
        }
        if let Some(value) = self.bar.align {
            config.bar.align = value;
        }
        if let Some(value) = self.bar.balance {
            config.bar.balance = value;
        }
        if let Some(value) = self.bar.density {
            config.bar.density = value;
        }
        if let Some(value) = &self.bar.order {
            config.bar.order.clone_from(value);
        }
        if let Some(value) = &self.bar.collapsed {
            config.bar.collapsed.clone_from(value);
        }
        if let Some(value) = self.bar.edge {
            config.bar.edge = value;
        }
        if let Some(value) = self.bar.icon_size {
            config.bar.icon_size = value;
        }
        if let Some(value) = self.bar.magnify {
            config.bar.magnify = value;
        }
        if let Some(value) = self.bar.lift_on_hover {
            config.bar.lift_on_hover = value;
        }
        if let Some(value) = self.bar.hide {
            config.bar.hide = value;
        }
        if let Some(value) = self.bar.reserve_space {
            config.bar.reserve_space = value;
        }
    }

    fn repair(&mut self) {
        let repaired = self.apply(&Config::default());
        if self.general.size.is_some() {
            self.general.size = Some(repaired.general.size);
        }
        if self.look.theme.is_some() {
            self.look.theme = Some(repaired.look.theme);
        }
        if self.look.tint.is_some() {
            self.look.tint = Some(repaired.look.tint);
        }
        if self.look.accent.is_some() {
            self.look.accent = Some(repaired.look.accent);
        }
        if self.look.glass.is_some() {
            self.look.glass = Some(repaired.look.glass);
        }
        if self.look.style.is_some() {
            self.look.style = Some(repaired.look.style);
        }
        if self.look.speed.is_some() {
            self.look.speed = Some(repaired.look.speed);
        }
        if self.bar.align.is_some() {
            self.bar.align = Some(repaired.bar.align);
        }
        if self.bar.balance.is_some() {
            self.bar.balance = Some(repaired.bar.balance);
        }
        if self.bar.density.is_some() {
            self.bar.density = Some(repaired.bar.density);
        }
        if self.bar.order.is_some() {
            self.bar.order = Some(repaired.bar.order);
        }
        if self.bar.collapsed.is_some() {
            self.bar.collapsed = Some(repaired.bar.collapsed);
        }
        if self.bar.edge.is_some() {
            self.bar.edge = Some(repaired.bar.edge);
        }
        if self.bar.icon_size.is_some() {
            self.bar.icon_size = Some(repaired.bar.icon_size);
        }
        if self.bar.magnify.is_some() {
            self.bar.magnify = Some(repaired.bar.magnify);
        }
        if self.bar.lift_on_hover.is_some() {
            self.bar.lift_on_hover = Some(repaired.bar.lift_on_hover);
        }
        if self.bar.hide.is_some() {
            self.bar.hide = Some(repaired.bar.hide);
        }
        if self.bar.reserve_space.is_some() {
            self.bar.reserve_space = Some(repaired.bar.reserve_space);
        }
    }

    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    /// Chuyển các trường thưa thành overlay của cấu hình hiệu lực.
    pub fn overlay(&self) -> crate::config::ConfigOverlay {
        let Ok(toml::Value::Table(mut table)) = toml::Value::try_from(self) else { return toml::Table::new() };
        table.remove("version");
        table.remove("name");
        table
    }

    /// Rule theo fullscreen chỉ được điều khiển diện mạo và bố cục an toàn.
    pub fn overlay_for_fullscreen_rule(&self) -> crate::config::ConfigOverlay {
        let mut overlay = self.overlay();
        overlay.remove("general");
        if let Some(look) = overlay.get_mut("look").and_then(toml::Value::as_table_mut) {
            look.retain(|key, _| key == "theme" || key == "tint" || key == "accent" || key == "glass");
        }
        if let Some(bar) = overlay.get_mut("bar").and_then(toml::Value::as_table_mut) {
            bar.retain(|key, _| key == "align" || key == "balance" || key == "density" || key == "order");
        }
        overlay.retain(|_, fields| fields.as_table().is_some_and(|table| !table.is_empty()));
        overlay
    }

    /// Cập nhật các trường overlay sau khi người dùng đổi chúng bằng tay.
    pub fn update_overlay_fields(&mut self, config: &Config, overlay: &crate::config::ConfigOverlay) {
        let (Ok(toml::Value::Table(mut preset)), Ok(toml::Value::Table(config))) = (toml::Value::try_from(&*self), toml::Value::try_from(config)) else { return };
        for (section, fields) in overlay {
            let Some(fields) = fields.as_table() else { continue };
            let Some(source) = config.get(section).and_then(toml::Value::as_table) else { continue };
            let target = preset.entry(section.clone()).or_insert_with(|| toml::Value::Table(toml::Table::new()));
            let Some(target) = target.as_table_mut() else { continue };
            for key in fields.keys() {
                if let Some(value) = source.get(key) {
                    target.insert(key.clone(), value.clone());
                } else {
                    target.remove(key);
                }
            }
        }
        if let Ok(mut updated) = toml::Value::Table(preset).try_into::<Preset>() {
            updated.repair();
            *self = updated;
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = self.to_toml().map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }

    pub fn load(path: &Path) -> Option<Self> {
        Self::parse(&std::fs::read_to_string(path).ok()?)
    }

    /// Tên tệp an toàn cho preset do người dùng nhập.
    pub fn file_stem(name: &str) -> String {
        let mut slug = String::new();
        let mut dash = false;
        for ch in name.trim().chars() {
            if ch.is_alphanumeric() {
                if dash && !slug.is_empty() {
                    slug.push('-');
                }
                dash = false;
                for lower in ch.to_lowercase() {
                    slug.push(lower);
                }
            } else if ch == '-' || ch == '_' || ch.is_whitespace() {
                dash = true;
            }
        }
        if slug.is_empty() {
            "preset-custom".into()
        } else {
            format!("preset-{slug}")
        }
    }

    pub fn unique_path(directory: &Path, name: &str) -> PathBuf {
        let stem = Self::file_stem(name);
        let mut path = directory.join(format!("{stem}.toml"));
        let mut n = 2;
        while path.exists() {
            path = directory.join(format!("{stem}-{n}.toml"));
            n += 1;
        }
        path
    }

    pub fn file_path(directory: &Path, id: &str) -> Option<PathBuf> {
        let path = Path::new(id);
        if id.is_empty() || path.components().count() != 1 || !matches!(path.components().next(), Some(Component::Normal(_))) {
            return None;
        }
        Some(directory.join(format!("{id}.toml")))
    }

    pub fn load_all(directory: &Path) -> Vec<(String, Preset)> {
        let mut presets: Vec<_> = std::fs::read_dir(directory)
            .ok()
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()) && entry.path().extension().is_some_and(|ext| ext.eq_ignore_ascii_case("toml")))
            .filter_map(|entry| {
                let id = entry.path().file_stem()?.to_str()?.to_owned();
                Some((id, Self::load(&entry.path())?))
            })
            .collect();
        presets.sort_by(|a, b| a.0.cmp(&b.0));
        presets
    }

    pub fn builtins() -> Vec<Preset> {
        use crate::config::{BarBalance, BarDensity, MotionStyle};
        let mut presets = vec![Self::from_config("Default", &Config::default())];

        let mut focus = Config::default();
        focus.look.theme = Theme::Dark;
        focus.look.glass = Glass::Solid;
        focus.look.tint = 0.82;
        focus.look.style = MotionStyle::Calm;
        presets.push(Self::from_config("Focus", &focus));

        let mut laptop = Config::default();
        laptop.general.size = Size::Small;
        laptop.bar.density = BarDensity::Compact;
        laptop.bar.icon_size = 22.0;
        laptop.bar.hide = Hide::Covered;
        presets.push(Self::from_config("Compact laptop", &laptop));

        let mut wide = Config::default();
        wide.general.size = Size::Large;
        wide.bar.balance = BarBalance::Edges;
        wide.bar.icon_size = 30.0;
        presets.push(Self::from_config("Wide monitor", &wide));

        let mut presentation = Config::default();
        presentation.look.theme = Theme::Dark;
        presentation.look.glass = Glass::Solid;
        presentation.look.tint = 0.9;
        presentation.bar.magnify = false;
        presentation.bar.icon_size = 30.0;
        presets.push(Self::from_config("Presentation", &presentation));
        presets
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{BarAlign, BarDensity, Config, Size, Theme};

    #[test]
    fn presets_apply_only_the_allowed_settings() {
        let mut source = Config::default();
        source.look.theme = Theme::Dark;
        source.bar.density = BarDensity::Compact;
        source.bar.lift_on_hover = false;
        source.general.size = Size::Large;
        source.bar.pins = Some(vec!["source-pin".into()]);
        source.home.todo = false;
        source.general.alt_tab = false;
        let preset = Preset::from_config("Test", &source);
        let text = preset.to_toml().unwrap();
        assert!(!text.contains("pins"));
        assert!(!text.contains("todo"));
        assert!(!text.contains("alt_tab"));

        let mut base = Config::default();
        base.look.theme = Theme::Light;
        base.general.alt_tab = false;
        base.bar.pins = Some(vec!["base-pin".into()]);
        let applied = Preset::parse(&text).unwrap().apply(&base);
        assert_eq!(applied.look.theme, Theme::Dark);
        assert_eq!(applied.bar.density, BarDensity::Compact);
        assert!(!applied.bar.lift_on_hover);
        assert_eq!(applied.general.size, Size::Large);
        assert_eq!(applied.general.alt_tab, base.general.alt_tab);
        assert_eq!(applied.bar.pins, base.bar.pins);
        assert_eq!(applied.home.todo, base.home.todo);
    }

    #[test]
    fn missing_preset_fields_leave_base_values_alone() {
        let preset = Preset::parse("version = 1\nname = 'Compact'\n[bar]\ndensity = 'compact'\npins = ['outside']\n[general]\nalt_tab = true\n").unwrap();
        let mut base = Config::default();
        base.bar.icon_size = 31.0;
        base.bar.align = BarAlign::Right;
        base.bar.lift_on_hover = false;
        base.look.theme = Theme::Light;
        let applied = preset.apply(&base);
        assert_eq!(applied.bar.density, BarDensity::Compact);
        assert_eq!(applied.bar.icon_size, 31.0);
        assert_eq!(applied.bar.align, BarAlign::Right);
        assert!(!applied.bar.lift_on_hover);
        assert_eq!(applied.look.theme, Theme::Light);
        assert_eq!(applied.general.alt_tab, base.general.alt_tab);
        assert_eq!(applied.bar.pins, base.bar.pins);
    }

    #[test]
    fn imported_presets_are_repaired_and_bad_versions_are_rejected() {
        let preset = Preset::parse("version = 1\nname = 'Too big'\n[look]\ntint = 4.0\n[bar]\nicon_size = 99.0\n").unwrap();
        let applied = preset.apply(&Config::default());
        assert_eq!(applied.look.tint, 0.95);
        assert_eq!(applied.bar.icon_size, 32.0);
        assert!(Preset::parse("name = 'No version'").is_none());
        assert!(Preset::parse("version = 2\nname = 'Newer'").is_none());
        assert!(Preset::parse("version = [\n").is_none());
    }

    #[test]
    fn five_builtins_are_available() {
        let names: Vec<_> = Preset::builtins().into_iter().map(|preset| preset.name).collect();
        assert_eq!(names, ["Default", "Focus", "Compact laptop", "Wide monitor", "Presentation"]);
    }

    #[test]
    fn preset_file_names_cannot_escape_and_new_names_do_not_replace_existing_files() {
        let dir = std::env::temp_dir().join(format!("smooth-presets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(Preset::file_path(&dir, "../outside").is_none());
        assert!(Preset::file_path(&dir, "nested/name").is_none());
        assert_eq!(Preset::file_stem("  ../My Focus  "), "preset-my-focus");
        let first = Preset::unique_path(&dir, "My Focus");
        std::fs::write(&first, "kept").unwrap();
        let next = Preset::unique_path(&dir, "My Focus");
        assert_ne!(first, next);
        assert_eq!(std::fs::read_to_string(first).unwrap(), "kept");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn preset_files_round_trip_and_invalid_files_stay_untouched() {
        let dir = std::env::temp_dir().join(format!("smooth-preset-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let preset = Preset::parse("version = 1\nname = 'Compact'\n[bar]\ndensity = 'compact'\n").unwrap();
        let path = dir.join("compact.toml");
        preset.save(&path).unwrap();
        assert_eq!(Preset::load(&path), Some(preset));
        let broken = dir.join("broken.toml");
        std::fs::write(&broken, "version = 2\nname = 'newer'\n").unwrap();
        assert_eq!(Preset::load_all(&dir).len(), 1);
        assert_eq!(std::fs::read_to_string(broken).unwrap(), "version = 2\nname = 'newer'\n");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn fullscreen_rule_overlay_keeps_only_safe_fields() {
        let preset = Preset::from_config("Test", &Config::default());
        let text = toml::to_string(&preset.overlay_for_fullscreen_rule()).unwrap();
        assert!(text.contains("theme"));
        assert!(text.contains("tint"));
        assert!(text.contains("glass"));
        assert!(text.contains("align"));
        assert!(text.contains("balance"));
        assert!(text.contains("density"));
        assert!(text.contains("order"));
        for disallowed in ["general", "icon_size", "magnify", "lift_on_hover", "hide", "reserve_space", "collapsed", "edge", "style", "speed"] {
            assert!(!text.contains(disallowed), "unexpected field: {disallowed}");
        }
    }

    #[test]
    fn editing_an_overlay_field_keeps_other_sparse_fields_missing() {
        let mut preset = Preset::parse("version = 1\nname = 'Partial'\n[look]\ntheme = 'light'\n").unwrap();
        let overlay = preset.overlay();
        let mut config = Config::default();
        config.look.theme = Theme::Dark;
        preset.update_overlay_fields(&config, &overlay);
        assert_eq!(preset.look.theme, Some(Theme::Dark));
        assert_eq!(preset.look.tint, None);
        assert_eq!(preset.bar.density, None);
    }
}
