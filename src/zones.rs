use crate::time::{days_from_civil, days_in_month, utc_year, weekday_from_days};

#[derive(Clone, Copy)]
struct Rule {
    month: u32,
    weekday: u32,
    nth: i32,
    hour: u32,
    offset: i32,
    abbr: &'static str,
}

#[derive(Clone, Copy)]
pub struct Zone {
    pub name: &'static str,
    std_offset: i32,
    std_abbr: &'static str,
    rules: Option<(Rule, Rule)>,
}

const BERLIN: Zone = Zone {
    name: "Europe/Berlin",
    std_offset: 60,
    std_abbr: "CET",
    rules: Some((
        Rule { month: 3, weekday: 0, nth: -1, hour: 1, offset: 120, abbr: "CEST" },
        Rule { month: 10, weekday: 0, nth: -1, hour: 1, offset: 60, abbr: "CET" },
    )),
};

const NEW_YORK: Zone = Zone {
    name: "America/New_York",
    std_offset: -300,
    std_abbr: "EST",
    rules: Some((
        Rule { month: 3, weekday: 0, nth: 2, hour: 7, offset: -240, abbr: "EDT" },
        Rule { month: 11, weekday: 0, nth: 1, hour: 6, offset: -300, abbr: "EST" },
    )),
};

const TOKYO: Zone = Zone {
    name: "Asia/Tokyo",
    std_offset: 540,
    std_abbr: "JST",
    rules: None,
};

const SYDNEY: Zone = Zone {
    name: "Australia/Sydney",
    std_offset: 600,
    std_abbr: "AEST",
    rules: Some((
        Rule { month: 10, weekday: 0, nth: 1, hour: 16, offset: 660, abbr: "AEDT" },
        Rule { month: 4, weekday: 0, nth: 1, hour: 16, offset: 600, abbr: "AEST" },
    )),
};

const UTC: Zone = Zone {
    name: "UTC",
    std_offset: 0,
    std_abbr: "UTC",
    rules: None,
};

const ZONES: &[Zone] = &[BERLIN, NEW_YORK, TOKYO, SYDNEY, UTC];

pub fn all() -> &'static [Zone] {
    ZONES
}

pub fn find(name: &str) -> Option<&'static Zone> {
    ZONES.iter().find(|zone| zone.name.eq_ignore_ascii_case(name))
}

impl Zone {
    pub fn offset_at(&self, instant: i64) -> i32 {
        match self.rules {
            None => self.std_offset,
            Some((start, end)) => {
                if is_dst(instant, start, end) {
                    start.offset
                } else {
                    self.std_offset
                }
            }
        }
    }

    pub fn abbr_at(&self, instant: i64) -> &'static str {
        match self.rules {
            None => self.std_abbr,
            Some((start, end)) => {
                if is_dst(instant, start, end) {
                    start.abbr
                } else {
                    self.std_abbr
                }
            }
        }
    }
}

fn is_dst(instant: i64, start: Rule, end: Rule) -> bool {
    let year = utc_year(instant);
    let begin = rule_instant(year, start);
    let finish = rule_instant(year, end);
    if begin < finish {
        instant >= begin && instant < finish
    } else {
        instant >= begin || instant < finish
    }
}

fn rule_instant(year: i32, rule: Rule) -> i64 {
    let day = nth_weekday(year, rule.month, rule.weekday, rule.nth);
    days_from_civil(year, rule.month, day) * 86_400 + rule.hour as i64 * 3_600
}

fn nth_weekday(year: i32, month: u32, weekday: u32, nth: i32) -> u32 {
    let first = weekday_from_days(days_from_civil(year, month, 1));
    let mut day = 1 + ((weekday + 7 - first) % 7);
    let limit = days_in_month(year, month);
    if nth < 0 {
        while day + 7 <= limit {
            day += 7;
        }
    } else {
        day += 7 * (nth as u32 - 1);
    }
    day
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{format_local, parse_instant};

    #[test]
    fn berlin_crosses_dst_boundary() {
        let before = parse_instant("2024-03-31T00:59Z").unwrap();
        let after = parse_instant("2024-03-31T01:00Z").unwrap();
        assert_eq!(find("Europe/Berlin").unwrap().offset_at(before), 60);
        assert_eq!(find("Europe/Berlin").unwrap().offset_at(after), 120);
    }

    #[test]
    fn new_york_summer_and_winter() {
        let winter = parse_instant("2024-01-15T12:00Z").unwrap();
        let summer = parse_instant("2024-07-01T12:00Z").unwrap();
        assert_eq!(find("America/New_York").unwrap().offset_at(winter), -300);
        assert_eq!(find("America/New_York").unwrap().offset_at(summer), -240);
    }

    #[test]
    fn sydney_handles_southern_dst() {
        let jan = parse_instant("2024-01-15T00:00Z").unwrap();
        let jun = parse_instant("2024-06-01T00:00Z").unwrap();
        assert_eq!(find("Australia/Sydney").unwrap().offset_at(jan), 660);
        assert_eq!(find("Australia/Sydney").unwrap().offset_at(jun), 600);
    }

    #[test]
    fn tokyo_is_fixed() {
        let z = find("Asia/Tokyo").unwrap();
        assert_eq!(z.offset_at(parse_instant("2024-07-01T00:00Z").unwrap()), 540);
        assert_eq!(z.abbr_at(0), "JST");
    }

    #[test]
    fn formats_local_after_transition() {
        let z = find("Europe/Berlin").unwrap();
        let instant = parse_instant("2024-03-31T01:30Z").unwrap();
        assert_eq!(format_local(instant, z.offset_at(instant)), "2024-03-31T03:30:00+02:00");
    }
}
