//! `cal`, `holidays`, `events`, `next` and `ics`: answers over a range of days.

use nepdate::{NepaliDate, NepaliDateRange};

use super::{Ctx, show};
use crate::error::CliError;
use crate::input::{RangeArgs, parse_month};
use crate::model::{self, DayList, ListedLine, SCHEMA};
use crate::output::{Mode, Output};
use crate::{ics as ical, ops, render};

pub(super) fn cal(
    ctx: &Ctx<'_>,
    out: &mut Output,
    year: Option<u16>,
    month: Option<u8>,
    year_view: bool,
) -> Result<u8, CliError> {
    let t = ctx.today()?;
    let (year, month) = match (year, month) {
        (None, None) if year_view => (t.year(), None),
        (None, None) => (t.year(), Some(t.month_number())),
        // `cal 4` is a month of this year, as `cal 2081` is a year.
        (Some(y @ 1..=12), None) if !year_view => (t.year(), u8::try_from(y).ok()),
        (Some(y), m) => (y, m),
        (None, Some(_)) => {
            return Err(CliError::usage(
                "a month needs a year: nepdate cal YEAR MONTH",
            ));
        }
    };
    let cal = ops::calendar(year, month)?;
    show(out, &cal, |out, cal| render::calendar(out, cal, Some(t)))
}

fn this_year(t: NepaliDate) -> Result<NepaliDateRange, CliError> {
    NepaliDateRange::year(t.year()).map_err(|e| CliError::date(e, "today"))
}

fn this_month(t: NepaliDate) -> Result<NepaliDateRange, CliError> {
    parse_month(&format!("{}-{}", t.year(), t.month_number()))
}

pub(super) fn holidays(ctx: &Ctx<'_>, out: &mut Output, range: &RangeArgs) -> Result<u8, CliError> {
    let t = ctx.today()?;
    let list = ops::holidays(range.resolve(t, ctx.lenient(), this_year(t)?)?)?;
    show_list(out, &list)
}

pub(super) fn events(ctx: &Ctx<'_>, out: &mut Output, range: &RangeArgs) -> Result<u8, CliError> {
    let t = ctx.today()?;
    let list = ops::events(range.resolve(t, ctx.lenient(), this_month(t)?)?)?;
    show_list(out, &list)
}

pub(super) fn next(
    ctx: &Ctx<'_>,
    out: &mut Output,
    count: usize,
    from: Option<&str>,
) -> Result<u8, CliError> {
    show_list(out, &ops::next_holidays(ctx.date_or_today(from)?, count)?)
}

/// Lists print one JSON value, one NDJSON line per day, or a table.
fn show_list(out: &mut Output, list: &DayList) -> Result<u8, CliError> {
    match out.mode {
        Mode::Json => out.value(list)?,
        Mode::Ndjson => {
            for day in &list.days {
                out.value(&ListedLine {
                    schema: SCHEMA,
                    day,
                })?;
            }
        }
        Mode::Text => render::list(out, list)?,
    }
    Ok(0)
}

pub(super) fn ics(
    ctx: &Ctx<'_>,
    out: &mut Output,
    range: &RangeArgs,
    holidays_only: bool,
) -> Result<u8, CliError> {
    let t = ctx.today()?;
    let range = range.resolve(t, ctx.lenient(), this_year(t)?)?;
    let coverage = nepdate_patro::coverage();
    let Some(range) = range.intersect(coverage) else {
        return Err(CliError::no_data(format!(
            "no patro data for this range; data covers {} to {}",
            model::iso(coverage.start()),
            model::iso(coverage.end())
        )));
    };
    ical::write(out.w(), range, holidays_only)?;
    Ok(0)
}
