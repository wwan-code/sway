//! "Dentist tomorrow 3pm" / "Nha sĩ ngày mai lúc 15h30" → a title, a day and maybe a time. The words come from the files of the
//! languages, see `Words`.
use crate::date::Date;
use crate::i18n::{locales, words, Locale, Words};

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub title: String,
    pub day: Date,
    /// Minutes after midnight. `None` means a thing to do, not an appointment.
    pub minutes: Option<i64>,
}

type Say<'a> = &'a [&'static Words];
type Of = fn(&Words) -> &Vec<&'static str>;

fn has(say: Say, of: Of, word: &str) -> bool {
    say.iter().any(|w| of(w).contains(&word))
}
/// How many of the words from `at` on are one of these phrases, the longest one counts.
fn phrase(say: Say, of: Of, low: &[String], at: usize) -> Option<usize> {
    let fits = |p: &str| {
        let n = p.split(' ').count();
        (at + n <= low.len() && p.split(' ').zip(&low[at..]).all(|(p, l)| means(l, p))).then_some(n)
    };
    say.iter().flat_map(|w| of(w)).filter_map(|p| fits(p)).max()
}
/// The word itself, or with something short that the language puts behind it.
fn means(written: &str, word: &str) -> bool {
    written == word
}
/// How many of the last words are one of these phrases.
fn ends_with(say: Say, of: Of, low: &[String]) -> usize {
    let fits = |p: &str| {
        let n = p.split(' ').count();
        (n <= low.len() && p.split(' ').eq(low[low.len() - n..].iter().map(String::as_str))).then_some(n)
    };
    say.iter().flat_map(|w| of(w)).filter_map(|p| fits(p)).max().unwrap_or(0)
}

/// `15:30`, `3pm` or `12h30`.
struct Time {
    h: i64,
    m: Option<i64>,
    pm: Option<bool>,
    /// Said to be a time by more than its digits.
    sure: bool,
    /// Written like a price.
    dotted: bool,
    /// What follows the hour is a word for it, so minutes may still come.
    open: bool,
}
impl Time {
    fn read(say: Say, tok: &str) -> Option<Time> {
        let cut = |of: Of| say.iter().flat_map(|w| of(w)).find_map(|p| tok.strip_suffix(p).or_else(|| tok.strip_prefix(p)));
        let (body, pm) = match (cut(|w| &w.pm), cut(|w| &w.am)) {
            (Some(t), _) => (t.trim(), Some(true)),
            (_, Some(t)) => (t.trim(), Some(false)),
            _ => (tok, None),
        };
        let digits = body.bytes().take_while(u8::is_ascii_digit).count();
        let (h, rest) = body.split_at(digits);
        let mut t = Time { h: h.parse().ok().filter(|_| digits <= 2)?, m: None, pm, sure: pm.is_some(), dotted: false, open: false };
        if rest.is_empty() {
            return Some(t);
        }
        t.sure = true;
        if let Some(m) = rest.strip_prefix([':', '.']) {
            t.m = Some(m.parse().ok().filter(|_| m.len() == 2)?);
            t.dotted = rest.starts_with('.') && pm.is_none();
            return Some(t);
        }
        let m = say.iter().flat_map(|w| &w.clock).filter_map(|c| rest.strip_prefix(c)).min_by_key(|m| m.len())?;
        t.open = m.is_empty();
        t.m = if m.is_empty() { None } else { Some(minutes(say, m)?) };
        Some(t)
    }
    fn minutes(&self) -> Option<i64> {
        let h = match self.pm {
            Some(p) if self.h <= 12 => self.h % 12 + if p { 12 } else { 0 },
            Some(false) => return None,
            _ => self.h,
        };
        let m = self.m.unwrap_or(0);
        (h < 24 && m < 60).then_some(h * 60 + m)
    }
}
/// The part after the hour, when it is written.
fn minutes(say: Say, m: &str) -> Option<i64> {
    let n = m.bytes().take_while(u8::is_ascii_digit).count();
    ((1..=2).contains(&n) && (n == 2 && m.len() == 2 || has(say, |w| &w.minutes, &m[n..]))).then(|| m[..n].parse().ok())?
}

/// A time that begins at this word: minutes after midnight, how many words it takes, and whether it could be a price.
fn time_at(say: Say, low: &[String], at: usize) -> Option<(i64, usize, bool)> {
    // The part of the day and how many words it takes: "pm" or "chiều".
    let half = |i: usize| {
        let pm = phrase(say, |w| &w.pm, low, i).map(|n| (true, n));
        pm.or_else(|| Some((false, phrase(say, |w| &w.am, low, i)?)))
    };
    let mut i = at;
    let before = half(at);
    i += before.map_or(0, |h| h.1);
    let mut t = Time::read(say, low.get(i)?)?;
    i += 1;
    if low.get(i).is_some_and(|w| say.iter().flat_map(|s| &s.clock).any(|c| means(w, c))) {
        // "15 Uhr", or "15.30 Uhr"
        (t.sure, t.open, t.dotted) = (true, t.m.is_none(), false);
        i += 1;
    }
    if t.open {
        if let Some(m) = low.get(i).and_then(|m| minutes(say, m)) {
            t.m = Some(m);
            i += 1;
        }
    }
    let after = half(i).filter(|_| before.is_none() && t.pm.is_none());
    i += after.map_or(0, |h| h.1);
    t.pm = t.pm.or(before.or(after).map(|h| h.0));
    t.dotted &= t.pm.is_none();
    (t.sure || t.pm.is_some()).then_some(())?;
    Some((t.minutes()?, i - at, t.dotted))
}

/// A short form is a day after a joiner ("on fri", "vào t6"), or when it is not the first word and nothing but a time follows
/// it ("Dentist sat 3pm"). Never right after "the".
fn means_day(say: Say, low: &[String], at: usize, n: usize) -> bool {
    if ends_with(say, |w| &w.joiners, &low[..at]) > 0 {
        return true;
    }
    let rest = at + n;
    at > 0 && low[at - 1] != "the" && (rest == low.len() || time_at(say, low, rest).is_some_and(|t| rest + t.1 == low.len()))
}
/// A day that begins at this word, and how many words it takes.
fn day_at(say: Say, low: &[String], at: usize, today: Date) -> Option<(Date, usize)> {
    let near: [(Of, i64); 3] = [(|w| &w.today, 0), (|w| &w.tomorrow, 1), (|w| &w.after_tomorrow, 2)];
    let near = near.into_iter().filter_map(|(of, days)| Some((today.add(days), phrase(say, of, low, at)?)));
    let days: [Of; 7] = [|w| &w.days[0], |w| &w.days[1], |w| &w.days[2], |w| &w.days[3], |w| &w.days[4], |w| &w.days[5], |w| &w.days[6]];
    let named = days.into_iter().enumerate().filter_map(|(wd, of)| {
        let n = phrase(say, of, low, at)?;
        if has(say, |w| &w.short, &low[at]) && !means_day(say, low, at, n) {
            return None;
        }
        let ahead = (wd as i64 - today.weekday() as i64).rem_euclid(7);
        Some((today.add(if ahead == 0 { 7 } else { ahead }), n))
    });
    near.chain(named).max_by_key(|d| d.1)
}

/// `page` is the day that is meant when the text names none.
pub fn parse(text: &str, today: Date, page: Date) -> Option<Entry> {
    read(&words(), text, today, page)
}
fn read(say: Say, text: &str, today: Date, page: Date) -> Option<Entry> {
    let toks: Vec<&str> = text.split_whitespace().collect();
    let low: Vec<String> = toks.iter().map(|t| t.trim_matches([',', ';']).to_lowercase()).collect();
    let mut day = None;
    let mut minutes = None;
    // The places of the words that make the title.
    let mut words: Vec<usize> = Vec::new();
    let drop_joiner = |words: &mut Vec<usize>| {
        let last: Vec<String> = words.iter().map(|i| low[*i].clone()).collect();
        words.truncate(words.len() - ends_with(say, |w| &w.joiners, &last));
    };
    // "12.50" may be a price. It is a time next to a day or after "at", so until then it stays a word: its place, and the time.
    let mut maybe: Option<(usize, i64)> = None;
    let mut after_day = false;
    let mut i = 0;
    while i < toks.len() {
        let beside_day = std::mem::take(&mut after_day);
        if minutes.is_none() {
            if let Some((m, n, dotted)) = time_at(say, &low, i) {
                if dotted && !beside_day && ends_with(say, |w| &w.at, &low[..i]) == 0 {
                    maybe = Some((words.len(), m));
                    words.push(i);
                    i += 1;
                    continue;
                }
                minutes = Some(m);
                drop_joiner(&mut words);
                i += n;
                continue;
            }
        }
        if day.is_none() {
            if let Some((d, n)) = day_at(say, &low, i, today) {
                day = Some(d);
                after_day = true;
                if let Some((_, m)) = maybe.filter(|m| minutes.is_none() && m.0 + 1 == words.len()) {
                    minutes = Some(m);
                    words.pop();
                }
                drop_joiner(&mut words);
                i += n;
                continue;
            }
        }
        words.push(i);
        i += 1;
    }
    let title = words.iter().map(|i| toks[*i]).collect::<Vec<_>>().join(" ").trim_matches([',', ' ']).to_string();
    (!title.is_empty()).then_some(Entry { title, day: day.unwrap_or(page), minutes })
}

/// Full-width digits and signs as ordinary ones.
fn narrow(text: &str) -> String {
    let one = |c: char| match c {
        '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
        '\u{3000}' => ' ',
        c => c,
    };
    text.chars().map(one).collect()
}
/// `timer 25` or `1h 30m` → seconds.
pub fn timer(text: &str) -> Option<i64> {
    let text = narrow(text.trim()).to_lowercase();
    locales().iter().map(Locale::words).find_map(|w| {
        let long = w.timer.iter().find_map(|t| text.strip_prefix(t).filter(|r| r.starts_with(char::is_whitespace)))?;
        length(&[words(), vec![w]].concat(), long)
    })
}
/// `25`, `10m`, `1h 30m`, `90s`, `1:30` → seconds.
pub fn duration(text: &str) -> Option<i64> {
    length(&words(), &narrow(text))
}
fn length(say: Say, text: &str) -> Option<i64> {
    let t = text.trim().to_lowercase();
    if let Ok(m) = t.parse::<i64>() {
        return (1..=1440).contains(&m).then(|| m * 60);
    }
    if let Some((m, s)) = t.split_once(':') {
        let v = m.trim().parse::<i64>().ok()?.checked_mul(60)?.checked_add(s.trim().parse().ok()?)?;
        return (v > 0 && v <= DAY_MAX).then_some(v);
    }
    let (mut total, mut num) = (0i64, String::new());
    let mut unit = String::new();
    let mut flush = |num: &mut String, unit: &mut String| -> Option<()> {
        if num.is_empty() && unit.is_empty() {
            return Some(());
        }
        let k = match unit.as_str() {
            u if has(say, |w| &w.hours, u) => 3600,
            u if has(say, |w| &w.minutes, u) => 60,
            u if has(say, |w| &w.seconds, u) => 1,
            _ => return None,
        };
        let secs = (num.replace(',', ".").parse::<f64>().ok()? * k as f64).round();
        if !(0.0..=DAY_MAX as f64).contains(&secs) {
            return None;
        }
        total = total.checked_add(secs as i64)?;
        num.clear();
        unit.clear();
        Some(())
    };
    let mut last = ' ';
    for c in t.chars() {
        let before = std::mem::replace(&mut last, c);
        if c.is_ascii_digit() {
            if !unit.is_empty() {
                flush(&mut num, &mut unit)?;
            } else if !num.is_empty() && before.is_whitespace() {
                return None;
            }
            num.push(c);
        } else if matches!(c, '.' | ',') && !num.is_empty() && unit.is_empty() {
            // "1.5h", or "2,5 min" with a decimal comma.
            num.push(c);
        } else if c.is_alphabetic() {
            unit.push(c);
        } else if !c.is_whitespace() && !num.is_empty() && unit.is_empty() {
            // "5-10 min" is not 510 of them.
            return None;
        }
    }
    flush(&mut num, &mut unit)?;
    (total > 0 && total <= DAY_MAX).then_some(total)
}
const DAY_MAX: i64 = 86_400;

#[cfg(test)]
mod tests {
    use super::*;
    fn say(codes: &[&str]) -> Vec<&'static Words> {
        codes.iter().map(|c| crate::i18n::find(c).unwrap().words()).collect()
    }
    fn some() -> Vec<&'static Words> {
        say(&["en", "vi"])
    }
    #[test]
    fn understands() {
        let t = Date::new(2026, 12, 24); // Thursday
        let p = |s: &str| read(&some(), s, t, t).map(|e| (e.title, e.day, e.minutes));
        assert_eq!(p("Dentist 3pm"), Some(("Dentist".into(), t, Some(900))));
        assert_eq!(p("Dentist at 3 pm tomorrow"), Some(("Dentist".into(), t.add(1), Some(900))));
        assert_eq!(p("Dentist at 3 pm, room 5"), Some(("Dentist room 5".into(), t, Some(900))), "as with \"3pm,\"");
        assert_eq!(p("Call Sam on Friday"), Some(("Call Sam".into(), t.add(1), None)));
        assert_eq!(p("Nha sĩ ngày mai lúc 15h30"), Some(("Nha sĩ".into(), t.add(1), Some(930))));
        assert_eq!(p("Ăn trưa thứ bảy 12 giờ"), Some(("Ăn trưa".into(), t.add(2), Some(720))));
        assert_eq!(p("Họp 3 giờ chiều"), Some(("Họp".into(), t, Some(900))));
        assert_eq!(p("Buy 2 tickets"), Some(("Buy 2 tickets".into(), t, None)));
        assert_eq!(p("15:00"), None);
        assert_eq!(p("  "), None);
    }
    #[test]
    fn a_price_is_not_a_time() {
        let t = Date::new(2026, 12, 24); // Thursday
        let p = |s: &str| read(&some(), s, t, t).map(|e| (e.title, e.day, e.minutes)).unwrap();
        assert_eq!(p("Pay 12.50"), ("Pay 12.50".into(), t, None));
        assert_eq!(p("Pay 12.50 on Friday"), ("Pay 12.50".into(), t.add(1), None));
        assert_eq!(p("Pay 12.50 at 15:00"), ("Pay 12.50".into(), t, Some(900)));
        assert_eq!(p("Spend it on 12.50"), ("Spend it on 12.50".into(), t, None));
        assert_eq!(p("Ăn trưa lúc 12h30"), ("Ăn trưa".into(), t, Some(750)));
        assert_eq!(p("Lunch at 12.30"), ("Lunch".into(), t, Some(750)));
        assert_eq!(p("Lunch tomorrow at 12.30"), ("Lunch".into(), t.add(1), Some(750)));
        assert_eq!(p("Lunch tomorrow 12.30"), ("Lunch".into(), t.add(1), Some(750)));
        assert_eq!(p("Lunch 12.30 tomorrow"), ("Lunch".into(), t.add(1), Some(750)));
        assert_eq!(p("Lunch 3.30pm"), ("Lunch".into(), t, Some(930)));
        assert_eq!(p("Lunch 3.30 pm"), ("Lunch".into(), t, Some(930)));
    }
    #[test]
    fn short_day_names_only_where_a_day_is_meant() {
        let t = Date::new(2026, 12, 24); // Thursday
        let p = |s: &str| read(&some(), s, t, t).map(|e| (e.title, e.day, e.minutes));
        // After a joiner.
        assert_eq!(p("Call Sam on fri"), Some(("Call Sam".into(), t.add(1), None)));
        assert_eq!(p("Gọi Sam vào t6"), Some(("Gọi Sam".into(), t.add(1), None)));
        // Not the first word, and nothing but a time after it.
        assert_eq!(p("Dentist sat 3pm"), Some(("Dentist".into(), t.add(2), Some(900))));
        assert_eq!(p("Dentist sat 3 pm"), Some(("Dentist".into(), t.add(2), Some(900))));
        assert_eq!(p("Nha sĩ t7 15:30"), Some(("Nha sĩ".into(), t.add(2), Some(930))));
        assert_eq!(p("Nha sĩ t7"), Some(("Nha sĩ".into(), t.add(2), None)));
        // Ordinary words.
        assert_eq!(p("Watch the sun rise"), Some(("Watch the sun rise".into(), t, None)));
        assert_eq!(p("Watch the sun"), Some(("Watch the sun".into(), t, None)));
        assert_eq!(p("Get wed in Vegas"), Some(("Get wed in Vegas".into(), t, None)));
        assert_eq!(p("Sat exam"), Some(("Sat exam".into(), t, None)));
        // Full names keep working anywhere.
        assert_eq!(p("Saturday brunch"), Some(("brunch".into(), t.add(2), None)));
        assert_eq!(p("Brunch the saturday"), Some(("Brunch the".into(), t.add(2), None)));
    }
    #[test]
    fn a_page_of_another_day() {
        let (t, page) = (Date::new(2026, 12, 24), Date::new(2026, 12, 30));
        let p = |s: &str| read(&some(), s, t, page).map(|e| (e.title, e.day));
        assert_eq!(p("Lunch 13:00"), Some(("Lunch".into(), page)), "no day is named");
        assert_eq!(p("Lunch today 13:00"), Some(("Lunch".into(), t)));
        assert_eq!(p("Ăn trưa hôm nay"), Some(("Ăn trưa".into(), t)));
        assert_eq!(p("Lunch tomorrow"), Some(("Lunch".into(), t.add(1))));
        // Only the first day counts, also when it is today.
        assert_eq!(p("Today read the Monday report"), Some(("read the Monday report".into(), t)));
    }
    #[test]
    fn durations() {
        for (s, v) in [
            ("25", 1500),
            ("10m", 600),
            ("1h 30m", 5400),
            ("1 giờ 30 phút", 5400),
            ("1h 30p", 5400),
            ("90 giây", 90),
            ("1h30", 0),
            ("90s", 90),
            ("1:30", 90),
            ("5 min", 300),
            ("0", 0),
            ("abc", 0),
            ("99999999999999999999h", 0),
            ("1.5h", 5400),
            ("2,5 min", 150),
            ("0.5 h 10m", 2400),
            ("1..5h", 0),
            ("1.5", 0),
            ("5-10 min", 0),
            ("1 minute", 60),
            ("30 seconds", 30),
            ("2 hrs 1 second", 7201),
            ("5/10m", 0),
            ("1 30m", 0),
            ("1h, 30m", 5400),
            ("5 m", 300),
            ("5m!", 300),
        ] {
            assert_eq!(length(&some(), s).unwrap_or(0), v, "{s}");
        }
        for (s, v) in [("timer 10", 600), ("hẹn giờ 5 phút", 300), ("timer", 0), ("timers 10", 0)] {
            assert_eq!(timer(s).unwrap_or(0), v, "{s}");
        }
    }
}
