//! Command handlers. Each computes with `ops` and prints through [`Output`], which holds the
//! writer, so a test can run a handler against memory. `main` handles `mcp` and `completions`,
//! which do not print answers.

mod bulk;
mod calendar;
mod date;

use std::io;

use serde::Serialize;

use crate::cli::{Command, Global};
use crate::error::CliError;
use crate::input::{ad_to_bs, parse_bs, today};
use crate::output::Output;

/// What a handler needs besides its own arguments.
pub(crate) struct Ctx<'a> {
    pub(crate) global: &'a Global,
}

impl Ctx<'_> {
    pub(crate) fn lenient(&self) -> bool {
        self.global.lenient
    }

    pub(crate) fn today(&self) -> Result<nepdate::NepaliDate, CliError> {
        today(self.global.tz.as_deref())
    }

    /// `text` parsed as a BS date, or today when it is `None`.
    pub(crate) fn date_or_today(
        &self,
        text: Option<&str>,
    ) -> Result<nepdate::NepaliDate, CliError> {
        match text {
            Some(text) => crate::input::parse_bs(text, self.lenient()),
            None => self.today(),
        }
    }
}

pub(crate) fn dispatch(
    command: Command,
    global: &Global,
    out: &mut Output,
) -> Result<u8, CliError> {
    let ctx = Ctx { global };
    let lenient = ctx.lenient();
    let stdin = &mut io::stdin().lock();
    match command {
        Command::Today => date::info(&ctx, out, None),
        Command::Info { date } => date::info(&ctx, out, date.as_deref()),
        Command::ToAd { dates } => {
            bulk::convert(out, &dates, stdin, |t| parse_bs(t, lenient), true)
        }
        Command::ToBs { dates } => bulk::convert(out, &dates, stdin, ad_to_bs, false),
        Command::Parse { texts } => bulk::convert_parsed(out, &texts, stdin, lenient, false),
        Command::Validate { dates, quiet: true } => bulk::validate_quiet(&dates, stdin, lenient),
        Command::Validate {
            dates,
            quiet: false,
        } => bulk::convert_parsed(out, &dates, stdin, lenient, true),
        format @ Command::Format { .. } => date::format(&ctx, out, format),
        Command::Cal {
            year,
            month,
            year_view,
        } => calendar::cal(&ctx, out, year, month, year_view),
        Command::Holidays { range } => calendar::holidays(&ctx, out, &range),
        Command::Events { range } => calendar::events(&ctx, out, &range),
        Command::Next { count, from } => calendar::next(&ctx, out, count, from.as_deref()),
        Command::Add {
            date,
            amount,
            overflow,
        } => date::add(&ctx, out, &date, amount, overflow),
        Command::Diff { from, to } => date::diff(&ctx, out, &from, to.as_deref()),
        Command::Fy { year, date } => date::fiscal(&ctx, out, year, date.as_deref()),
        Command::Ics {
            range,
            holidays_only,
        } => calendar::ics(&ctx, out, &range, holidays_only),
        Command::Completions { .. } | Command::Mcp => Ok(0),
    }
}

/// Prints `value` as JSON in the JSON modes, otherwise with `text`.
pub(crate) fn show<T: Serialize>(
    out: &mut Output,
    value: &T,
    text: impl FnOnce(&mut Output, &T) -> io::Result<()>,
) -> Result<u8, CliError> {
    if out.json() {
        out.value(value)?;
    } else {
        text(out, value)?;
    }
    Ok(0)
}
