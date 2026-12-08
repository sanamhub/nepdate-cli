//! Text output for people. JSON output is the model serialized; this is the other mode.

use std::fmt::Write as _;
use std::io;

use anstyle::Style;
use nepdate::{Lang, NepaliDate, Weekday};
use unicode_width::UnicodeWidthStr;

use crate::model::{Calendar, Day, DayList, Difference, Fiscal, ListedDay, Month, Name};
use crate::output::{DIM, HEAD, HOLIDAY, Output, SATURDAY, TODAY};

/// `2081-04-15` with digits in `lang`.
pub(crate) fn digits_iso(iso: &str, lang: Lang) -> String {
    match lang {
        Lang::En => iso.to_owned(),
        Lang::Ne => iso
            .chars()
            .map(|c| {
                c.to_digit(10)
                    .and_then(|d| char::from_u32(0x0966 + d))
                    .unwrap_or(c)
            })
            .collect(),
    }
}

fn names(list: &[Name], lang: Lang) -> String {
    let mut out = String::new();
    for (i, n) in list.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(n.get(lang));
    }
    out
}

pub(crate) fn day(out: &mut Output, d: &Day) -> io::Result<()> {
    let lang = out.lang;
    let yes_no = |b: bool| if b { "yes" } else { "no" };
    out.styled(HEAD, &digits_iso(&d.bs, lang))?;
    write!(out.w(), " BS  ")?;
    out.styled(
        HEAD,
        match lang {
            Lang::En => &d.long.en,
            Lang::Ne => &d.long.ne,
        },
    )?;
    writeln!(out.w())?;
    writeln!(out.w(), "{} AD", digits_iso(&d.ad, lang))?;
    let p = &d.patro;
    if p.covered {
        let tithi = p.tithi.map_or("-", |t| t.get(lang));
        writeln!(out.w(), "Tithi     {tithi}")?;
        write!(out.w(), "Holiday   ")?;
        if p.public_holiday {
            out.styled(HOLIDAY, "yes")?;
        } else {
            write!(out.w(), "{}", yes_no(false))?;
        }
        writeln!(out.w())?;
        if !p.events.is_empty() {
            writeln!(out.w(), "Events    {}", names(&p.events, lang))?;
        }
    } else {
        out.styled(DIM, "Patro     no data for this day")?;
        writeln!(out.w())?;
    }
    writeln!(
        out.w(),
        "Day       {} of {}, month has {} days",
        lang.digits(u32::from(d.day_of_year), 1),
        lang.digits(u32::from(d.year_length), 1),
        lang.digits(u32::from(d.month_length), 1)
    )?;
    writeln!(
        out.w(),
        "Fiscal    {} Q{}",
        digits_iso(&d.fiscal_year, lang),
        d.quarter
    )
}

pub(crate) fn list(out: &mut Output, l: &DayList) -> io::Result<()> {
    if l.days.is_empty() {
        out.styled(DIM, &format!("nothing from {} to {}", l.from, l.to))?;
        return writeln!(out.w());
    }
    for d in &l.days {
        listed(out, d)?;
    }
    Ok(())
}

fn listed(out: &mut Output, d: &ListedDay) -> io::Result<()> {
    let lang = out.lang;
    let style = if d.public_holiday {
        HOLIDAY
    } else {
        Style::new()
    };
    out.styled(style, &digits_iso(&d.bs, lang))?;
    write!(out.w(), "  {}  ", digits_iso(&d.ad, lang))?;
    let wd = d.weekday.get(lang);
    let wd_short: String = match lang {
        Lang::En => wd.chars().take(3).collect(),
        Lang::Ne => wd.to_owned(),
    };
    write!(
        out.w(),
        "{}",
        pad(&wd_short, if lang == Lang::En { 3 } else { 8 })
    )?;
    if let Some(days) = d.days_away {
        let when = match days {
            0 => "today".to_owned(),
            1 => "tomorrow".to_owned(),
            n => format!("in {n} days"),
        };
        write!(out.w(), "  {}", pad(&when, 12))?;
    }
    writeln!(out.w(), "  {}", names(&d.events, lang))
}

