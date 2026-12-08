//! What each command computes, independent of how it is printed. The CLI and the MCP server
//! both call these, so their answers are the same JSON.

use nepdate::{
    DateOrder, FiscalYear, Lang, LongDate, MonthOverflow, NepaliDate, NepaliDateRange, Separator,
};

use crate::error::CliError;
use crate::input::{Amount, ad_to_bs, parse_bs};
use crate::model::{
    Added, Calendar, Conversion, Day, DayDoc, DayList, Difference, Fiscal, Formatted, ListedDay,
    Month, Parsed, SCHEMA, iso, iso_ad, weekday,
};

pub(crate) fn day(date: NepaliDate) -> DayDoc {
    DayDoc {
        schema: SCHEMA,
        day: Day::of(date),
    }
}

pub(crate) fn to_ad(text: &str, lenient: bool) -> Result<Conversion, CliError> {
    parse_bs(text, lenient).map(|d| Conversion::new(text, d))
}

pub(crate) fn to_bs(text: &str) -> Result<Conversion, CliError> {
    ad_to_bs(text).map(|d| Conversion::new(text, d))
}

pub(crate) fn parse(text: &str, lenient: bool) -> Result<Parsed, CliError> {
    parse_bs(text, lenient).map(|d| Parsed {
        schema: SCHEMA,
        input: text.to_owned(),
        valid: true,
        bs: iso(d),
        ad: iso_ad(d),
    })
}

/// How `format` should write the date.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Style<'a> {
    Pattern(&'a str),
    Short {
        order: DateOrder,
        sep: Separator,
        pad: bool,
    },
    Long(LongDate),
}

pub(crate) fn format(date: NepaliDate, style: Style<'_>, lang: Lang) -> Formatted {
    let (pattern, text) = match style {
        Style::Pattern(p) => (Some(p.to_owned()), date.format_pattern(p, lang).to_string()),
        Style::Short { order, sep, pad } => (None, date.short(order, sep, pad, lang).to_string()),
        Style::Long(opts) => (None, date.long(opts, lang).to_string()),
    };
    Formatted {
        schema: SCHEMA,
        bs: iso(date),
        pattern,
        lang: lang_code(lang),
        text,
    }
}

pub(crate) fn lang_code(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "en",
        Lang::Ne => "ne",
    }
}

/// One month, or every month of `year` when `month` is `None`.
pub(crate) fn calendar(year: u16, month: Option<u8>) -> Result<Calendar, CliError> {
    let months = match month {
        Some(m) => vec![month_range(year, m)?],
        None => (1..=12)
            .map(|m| month_range(year, m))
            .collect::<Result<_, _>>()?,
    };
    Ok(Calendar {
        schema: SCHEMA,
        months: months.into_iter().map(Month::of).collect(),
    })
}

fn month_range(year: u16, month: u8) -> Result<NepaliDateRange, CliError> {
    NepaliDateRange::month(year, month)
        .map_err(|err| CliError::date(err, &format!("{year}-{month}")))
}

/// The part of `range` that has patro data, or an error naming the coverage.
fn covered(range: NepaliDateRange) -> Result<NepaliDateRange, CliError> {
    let coverage = nepdate_patro::coverage();
    range.intersect(coverage).ok_or_else(|| {
        CliError::no_data(format!(
            "no patro data for {} to {}; data covers {} to {}",
            iso(range.start()),
            iso(range.end()),
            iso(coverage.start()),
            iso(coverage.end())
        ))
    })
}

pub(crate) fn holidays(range: NepaliDateRange) -> Result<DayList, CliError> {
    let range = covered(range)?;
    let days = nepdate_patro::public_holidays()
        .skip_while(|d| *d < range.start())
        .take_while(|d| *d <= range.end())
        .map(ListedDay::of)
        .collect();
    Ok(list(range, days))
}

pub(crate) fn events(range: NepaliDateRange) -> Result<DayList, CliError> {
    let range = covered(range)?;
    let days = range
        .days()
        .filter(|d| nepdate_patro::info(*d).has_events())
        .map(ListedDay::of)
        .collect();
    Ok(list(range, days))
}

