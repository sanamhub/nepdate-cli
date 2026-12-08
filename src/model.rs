//! JSON schema 1. Every struct here is part of the public interface (docs/json.md): fields may
//! be added, never renamed or removed, within a schema version.

use nepdate::{FiscalYear, Lang, LongDate, NepaliDate, Quarter};
use serde::Serialize;

pub(crate) const SCHEMA: u8 = 1;

/// A name in both languages.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub(crate) struct Name {
    pub(crate) en: &'static str,
    pub(crate) ne: &'static str,
}

impl Name {
    pub(crate) fn of(f: impl Fn(Lang) -> &'static str) -> Self {
        Self {
            en: f(Lang::En),
            ne: f(Lang::Ne),
        }
    }

    pub(crate) fn get(self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => self.en,
            Lang::Ne => self.ne,
        }
    }
}

/// Text in both languages that the formatter builds (long dates, labels).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub(crate) struct Text {
    pub(crate) en: String,
    pub(crate) ne: String,
}

/// ISO form of a BS date, `2081-04-15`, the same string as the library's serde form.
pub(crate) fn iso(date: NepaliDate) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        date.year(),
        date.month_number(),
        date.day()
    )
}

pub(crate) fn iso_ad(date: NepaliDate) -> String {
    date.to_gregorian().to_string()
}

/// One BS to AD (or AD to BS) answer.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Conversion {
    pub(crate) schema: u8,
    pub(crate) input: String,
    pub(crate) bs: String,
    pub(crate) ad: String,
    pub(crate) weekday: Name,
}

impl Conversion {
    pub(crate) fn new(input: &str, date: NepaliDate) -> Self {
        Self {
            schema: SCHEMA,
            input: input.to_owned(),
            bs: iso(date),
            ad: iso_ad(date),
            weekday: weekday(date),
        }
    }
}

pub(crate) fn weekday(date: NepaliDate) -> Name {
    let w = date.weekday();
    Name::of(|l| w.name(l))
}

/// What the patro data says about a day.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Patro {
    /// False when the day is outside the patro data; the other fields are then empty.
    pub(crate) covered: bool,
    pub(crate) tithi: Option<Name>,
    pub(crate) public_holiday: bool,
    pub(crate) events: Vec<Name>,
}

impl Patro {
    pub(crate) fn of(date: NepaliDate) -> Self {
        let info = nepdate_patro::info(date);
        Self {
            covered: nepdate_patro::coverage().contains(date),
            tithi: info.tithi().map(|t| Name::of(|l| t.name(l))),
            public_holiday: info.is_public_holiday(),
            events: info.events().map(|e| Name::of(|l| e.name(l))).collect(),
        }
    }
}

/// Everything about one BS day.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Day {
    pub(crate) bs: String,
    pub(crate) ad: String,
    pub(crate) year: u16,
    pub(crate) month: u8,
    pub(crate) day: u8,
    pub(crate) month_name: Name,
    pub(crate) weekday: Name,
    pub(crate) long: Text,
    pub(crate) day_of_year: u16,
    pub(crate) month_length: u8,
    pub(crate) year_length: u16,
    pub(crate) fiscal_year: String,
    pub(crate) quarter: u8,
    pub(crate) patro: Patro,
}

impl Day {
    pub(crate) fn of(date: NepaliDate) -> Self {
        let month = date.month();
        // The spec's long form with the weekday, so `long` matches the golden vectors.
        let long = LongDate {
            weekday: true,
            ..LongDate::default()
        };
        Self {
            bs: iso(date),
            ad: iso_ad(date),
            year: date.year(),
            month: date.month_number(),
            day: date.day(),
            month_name: Name::of(|l| month.name(l)),
            weekday: weekday(date),
            long: Text {
                en: date.long(long, Lang::En).to_string(),
                ne: date.long(long, Lang::Ne).to_string(),
            },
            day_of_year: date.day_of_year(),
            month_length: date.month_length(),
            year_length: date.year_length(),
            fiscal_year: date.fiscal_year().label(Lang::En).to_string(),
            quarter: quarter_number(date.quarter()),
            patro: Patro::of(date),
        }
    }
}

/// `info` and `today` output: a day with the schema number.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DayDoc {
    pub(crate) schema: u8,
    #[serde(flatten)]
    pub(crate) day: Day,
}

pub(crate) fn quarter_number(q: Quarter) -> u8 {
    match q {
        Quarter::Q1 => 1,
        Quarter::Q2 => 2,
        Quarter::Q3 => 3,
        Quarter::Q4 => 4,
    }
}

/// A day in a list of holidays or events.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ListedDay {
    pub(crate) bs: String,
    pub(crate) ad: String,
    pub(crate) weekday: Name,
    pub(crate) public_holiday: bool,
    pub(crate) tithi: Option<Name>,
    pub(crate) events: Vec<Name>,
    /// Days from today; negative in the past. Present only where "today" matters (`next`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) days_away: Option<i32>,
}

impl ListedDay {
    pub(crate) fn of(date: NepaliDate) -> Self {
        let patro = Patro::of(date);
        Self {
            bs: iso(date),
            ad: iso_ad(date),
            weekday: weekday(date),
            public_holiday: patro.public_holiday,
            tithi: patro.tithi,
            events: patro.events,
            days_away: None,
        }
    }
}