fn pad(text: &str, width: usize) -> String {
    let w = UnicodeWidthStr::width(text);
    let mut s = text.to_owned();
    s.extend(std::iter::repeat_n(' ', width.saturating_sub(w)));
    s
}

/// One rendered line with its visible width tracked separately from colour codes.
#[derive(Default, Clone)]
struct Line {
    text: String,
    width: usize,
}

impl Line {
    fn push(&mut self, s: &str, style: Style, color: bool) {
        if color && style != Style::new() {
            let _ = write!(self.text, "{style}{s}{style:#}");
        } else {
            self.text.push_str(s);
        }
        self.width += UnicodeWidthStr::width(s);
    }

    fn pad_to(&mut self, width: usize) {
        while self.width < width {
            self.text.push(' ');
            self.width += 1;
        }
    }
}

/// Grid headings. Nepali uses the first syllable, as printed calendars do: each is one column
/// wide, so the grid lines up the same way in both languages.
const NE_HEADS: [&str; 7] = ["आ", "सो", "मं", "बु", "बि", "शु", "श"];

fn weekday_heads(lang: Lang) -> Vec<&'static str> {
    match lang {
        Lang::En => Weekday::ALL
            .iter()
            .map(|w| &w.short_name(Lang::En)[..2])
            .collect(),
        Lang::Ne => NE_HEADS.to_vec(),
    }
}

/// Lines of one month grid, each exactly `7 * cell` columns wide.
fn month_lines(m: &Month, lang: Lang, color: bool, today: Option<NepaliDate>) -> Vec<Line> {
    let heads = weekday_heads(lang);
    let cell = heads
        .iter()
        .map(|h| UnicodeWidthStr::width(*h))
        .max()
        .unwrap_or(2)
        .max(3)
        + 1;
    let width = 7 * cell;
    let mut lines = Vec::new();

    let title = format!("{} {}", m.name.get(lang), lang.digits(u32::from(m.year), 4));
    let mut head = Line::default();
    let left = width.saturating_sub(UnicodeWidthStr::width(title.as_str())) / 2;
    head.pad_to(left);
    head.push(&title, HEAD, color);
    head.pad_to(width);
    lines.push(head);

    let mut wd = Line::default();
    for (i, h) in heads.iter().enumerate() {
        let style = if i == 6 { SATURDAY } else { DIM };
        wd.pad_to((i + 1) * cell - UnicodeWidthStr::width(*h) - 1);
        wd.push(h, style, color);
    }
    wd.pad_to(width);
    lines.push(wd);

    let mut row = Line::default();
    row.pad_to(usize::from(m.first_weekday) * cell);
    for d in &m.days {
        let num = lang.digits(u32::from(d.day), 1).to_string();
        let mut style = if d.public_holiday {
            HOLIDAY
        } else if d.weekday == 6 {
            SATURDAY
        } else {
            Style::new()
        };
        let is_today = today
            .is_some_and(|t| t.year() == m.year && t.month_number() == m.month && t.day() == d.day);
        if is_today {
            style = style.effects(style.get_effects() | TODAY.get_effects());
        }
        let col = usize::from(d.weekday);
        row.pad_to((col + 1) * cell - UnicodeWidthStr::width(num.as_str()) - 1);
        row.push(&num, style, color);
        // Without colour a holiday or today keeps a visible mark in the gap after the number.
        let mark = match (color, d.public_holiday, is_today) {
            (true, _, _) | (false, false, false) => " ",
            (false, _, true) => "<",
            (false, true, false) => "*",
        };
        row.push(mark, Style::new(), false);
        if col == 6 {
            row.pad_to(width);
            lines.push(std::mem::take(&mut row));
        }
    }
    if row.width > 0 {
        row.pad_to(width);
        lines.push(row);
    }
    // Every month gets six week rows, so months side by side line up.
    while lines.len() < 8 {
        let mut blank = Line::default();
        blank.pad_to(width);
        lines.push(blank);
    }
    lines
}