/// The next `count` public holidays on or after `from`.
pub(crate) fn next_holidays(from: NepaliDate, count: usize) -> Result<DayList, CliError> {
    let coverage = nepdate_patro::coverage();
    let days: Vec<ListedDay> = nepdate_patro::public_holidays()
        .skip_while(|d| *d < from)
        .take(count)
        .map(|d| ListedDay {
            days_away: Some(from.days_until(d)),
            ..ListedDay::of(d)
        })
        .collect();
    if days.is_empty() && count > 0 {
        return Err(CliError::no_data(format!(
            "no public holiday in the patro data after {}; data ends {}",
            iso(from),
            iso(coverage.end())
        )));
    }
    let to = days.last().map_or_else(|| iso(from), |d| d.bs.clone());
    Ok(DayList {
        schema: SCHEMA,
        from: iso(from),
        to,
        days,
    })
}

fn list(range: NepaliDateRange, days: Vec<ListedDay>) -> DayList {
    DayList {
        schema: SCHEMA,
        from: iso(range.start()),
        to: iso(range.end()),
        days,
    }
}

pub(crate) fn add(
    date: NepaliDate,
    amount: Amount,
    overflow: MonthOverflow,
) -> Result<Added, CliError> {
    let result = amount
        .apply(date, overflow)
        .map_err(|err| CliError::date(err, &amount.to_string()))?;
    Ok(Added {
        schema: SCHEMA,
        from: iso(date),
        amount: amount.to_string(),
        bs: iso(result),
        ad: iso_ad(result),
        weekday: weekday(result),
    })
}

pub(crate) fn diff(from: NepaliDate, to: NepaliDate) -> Difference {
    let d = from.diff(to);
    Difference {
        schema: SCHEMA,
        from: iso(from),
        to: iso(to),
        total_days: d.total_days,
        negative: d.negative,
        years: d.years,
        months: d.months,
        days: d.days,
    }
}

pub(crate) fn fiscal(fy: FiscalYear) -> Result<Fiscal, CliError> {
    Fiscal::of(fy).map_err(|err| CliError::date(err, &fy.start_year().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: u16, m: u8, d: u8) -> NepaliDate {
        NepaliDate::new(y, m, d).unwrap_or(NepaliDate::MIN)
    }

    #[test]
    fn patro_anchor() {
        let doc = day(date(2081, 1, 1));
        let events: Vec<_> = doc.day.patro.events.iter().map(|e| e.en).collect();
        assert_eq!(events, ["New Year", "Mesh Sankranti", "Bisket Jatra"]);
        assert!(doc.day.patro.public_holiday);
        assert_eq!(doc.day.patro.tithi.map(|t| t.en), Some("Panchami"));
    }

    #[test]
    fn outside_patro_data() {
        let doc = day(date(2070, 6, 15));
        assert!(!doc.day.patro.covered);
        assert!(doc.day.patro.tithi.is_none());
        let err = holidays(
            NepaliDateRange::year(2050).unwrap_or(NepaliDateRange::single(NepaliDate::MIN)),
        );
        assert_eq!(err.err().map(|e| e.exit), Some(crate::error::EXIT_NO_DATA));
    }

    #[test]
    fn add_clamps_by_default() -> Result<(), CliError> {
        let added = add(date(2081, 4, 32), Amount::Months(2), MonthOverflow::Clamp)?;
        assert_eq!(added.bs, "2081-06-30");
        let spilled = add(
            date(2081, 4, 32),
            Amount::Months(2),
            MonthOverflow::Overflow,
        )?;
        assert_eq!(spilled.bs, "2081-07-02");
        Ok(())
    }

    #[test]
    fn diff_direction() {
        let d = diff(date(2081, 4, 32), date(2081, 6, 1));
        assert_eq!(
            (d.total_days, d.years, d.months, d.days, d.negative),
            (32, 0, 1, 1, false)
        );
        assert!(diff(date(2081, 6, 1), date(2081, 4, 32)).negative);
    }

    #[test]
    fn next_holiday_counts_days() -> Result<(), CliError> {
        let list = next_holidays(date(2081, 1, 1), 2)?;
        assert_eq!(list.days.len(), 2);
        assert_eq!(list.days.first().and_then(|d| d.days_away), Some(0));
        Ok(())
    }
}
