//! Luật ngữ cảnh thuần, chỉ đọc tín hiệu và chọn preset đầu tiên khớp.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub version: u8,
    pub rules: Vec<Rule>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub name: String,
    #[serde(rename = "use")]
    pub preset: String,
    pub when: When,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct When {
    pub power: Option<Power>,
    pub fullscreen: Option<bool>,
    pub screens: Option<u32>,
    pub min_width: Option<u32>,
    pub max_width: Option<u32>,
    pub portrait: Option<bool>,
    pub focus: Option<bool>,
    pub time: Option<TimeWindow>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Power {
    Battery,
    Ac,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeWindow {
    pub start: String,
    pub end: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Context {
    pub power: Option<Power>,
    pub fullscreen: bool,
    pub screens: u32,
    pub width: u32,
    pub portrait: bool,
    pub focus: bool,
    /// Giây theo giờ địa phương.
    pub local_seconds: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    pub index: usize,
    pub name: String,
    pub preset: String,
    /// Rule có điều kiện fullscreen nên chỉ được dùng một nhóm trường an toàn.
    pub app_rule: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Self { version: 1, rules: vec![] }
    }
}

impl Rules {
    /// Chấp nhận các rule hợp lệ, giữ thứ tự trong tệp và bỏ riêng rule lỗi.
    pub fn parse(text: &str) -> Option<Self> {
        let root = text.parse::<toml::Table>().ok()?;
        if root.get("version").and_then(toml::Value::as_integer) != Some(1) {
            return None;
        }
        let mut rules = Vec::new();
        for value in root.get("rule").and_then(toml::Value::as_array).into_iter().flatten() {
            let Ok(mut rule) = value.clone().try_into::<Rule>() else { continue };
            rule.name = rule.name.trim().to_owned();
            rule.preset = rule.preset.trim().to_owned();
            if rule.name.is_empty() || !safe_reference(&rule.preset) || !rule.when.has_condition() || !rule.when.valid() {
                continue;
            }
            rules.push(rule);
        }
        Some(Self { version: 1, rules })
    }

    /// Tệp chỉ được đọc; lỗi đọc hoặc TOML lỗi không làm gián đoạn chương trình.
    pub fn load(path: &std::path::Path) -> Self {
        std::fs::read_to_string(path).ok().and_then(|text| Self::parse(&text)).unwrap_or_default()
    }

    /// Các kết quả khớp theo thứ tự trong tệp.
    pub fn matches(&self, context: &Context) -> Vec<Match> {
        self.rules
            .iter()
            .enumerate()
            .filter(|(_, rule)| rule.when.matches(context))
            .map(|(index, rule)| Match { index, name: rule.name.clone(), preset: rule.preset.clone(), app_rule: rule.when.fullscreen == Some(true) })
            .collect()
    }

    /// Rule đầu tiên thỏa tất cả điều kiện.
    pub fn first_match(&self, context: &Context) -> Option<Match> {
        self.matches(context).into_iter().next()
    }

    /// Giây đến ranh giới giờ kế tiếp của mọi rule có điều kiện giờ.
    pub fn seconds_until_time_boundary(&self, local_seconds: i64) -> Option<u64> {
        let now = local_seconds.rem_euclid(crate::date::DAY) as u64;
        self.rules
            .iter()
            .filter_map(|rule| rule.when.time.as_ref())
            .flat_map(|time| time.minutes().into_iter().flat_map(|(start, end)| [start, end]))
            .map(|minute| {
                let boundary = minute as u64 * 60;
                let seconds = (boundary + crate::date::DAY as u64 - now) % crate::date::DAY as u64;
                if seconds == 0 {
                    crate::date::DAY as u64
                } else {
                    seconds
                }
            })
            .min()
    }
}

impl When {
    fn has_condition(&self) -> bool {
        self.power.is_some()
            || self.fullscreen.is_some()
            || self.screens.is_some()
            || self.min_width.is_some()
            || self.max_width.is_some()
            || self.portrait.is_some()
            || self.focus.is_some()
            || self.time.is_some()
    }

    fn valid(&self) -> bool {
        self.min_width.zip(self.max_width).is_none_or(|(min, max)| min <= max) && self.time.as_ref().is_none_or(|time| time.minutes().is_some())
    }

    fn matches(&self, context: &Context) -> bool {
        self.power.is_none_or(|power| context.power == Some(power))
            && self.fullscreen.is_none_or(|fullscreen| context.fullscreen == fullscreen)
            && self.screens.is_none_or(|screens| context.screens == screens)
            && self.min_width.is_none_or(|width| context.width >= width)
            && self.max_width.is_none_or(|width| context.width <= width)
            && self.portrait.is_none_or(|portrait| context.portrait == portrait)
            && self.focus.is_none_or(|focus| context.focus == focus)
            && self.time.as_ref().is_none_or(|time| time.contains(crate::date::minutes(context.local_seconds) as u16))
    }
}

impl TimeWindow {
    fn minutes(&self) -> Option<(u16, u16)> {
        let start = clock_minutes(&self.start)?;
        let end = clock_minutes(&self.end)?;
        (start != end).then_some((start, end))
    }

    fn contains(&self, minute: u16) -> bool {
        let Some((start, end)) = self.minutes() else { return false };
        if start < end {
            (start..end).contains(&minute)
        } else {
            minute >= start || minute < end
        }
    }
}

fn clock_minutes(text: &str) -> Option<u16> {
    let (hour, minute) = text.split_once(':')?;
    if hour.len() != 2 || minute.len() != 2 {
        return None;
    }
    let (hour, minute) = (hour.parse::<u16>().ok()?, minute.parse::<u16>().ok()?);
    (hour < 24 && minute < 60).then_some(hour * 60 + minute)
}

fn safe_reference(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '-' | '_'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> Context {
        Context { power: Some(Power::Battery), fullscreen: false, screens: 2, width: 2560, portrait: false, focus: true, local_seconds: 23 * 3600 }
    }

    #[test]
    fn conditions_combine_and_the_first_matching_rule_wins() {
        let rules = Rules::parse(
            "version = 1\n[[rule]]\nname = 'Power only'\nuse = 'preset-power'\n[rule.when]\npower = 'battery'\nfocus = false\n[[rule]]\nname = 'Night focus'\nuse = 'preset-night'\n[rule.when]\npower = 'battery'\nfullscreen = false\nscreens = 2\nmin_width = 1920\nmax_width = 3000\nportrait = false\nfocus = true\n[rule.when.time]\nstart = '22:00'\nend = '06:00'\n[[rule]]\nname = 'Later'\nuse = 'preset-later'\n[rule.when]\nfocus = true\n",
        )
        .unwrap();
        let found = rules.first_match(&context()).unwrap();
        assert_eq!(found.name, "Night focus");
        assert_eq!(found.preset, "preset-night");
        assert!(!found.app_rule);
    }

    #[test]
    fn time_ranges_cross_midnight_and_report_the_next_boundary() {
        let rules = Rules::parse("version = 1\n[[rule]]\nname = 'Night'\nuse = 'preset-night'\n[rule.when.time]\nstart = '22:00'\nend = '06:00'\n").unwrap();
        let mut ctx = context();
        assert!(rules.first_match(&ctx).is_some());
        assert_eq!(rules.seconds_until_time_boundary(23 * 3600), Some(7 * 3600));
        ctx.local_seconds = 22 * 3600;
        assert!(rules.first_match(&ctx).is_some());
        ctx.local_seconds = 6 * 3600;
        assert!(rules.first_match(&ctx).is_none());
        ctx.local_seconds = 12 * 3600;
        assert!(rules.first_match(&ctx).is_none());
        assert_eq!(rules.seconds_until_time_boundary(12 * 3600), Some(10 * 3600));
    }

    #[test]
    fn malformed_rules_are_ignored_and_the_source_file_is_kept() {
        let rules = Rules::parse(
            "version = 1\n[[rule]]\nname = 'Bad clock'\nuse = 'preset-bad'\n[rule.when.time]\nstart = '24:00'\nend = '06:00'\n[[rule]]\nname = 'Good'\nuse = 'preset-good'\n[rule.when]\nfocus = true\n",
        )
        .unwrap();
        assert_eq!(rules.rules.len(), 1);
        let dir = std::env::temp_dir().join(format!("smooth-rules-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("rules.toml");
        std::fs::write(&path, "version = 2\n[[rule]]\n").unwrap();
        assert!(Rules::load(&path).rules.is_empty());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "version = 2\n[[rule]]\n");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn no_condition_never_matches_and_bad_versions_are_rejected() {
        assert!(Rules::parse("version = 1\n[[rule]]\nname='Always'\nuse='preset-any'\n").unwrap().rules.is_empty());
        assert!(Rules::parse("version = 1\n[[rule]]\nname='Escapes'\nuse='../outside'\n[rule.when]\nfocus=true\n").unwrap().rules.is_empty());
        assert!(Rules::parse("version = 2\n").is_none());
    }

    #[test]
    fn fullscreen_matches_are_marked_for_the_safe_overlay() {
        let rules = Rules::parse("version = 1\n[[rule]]\nname='Fullscreen'\nuse='preset-full'\n[rule.when]\nfullscreen=true\n").unwrap();
        let mut context = context();
        context.fullscreen = true;
        assert!(rules.first_match(&context).unwrap().app_rule);
    }
}
