//! iCalendar (RFC 5545) output: one all-day `VEVENT` per BS day with events or a holiday.
//! The output is deterministic (no clock in `DTSTAMP`), so a file regenerated for the same range
//! is byte for byte the same and calendar apps see no changes.

use std::fmt::Write as _;
use std::io::{self, Write};

use nepdate::{Lang, NepaliDate, NepaliDateRange};

use crate::model::iso;

pub(crate) fn write(
    out: &mut dyn Write,
    range: NepaliDateRange,
    holidays_only: bool,
) -> io::Result<usize> {
    line(out, "BEGIN:VCALENDAR")?;
    line(out, "VERSION:2.0")?;
    line(
        out,
        concat!(
            "PRODID:-//nepdate//nepdate ",
            env!("CARGO_PKG_VERSION"),
            "//EN"
        ),
    )?;
    line(out, "CALSCALE:GREGORIAN")?;
    line(out, "METHOD:PUBLISH")?;
    let name = if holidays_only {
        "Nepal public holidays"
    } else {
        "Nepal holidays and events"
    };
    line(out, &format!("X-WR-CALNAME:{name}"))?;
    let mut count = 0;
    for date in range.days() {
        let info = nepdate_patro::info(date);
        let holiday = info.is_public_holiday();
        if !(holiday || (!holidays_only && info.has_events())) {
            continue;
        }
        event(out, date, info)?;
        count += 1;
    }
    line(out, "END:VCALENDAR")?;
    Ok(count)
}

fn event(
    out: &mut dyn Write,
    date: NepaliDate,
    info: nepdate_patro::CalendarInfo,
) -> io::Result<()> {
    let ad = date.to_gregorian();
    let next = date.succ().map_or(ad, NepaliDate::to_gregorian);
    let compact =
        |g: nepdate::GregorianDate| format!("{:04}{:02}{:02}", g.year(), g.month(), g.day());
    let en: Vec<&str> = info.events().map(|e| e.name(Lang::En)).collect();
    let ne: Vec<&str> = info.events().map(|e| e.name(Lang::Ne)).collect();
    let summary = if en.is_empty() {
        "Public holiday".to_owned()
    } else {
        en.join(", ")
    };
    let mut description = format!("BS {}", iso(date));
    if let Some(t) = info.tithi() {
        let _ = write!(
            description,
            "\nTithi: {} ({})",
            t.name(Lang::En),
            t.name(Lang::Ne)
        );
    }
    if info.is_public_holiday() {
        description.push_str("\nPublic holiday");
    }
    if !ne.is_empty() {
        description.push('\n');
        description.push_str(&ne.join(", "));
    }

    line(out, "BEGIN:VEVENT")?;
    line(out, &format!("UID:bs-{}@nepdate.com", date.to_ymd_int()))?;
    line(out, &format!("DTSTAMP:{}T000000Z", compact(ad)))?;
    line(out, &format!("DTSTART;VALUE=DATE:{}", compact(ad)))?;
    // DTEND is exclusive; at the last supported day there is no next BS day, so the event
    // has no end and calendars treat it as one day.
    if next != ad {
        line(out, &format!("DTEND;VALUE=DATE:{}", compact(next)))?;
    }
    line(out, &format!("SUMMARY:{}", escape(&summary)))?;
    line(out, &format!("DESCRIPTION:{}", escape(&description)))?;
    if info.is_public_holiday() {
        line(out, "CATEGORIES:Public holiday")?;
    }
    line(out, "TRANSP:TRANSPARENT")?;
    line(out, "END:VEVENT")
}

/// Escapes a TEXT value (RFC 5545 §3.3.11).
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            _ => out.push(c),
        }
    }
    out
}

/// Writes one content line, folded at 75 octets without splitting a UTF-8 character
/// (RFC 5545 §3.1), with CRLF endings.
fn line(out: &mut dyn Write, text: &str) -> io::Result<()> {
    let mut start = 0;
    let mut limit = 75;
    while text.len() - start > limit {
        let mut end = start + limit;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        out.write_all(&text.as_bytes()[start..end])?;
        out.write_all(b"\r\n ")?;
        start = end;
        // A continuation line starts with the space, which counts toward its 75 octets.
        limit = 74;
    }
    out.write_all(&text.as_bytes()[start..])?;
    out.write_all(b"\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_text() {
        assert_eq!(escape("a,b;c\\d\ne"), "a\\,b\\;c\\\\d\\ne");
    }

    #[test]
    fn folds_long_lines_on_char_boundaries() -> io::Result<()> {
        let text = format!("SUMMARY:{}", "नयाँ वर्ष ".repeat(10));
        let mut buf = Vec::new();
        line(&mut buf, &text)?;
        let s = String::from_utf8(buf).map_err(io::Error::other)?;
        for part in s.split("\r\n").filter(|p| !p.is_empty()) {
            assert!(part.len() <= 75, "{} octets", part.len());
        }
        assert_eq!(
            s.replace("\r\n ", "").strip_suffix("\r\n"),
            Some(text.as_str())
        );
        Ok(())
    }

    #[test]
    fn new_year_2081() -> io::Result<()> {
        let day = NepaliDate::new(2081, 1, 1).map_err(io::Error::other)?;
        let mut buf = Vec::new();
        let n = write(&mut buf, NepaliDateRange::single(day), false)?;
        let s = String::from_utf8(buf).map_err(io::Error::other)?;
        assert_eq!(n, 1);
        assert!(s.contains("DTSTART;VALUE=DATE:20240413\r\n"));
        assert!(s.contains("DTEND;VALUE=DATE:20240414\r\n"));
        assert!(s.contains("SUMMARY:New Year\\, Mesh Sankranti\\, Bisket Jatra\r\n"));
        Ok(())
    }
}
