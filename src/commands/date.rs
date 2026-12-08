//! `today`, `info`, `format`, `add`, `diff` and `fy`: one date in, one answer out.

use nepdate::{DateOrder, FiscalYear, LongDate, MonthOverflow, Separator};

use super::{Ctx, show};
use crate::cli::{Command, OrderArg, OverflowArg, SepArg};
use crate::error::CliError;
use crate::input::{Amount, parse_bs};
use crate::output::Output;
use crate::{ops, render};

pub(super) fn info(ctx: &Ctx<'_>, out: &mut Output, date: Option<&str>) -> Result<u8, CliError> {
    let doc = ops::day(ctx.date_or_today(date)?);
    show(out, &doc, |out, doc| render::day(out, &doc.day))
}

pub(super) fn format(ctx: &Ctx<'_>, out: &mut Output, command: Command) -> Result<u8, CliError> {
    let Command::Format {
        date,
        pattern,
        short,
        long,
        order,
        sep,
        no_pad,
        weekday,
        no_year,
    } = command
    else {
        return Ok(0);
    };
    let date = parse_bs(&date, ctx.lenient())?;
    let style = if short {
        ops::Style::Short {
            order: order_of(order),
            sep: sep_of(sep),
            pad: !no_pad,
        }
    } else if long {
        ops::Style::Long(LongDate {
            weekday,
            year: !no_year,
            pad: !no_pad,
        })
    } else {
        ops::Style::Pattern(pattern.as_deref().unwrap_or(""))
    };
    let formatted = ops::format(date, style, out.lang);
    show(out, &formatted, |out, f| writeln!(out.w(), "{}", f.text))
}

pub(super) fn add(
    ctx: &Ctx<'_>,
    out: &mut Output,
    date: &str,
    amount: Amount,
    overflow: OverflowArg,
) -> Result<u8, CliError> {
    let overflow = match overflow {
        OverflowArg::Clamp => MonthOverflow::Clamp,
        OverflowArg::Overflow => MonthOverflow::Overflow,
    };
    let added = ops::add(parse_bs(date, ctx.lenient())?, amount, overflow)?;
    show(out, &added, |out, a| {
        let text = render::digits_iso(&a.bs, out.lang);
        writeln!(out.w(), "{text}")
    })
}

pub(super) fn diff(
    ctx: &Ctx<'_>,
    out: &mut Output,
    from: &str,
    to: Option<&str>,
) -> Result<u8, CliError> {
    let from = parse_bs(from, ctx.lenient())?;
    let d = ops::diff(from, ctx.date_or_today(to)?);
    show(out, &d, render::difference)
}

pub(super) fn fiscal(
    ctx: &Ctx<'_>,
    out: &mut Output,
    year: Option<u16>,
    date: Option<&str>,
) -> Result<u8, CliError> {
    let fy = match year {
        Some(y) => FiscalYear::new(y),
        None => ctx.date_or_today(date)?.fiscal_year(),
    };
    show(out, &ops::fiscal(fy)?, render::fiscal)
}

fn order_of(o: OrderArg) -> DateOrder {
    match o {
        OrderArg::Ymd => DateOrder::Ymd,
        OrderArg::Ydm => DateOrder::Ydm,
        OrderArg::Myd => DateOrder::Myd,
        OrderArg::Mdy => DateOrder::Mdy,
        OrderArg::Dym => DateOrder::Dym,
        OrderArg::Dmy => DateOrder::Dmy,
    }
}

fn sep_of(s: SepArg) -> Separator {
    match s {
        SepArg::Slash => Separator::Slash,
        SepArg::Backslash => Separator::Backslash,
        SepArg::Dot => Separator::Dot,
        SepArg::Underscore => Separator::Underscore,
        SepArg::Dash => Separator::Dash,
        SepArg::Space => Separator::Space,
    }
}
