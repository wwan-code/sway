//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub type ConfigOverlay = toml::Table;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(BarAlign { Left, Center, Right });
choice!(BarBalance { Row, Pill, Edges });
choice!(BarDensity { Normal, Compact });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub align: BarAlign,
    pub balance: BarBalance,
    pub density: BarDensity,
    pub collapsed: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    /// Nâng đảo khi con trỏ đi qua.
    pub lift_on_hover: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub icons_light: BTreeMap<String, String>,
    pub icons_dark: BTreeMap<String, String>,
    pub folder_icons: BTreeMap<String, String>,
    pub icon_pack: String,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

/// Cập nhật đường dẫn icon chỉ khi cấu hình chưa đổi kể từ lúc bắt đầu sao chép.
pub fn replace_icon_if_unchanged(icons: &mut BTreeMap<String, String>, id: &str, previous: &str, next: String) -> bool {
    if icons.get(id).is_some_and(|current| current == previous) {
        icons.insert(id.into(), next);
        true
    } else {
        false
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;

    /// Đảo có nên nâng khi rê chuột không, trừ khi Windows yêu cầu giảm chuyển động.
    pub fn should_lift_on_hover(&self, pointer_over: bool, reduced_motion: bool) -> bool {
        self.lift_on_hover && pointer_over && !reduced_motion
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            align: BarAlign::Center,
            balance: BarBalance::Row,
            density: BarDensity::Normal,
            collapsed: vec![],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            lift_on_hover: true,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            icons_light: BTreeMap::new(),
            icons_dark: BTreeMap::new(),
            folder_icons: BTreeMap::new(),
            icon_pack: String::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// Tạo cấu hình hiệu lực bằng cách ghi đè các khóa TOML theo từng section.
    pub fn resolve(base: &Config, overlay: &toml::Table) -> Config {
        let mut value = toml::Value::try_from(base).unwrap_or(toml::Value::Table(toml::Table::new()));
        if let toml::Value::Table(sections) = &mut value {
            for (section, fields) in overlay {
                let Some(fields) = fields.as_table() else { continue };
                let target = sections.entry(section.clone()).or_insert_with(|| toml::Value::Table(toml::Table::new()));
                let Some(target) = target.as_table_mut() else { continue };
                for (key, value) in fields {
                    target.insert(key.clone(), value.clone());
                }
            }
        }
        value.try_into().unwrap_or_default()
    }

    /// Chép vào base đúng các khóa người dùng vừa đổi trên cấu hình hiệu lực.
    pub fn write_changes(base: &mut Config, before: &Config, after: &Config) {
        Self::write_changes_with_overlay(base, &mut ConfigOverlay::new(), before, after);
    }

    /// Chép trường đang do rule điều khiển vào overlay, các trường khác vào base.
    pub fn write_changes_with_overlay(base: &mut Config, overlay: &mut ConfigOverlay, before: &Config, after: &Config) {
        let Ok(mut base_value) = toml::Value::try_from(&*base) else { return };
        let (Ok(old_value), Ok(new_value)) = (toml::Value::try_from(before), toml::Value::try_from(after)) else { return };
        let (Some(base_sections), Some(old_sections), Some(new_sections)) = (base_value.as_table_mut(), old_value.as_table(), new_value.as_table()) else { return };
        let mut changed_overlay = overlay.clone();
        for (section, new_fields) in new_sections {
            let Some(new_fields) = new_fields.as_table() else { continue };
            let old_fields = old_sections.get(section).and_then(toml::Value::as_table);
            for (key, value) in new_fields {
                if old_fields.and_then(|fields| fields.get(key)) != Some(value) {
                    let controlled = changed_overlay.get(section).and_then(toml::Value::as_table).is_some_and(|fields| fields.contains_key(key));
                    if controlled {
                        if let Some(fields) = changed_overlay.get_mut(section).and_then(toml::Value::as_table_mut) {
                            fields.insert(key.clone(), value.clone());
                        }
                    } else {
                        let base_fields = base_sections.entry(section.clone()).or_insert_with(|| toml::Value::Table(toml::Table::new()));
                        if let Some(base_fields) = base_fields.as_table_mut() {
                            base_fields.insert(key.clone(), value.clone());
                        }
                    }
                }
            }
            if let Some(old_fields) = old_fields {
                for key in old_fields.keys() {
                    if !new_fields.contains_key(key) {
                        let controlled = changed_overlay.get(section).and_then(toml::Value::as_table).is_some_and(|fields| fields.contains_key(key));
                        if controlled {
                            if let Some(fields) = changed_overlay.get_mut(section).and_then(toml::Value::as_table_mut) {
                                fields.remove(key);
                            }
                        } else if let Some(base_fields) = base_sections.get_mut(section).and_then(toml::Value::as_table_mut) {
                            base_fields.remove(key);
                        }
                    }
                }
            }
        }
        if let Ok(updated) = base_value.try_into() {
            *base = updated;
            base.repair();
            changed_overlay.retain(|_, fields| fields.as_table().is_some_and(|table| !table.is_empty()));
            *overlay = changed_overlay;
        }
    }

    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        let mut collapsed = std::collections::HashSet::new();
        self.bar.collapsed.retain(|i| matches!(i, Island::Memory | Island::Cpu | Island::Disk | Island::Network) && collapsed.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // Giữ nguyên byte của cấu hình lỗi trước lần lưu cấu hình mới.
            if let Ok(bytes) = std::fs::read(path) {
                let _ = crate::store::write_atomic(&path.with_extension("broken.toml"), &bytes);
            }
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn island_hover_lift_defaults_on_and_can_be_disabled() {
        let defaults = toml::to_string_pretty(&Config::default()).unwrap();
        assert!(defaults.contains("lift_on_hover = true"));
        assert!(Config::parse("[bar]\nmagnify = false").bar.lift_on_hover);

        let disabled = Config::parse("[bar]\nlift_on_hover = false");
        assert!(toml::to_string_pretty(&disabled).unwrap().contains("lift_on_hover = false"));
        assert!(Bar::default().should_lift_on_hover(true, false));
        assert!(!Bar::default().should_lift_on_hover(false, false));
        assert!(!Bar::default().should_lift_on_hover(true, true));
        assert!(!disabled.bar.should_lift_on_hover(true, false));
    }

    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.bar.icons_light.insert("app".into(), "light.png".into());
        c.bar.icons_dark.insert("app".into(), "dark.png".into());
        c.bar.folder_icons.insert("work".into(), "folder.png".into());
        c.bar.icon_pack = "minimal".into();
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn icon_copy_only_replaces_the_path_that_started_migration() {
        let mut icons = BTreeMap::from([("app".into(), "old.png".into()), ("changed".into(), "newer.png".into())]);
        assert!(replace_icon_if_unchanged(&mut icons, "app", "old.png", "stored.png".into()));
        assert!(!replace_icon_if_unchanged(&mut icons, "changed", "old.png", "stale.png".into()));
        assert!(!replace_icon_if_unchanged(&mut icons, "removed", "old.png", "stale.png".into()));
        assert_eq!(icons["app"], "stored.png");
        assert_eq!(icons["changed"], "newer.png");
        assert!(!icons.contains_key("removed"));
    }

    #[test]
    fn resolve_and_write_changes_keep_overlay_out_of_base() {
        let mut base = Config::default();
        base.look.tint = 0.5;
        base.bar.magnify = true;
        let overlay: toml::Table = toml::from_str("[look]\ntint = 0.9\n").unwrap();
        let effective = Config::resolve(&base, &overlay);
        assert_eq!(effective.look.tint, 0.9);

        let mut edited = effective.clone();
        edited.bar.magnify = false;
        Config::write_changes(&mut base, &effective, &edited);
        assert!(!base.bar.magnify);
        assert_eq!(base.look.tint, 0.5, "overlay value must not leak into base");
        assert_eq!(Config::resolve(&base, &overlay).look.tint, 0.9);
    }

    #[test]
    fn edits_under_a_rule_go_to_its_overlay_and_other_edits_go_to_base() {
        let mut base = Config::default();
        base.look.tint = 0.5;
        let mut overlay: ConfigOverlay = toml::from_str("[look]\ntint = 0.9\n[bar]\nlift_on_hover = true\n").unwrap();
        let before = Config::resolve(&base, &overlay);
        let mut after = before.clone();
        after.look.tint = 0.7;
        after.bar.density = BarDensity::Compact;
        after.bar.lift_on_hover = false;
        Config::write_changes_with_overlay(&mut base, &mut overlay, &before, &after);
        assert_eq!(base.look.tint, 0.5);
        assert!((overlay["look"]["tint"].as_float().unwrap() - 0.7).abs() < 0.0001);
        assert_eq!(base.bar.density, BarDensity::Compact);
        assert!(base.bar.lift_on_hover);
        assert_eq!(overlay["bar"]["lift_on_hover"].as_bool(), Some(false));
        let resolved = Config::resolve(&base, &overlay);
        assert_eq!(resolved.look.tint, 0.7);
        assert_eq!(resolved.bar.density, BarDensity::Compact);
        assert!(!resolved.bar.lift_on_hover);
    }

    #[test]
    fn write_changes_removes_a_key_when_option_becomes_none() {
        let mut base = Config::default();
        base.bar.pins = Some(vec!["app".into()]);
        let before = base.clone();
        let mut after = before.clone();
        after.bar.pins = None;
        Config::write_changes(&mut base, &before, &after);
        assert_eq!(base.bar.pins, None);
    }

    #[test]
    fn bar_layout_defaults_and_round_trips() {
        let mut base = Config::default();
        base.bar.magnify = false;
        let text = toml::to_string_pretty(&base).unwrap();
        let table: toml::Table = toml::from_str(&text).unwrap();
        let bar = table["bar"].as_table().unwrap();
        assert_eq!(bar["align"].as_str(), Some("center"));
        assert_eq!(bar["balance"].as_str(), Some("row"));
        assert_eq!(bar["density"].as_str(), Some("normal"));
        assert!(bar["collapsed"].as_array().unwrap().is_empty());
        assert_eq!(Config::parse(&text), base);
    }

    #[test]
    fn collapsed_only_keeps_supported_islands_once() {
        let c = Config::parse("[bar]\ncollapsed = [\"cpu\", \"apps\", \"cpu\", \"network\"]");
        assert_eq!(c.bar.collapsed, [Island::Cpu, Island::Network]);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "vi"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"de\"\n").general.language, "auto");
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