/// A list of days over a range (`holidays`, `events`, `next`).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DayList {
    pub(crate) schema: u8,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) days: Vec<ListedDay>,
}

/// One line of `--ndjson` list output.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ListedLine<'a> {
    pub(crate) schema: u8,
    #[serde(flatten)]
    pub(crate) day: &'a ListedDay,
}

/// `format` output.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Formatted {
    pub(crate) schema: u8,
    pub(crate) bs: String,
    pub(crate) pattern: Option<String>,
    pub(crate) lang: &'static str,
    pub(crate) text: String,
}

/// `parse` and `validate` output for one input.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Parsed {
    pub(crate) schema: u8,
    pub(crate) input: String,
    pub(crate) valid: bool,
    pub(crate) bs: String,
    pub(crate) ad: String,
}

/// `add` output.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Added {
    pub(crate) schema: u8,
    pub(crate) from: String,
    pub(crate) amount: String,
    pub(crate) bs: String,
    pub(crate) ad: String,
    pub(crate) weekday: Name,
}

/// `diff` output, the library's `DateDiff` of `to - from`: `total_days` is signed, and
/// `years`, `months`, `days` split its absolute value (clamped month overflow).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Difference {
    pub(crate) schema: u8,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) total_days: i32,
    pub(crate) negative: bool,
    pub(crate) years: u16,
    pub(crate) months: u8,
    pub(crate) days: u8,
}

/// A BS range in JSON.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Span {
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) from_ad: String,
    pub(crate) to_ad: String,
    pub(crate) day_count: u32,
}

impl Span {
    pub(crate) fn of(range: nepdate::NepaliDateRange) -> Self {
        Self {
            from: iso(range.start()),
            to: iso(range.end()),
            from_ad: iso_ad(range.start()),
            to_ad: iso_ad(range.end()),
            day_count: range.len(),
        }
    }
}

/// `fy` output.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Fiscal {
    pub(crate) schema: u8,
    pub(crate) fiscal_year: String,
    pub(crate) label: Text,
    pub(crate) start_year: u16,
    #[serde(flatten)]
    pub(crate) span: Span,
    pub(crate) quarters: Vec<FiscalQuarter>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct FiscalQuarter {
    pub(crate) quarter: u8,
    #[serde(flatten)]
    pub(crate) span: Span,
}

impl Fiscal {
    pub(crate) fn of(fy: FiscalYear) -> Result<Self, nepdate::Error> {
        let quarters = [Quarter::Q1, Quarter::Q2, Quarter::Q3, Quarter::Q4]
            .into_iter()
            .map(|q| {
                fy.quarter_range(q).map(|r| FiscalQuarter {
                    quarter: quarter_number(q),
                    span: Span::of(r),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            schema: SCHEMA,
            fiscal_year: fy.label(Lang::En).to_string(),
            label: Text {
                en: fy.label(Lang::En).to_string(),
                ne: fy.label(Lang::Ne).to_string(),
            },
            start_year: fy.start_year(),
            span: Span::of(fy.range()?),
            quarters,
        })
    }
}

/// `cal` output: one month.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Month {
    pub(crate) year: u16,
    pub(crate) month: u8,
    pub(crate) name: Name,
    #[serde(flatten)]
    pub(crate) span: Span,
    /// Weekday of the first day, 0 = Sunday.
    pub(crate) first_weekday: u8,
    pub(crate) days: Vec<MonthDay>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct MonthDay {
    pub(crate) day: u8,
    pub(crate) ad: String,
    pub(crate) weekday: u8,
    pub(crate) public_holiday: bool,
    pub(crate) tithi: Option<Name>,
    pub(crate) events: Vec<Name>,
}

impl Month {
    pub(crate) fn of(range: nepdate::NepaliDateRange) -> Self {
        let first = range.start();
        let month = first.month();
        Self {
            year: first.year(),
            month: first.month_number(),
            name: Name::of(|l| month.name(l)),
            span: Span::of(range),
            first_weekday: first.weekday().index_from_sunday(),
            days: range
                .days()
                .map(|d| {
                    let patro = Patro::of(d);
                    MonthDay {
                        day: d.day(),
                        ad: iso_ad(d),
                        weekday: d.weekday().index_from_sunday(),
                        public_holiday: patro.public_holiday,
                        tithi: patro.tithi,
                        events: patro.events,
                    }
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Calendar {
    pub(crate) schema: u8,
    pub(crate) months: Vec<Month>,
}

/// Error object, on stderr for single answers and in the stream for bulk lines.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ErrorDoc<'a> {
    pub(crate) schema: u8,
    pub(crate) error: ErrorBody<'a>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct ErrorBody<'a> {
    pub(crate) code: &'a str,
    pub(crate) message: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) input: Option<&'a str>,
}

impl<'a> ErrorDoc<'a> {
    pub(crate) fn of(err: &'a crate::error::CliError) -> Self {
        Self {
            schema: SCHEMA,
            error: ErrorBody {
                code: err.code,
                message: &err.message,
                input: err.input.as_deref(),
            },
        }
    }
}
