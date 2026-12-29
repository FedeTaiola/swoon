//! Days counted in the search: `24/12 - oggi`, `oggi + 90`, `1/3/2027 - 1`. A plain `24/12 - 1/1` stays a sum:
//! one side has to say "today" or a year.
use crate::date::Date;

#[derive(Debug, PartialEq)]
pub enum Count {
    /// `n` days from the earlier side to the later one; fewer than none when it is gone.
    Days { from: Date, to: Date, n: i64 },
    Day(Date),
}

/// A day, and whether it can only be a day.
fn day(s: &str, today: Date) -> Option<(Date, bool)> {
    match s {
        "oggi" | "today" => return Some((today, true)),
        "domani" | "tomorrow" => return Some((today.add(1), true)),
        "ieri" | "yesterday" => return Some((today.add(-1), true)),
        _ => {}
    }
    let mut p = s.split('/');
    let (d, m, y) = (p.next()?, p.next()?, p.next());
    let n = |v: &str| (!v.is_empty() && v.len() <= 4 && v.bytes().all(|b| b.is_ascii_digit())).then(|| v.parse::<i32>().ok()).flatten();
    let year = match y {
        Some(y) => n(y).filter(|_| y.len() == 2 || y.len() == 4).map(|y| if y < 100 { 2000 + y } else { y })?,
        None => today.y,
    };
    let (d, m) = (n(d)?, n(m)?);
    if p.next().is_some() || !(1..=12).contains(&m) || d < 1 || d > Date::new(year, m as u8, 1).month_len() as i32 {
        return None;
    }
    Some((Date::new(year, m as u8, d as u8), y.is_some()))
}

pub fn eval(q: &str, today: Date) -> Option<Count> {
    let q: String = q.to_lowercase().split_whitespace().collect();
    let at = q.find(['+', '-'])?;
    let (from, sure) = day(&q[..at], today)?;
    let (sign, rest) = (if &q[at..=at] == "+" { 1 } else { -1 }, &q[at + 1..]);
    if let Some((to, other)) = day(rest, today) {
        return (sign < 0 && (sure || other)).then(|| Count::Days { from: to, to: from, n: from.days() - to.days() });
    }
    let n = ["giorni", "giorno", "days", "day", "gg", "g"].iter().find_map(|u| rest.strip_suffix(u)).unwrap_or(rest);
    // A hundred years either way.
    let n: i64 = n.parse().ok().filter(|n| (0..=36_525).contains(n) && sure)?;
    Some(Count::Day(from.add(sign * n)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_days() {
        let t = Date::new(2026, 12, 29);
        let days = |q| eval(q, t);
        let n = |q| match eval(q, t) {
            Some(Count::Days { n, .. }) => n,
            _ => panic!("{q}"),
        };
        assert_eq!(days("31/12 - oggi"), Some(Count::Days { from: t, to: t.add(2), n: 2 }));
        assert_eq!(n("oggi - 24/12"), 5);
        assert_eq!(n("24/12/2027 - oggi"), 360);
        assert_eq!(n("1/1/27 - 31/12"), 1);
        assert_eq!(days("oggi + 90"), Some(Count::Day(t.add(90))));
        assert_eq!(days("Oggi-1"), Some(Count::Day(t.add(-1))));
        assert_eq!(days("1/3/2027 + 2 giorni"), Some(Count::Day(Date::new(2027, 3, 3))));
        for no in ["24/12 - 1/1", "24/12 - 1", "10 - 2", "31/2/2027 - oggi", "oggi + ", "oggi + oggi", "oggi + 999999999", "oggi", "a-b"] {
            assert_eq!(days(no), None, "{no}");
        }
    }
}