pub(crate) fn calendar(
    out: &mut Output,
    cal: &Calendar,
    today: Option<NepaliDate>,
) -> io::Result<()> {
    let (lang, color) = (out.lang, out.color);
    if let [m] = cal.months.as_slice() {
        for line in month_lines(m, lang, color, today) {
            writeln!(out.w(), "{}", line.text.trim_end())?;
        }
        let ad = format!(
            "{} to {}",
            digits_iso(&m.span.from_ad, lang),
            digits_iso(&m.span.to_ad, lang)
        );
        out.styled(DIM, &format!("AD {ad}"))?;
        writeln!(out.w())?;
        for d in m.days.iter().filter(|d| d.public_holiday) {
            let num = lang.digits(u32::from(d.day), 2).to_string();
            out.styled(HOLIDAY, &num)?;
            writeln!(out.w(), "  {}", names(&d.events, lang))?;
        }
        return Ok(());
    }
    for chunk in cal.months.chunks(3) {
        let blocks: Vec<Vec<Line>> = chunk
            .iter()
            .map(|m| month_lines(m, lang, color, today))
            .collect();
        let rows = blocks.iter().map(Vec::len).max().unwrap_or(0);
        for r in 0..rows {
            let mut line = String::new();
            for (i, b) in blocks.iter().enumerate() {
                if i > 0 {
                    line.push_str("  ");
                }
                if let Some(l) = b.get(r) {
                    line.push_str(&l.text);
                }
            }
            writeln!(out.w(), "{}", line.trim_end())?;
        }
    }
    Ok(())
}

pub(crate) fn difference(out: &mut Output, d: &Difference) -> io::Result<()> {
    let sign = if d.negative { "-" } else { "" };
    let mut parts = Vec::new();
    for (n, unit) in [
        (u32::from(d.years), "year"),
        (u32::from(d.months), "month"),
        (u32::from(d.days), "day"),
    ] {
        if n > 0 {
            parts.push(format!("{n} {unit}{}", if n == 1 { "" } else { "s" }));
        }
    }
    let split = if parts.is_empty() {
        "same day".to_owned()
    } else {
        parts.join(" ")
    };
    writeln!(out.w(), "{} days ({sign}{split})", d.total_days)
}

pub(crate) fn fiscal(out: &mut Output, f: &Fiscal) -> io::Result<()> {
    let lang = out.lang;
    let label = match lang {
        Lang::En => &f.label.en,
        Lang::Ne => &f.label.ne,
    };
    out.styled(HEAD, &format!("Fiscal year {label}"))?;
    writeln!(
        out.w(),
        "  {} to {} ({} days)",
        digits_iso(&f.span.from, lang),
        digits_iso(&f.span.to, lang),
        f.span.day_count
    )?;
    for q in &f.quarters {
        writeln!(
            out.w(),
            "Q{}  {} to {}  AD {} to {}",
            q.quarter,
            digits_iso(&q.span.from, lang),
            digits_iso(&q.span.to, lang),
            q.span.from_ad,
            q.span.to_ad
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nepali_digits() {
        assert_eq!(digits_iso("2081-04-15", Lang::Ne), "२०८१-०४-१५");
        assert_eq!(digits_iso("2081-04-15", Lang::En), "2081-04-15");
    }

    #[test]
    fn month_grid_is_rectangular() {
        let range = nepdate::NepaliDateRange::month(2081, 4)
            .unwrap_or(nepdate::NepaliDateRange::single(NepaliDate::MIN));
        let m = Month::of(range);
        for lang in [Lang::En, Lang::Ne] {
            let lines = month_lines(&m, lang, false, None);
            let w = lines.first().map_or(0, |l| l.width);
            assert!(lines.iter().all(|l| l.width == w));
            assert_eq!(lines.len(), 8);
        }
    }
}
