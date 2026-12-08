//! Reading dates, amounts and ranges from arguments.

use jiff::tz::TimeZone;
use nepdate::{GregorianDate, MonthOverflow, NepaliDate, NepaliDateRange};

use crate::error::CliError;

/// Environment variable that fixes "today" to a BS date, for reproducible scripts and tests.
pub(crate) const TODAY_ENV: &str = "NEPDATE_TODAY";

/// Parses a BS date with the library's strict or lenient parser.
/// The text goes to the library as given: it already accepts surrounding spaces.
pub(crate) fn parse_bs(text: &str, lenient: bool) -> Result<NepaliDate, CliError> {
    let parsed = if lenient {
        NepaliDate::try_parse_lenient(text)
    } else {
        NepaliDate::try_parse(text)
    };
    parsed.map_err(|err| CliError::date(err, text))
}

/// Parses an AD date written year, month, day with `-`, `/` or `.` between the groups.
/// ASCII and Devanagari digits are accepted, like the BS parser.
pub(crate) fn parse_ad(text: &str) -> Result<GregorianDate, CliError> {
    let text = text.trim();
    let bad = |code| CliError::invalid(code, "expected an AD date like 2024-07-30", text);
    let mut groups = [0u32; 3];
    let mut count = 0usize;
    let mut digits = 0u8;
    for ch in text.chars() {
        let value = match ch {
            '0'..='9' => Some(u32::from(ch) - u32::from('0')),
            '\u{0966}'..='\u{096F}' => Some(u32::from(ch) - 0x0966),
            _ => None,
        };
        if let Some(value) = value {
            digits += 1;
            if digits > 4 {
                return Err(bad("parse_number_too_long"));
            }
            let slot = groups
                .get_mut(count)
                .ok_or_else(|| bad("parse_wrong_group_count"))?;
            *slot = *slot * 10 + value;
        } else if matches!(ch, '-' | '/' | '.') && digits > 0 {
            count += 1;
            digits = 0;
        } else {
            return Err(bad("parse_invalid_character"));
        }
    }
    if count != 2 || digits == 0 {
        return Err(bad("parse_wrong_group_count"));
    }
    let [y, m, d] = groups;
    // Each group has at most four digits, so the casts cannot truncate.
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    GregorianDate::new(y as i32, m as u8, d as u8).map_err(|err| CliError::date(err, text))
}

/// Converts an AD date to BS, reporting the original text on failure.
pub(crate) fn ad_to_bs(text: &str) -> Result<NepaliDate, CliError> {
    let ad = parse_ad(text)?;
    NepaliDate::try_from(ad).map_err(|err| CliError::date(err, text.trim()))
}

/// A signed amount of days, months or years: `10d`, `+2m`, `-1y`. No unit means days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Amount {
    Days(i32),
    Months(i32),
    Years(i32),
}

impl std::str::FromStr for Amount {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let bad = || format!("expected an amount like +10d, -2w, 3m or -1y, got {text:?}");
        let trimmed = text.trim();
        let (number, unit) = match trimmed.char_indices().last() {
            Some((at, unit)) if unit.is_ascii_alphabetic() => (&trimmed[..at], unit),
            _ => (trimmed, 'd'),
        };
        let value: i32 = number.parse().map_err(|_| bad())?;
        match unit.to_ascii_lowercase() {
            'd' => Ok(Self::Days(value)),
            'w' => value.checked_mul(7).map(Self::Days).ok_or_else(bad),
            'm' => Ok(Self::Months(value)),
            'y' => Ok(Self::Years(value)),
            _ => Err(bad()),
        }
    }
}

impl std::fmt::Display for Amount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Days(n) => write!(f, "{n:+}d"),
            Self::Months(n) => write!(f, "{n:+}m"),
            Self::Years(n) => write!(f, "{n:+}y"),
        }
    }
}

impl Amount {
    pub(crate) fn apply(
        self,
        date: NepaliDate,
        overflow: MonthOverflow,
    ) -> Result<NepaliDate, nepdate::Error> {
        match self {
            Self::Days(n) => date.checked_add_days(n),
            Self::Months(n) => date.checked_add_months(n, overflow),
            Self::Years(n) => date.checked_add_years(n, overflow),
        }
    }
}

/// Today in BS: `NEPDATE_TODAY` when set, otherwise the clock in `tz`.
pub(crate) fn today(tz: Option<&str>) -> Result<NepaliDate, CliError> {
    if let Ok(fixed) = std::env::var(TODAY_ENV) {
        return parse_bs(&fixed, false)
            .map_err(|err| CliError::usage(format!("{TODAY_ENV}: {}", err.message)));
    }
    let zone = match tz {
        None => return NepaliDate::today().map_err(|err| CliError::date(err, "today")),
        Some(name) => TimeZone::get(name)
            .map_err(|err| CliError::usage(format!("unknown time zone {name:?}: {err}")))?,
    };
    NepaliDate::today_in(&zone).map_err(|err| CliError::date(err, "today"))
}

/// The range flags shared by `holidays`, `events` and `ics`.
#[derive(Debug, Clone, Default, clap::Args)]
pub(crate) struct RangeArgs {
    /// First BS day of the range
    #[arg(long, value_name = "DATE")]
    pub(crate) from: Option<String>,
    /// Last BS day of the range (inclusive)
    #[arg(long, value_name = "DATE")]
    pub(crate) to: Option<String>,
    /// A whole BS year
    #[arg(long, value_name = "YEAR", conflicts_with_all = ["from", "to", "month"])]
    pub(crate) year: Option<u16>,
    /// A whole BS month, written YEAR-MONTH
    #[arg(long, value_name = "YEAR-MONTH", conflicts_with_all = ["from", "to"], value_parser = month_arg)]
    pub(crate) month: Option<NepaliDateRange>,
}

impl RangeArgs {
    /// Resolves the flags; `default` is used when none is given. `--from` alone runs to the
    /// end of the supported range and `--to` alone starts at today.
    pub(crate) fn resolve(
        &self,
        today: NepaliDate,
        lenient: bool,
        default: NepaliDateRange,
    ) -> Result<NepaliDateRange, CliError> {
        if let Some(year) = self.year {
            return NepaliDateRange::year(year)
                .map_err(|err| CliError::date(err, &year.to_string()));
        }
        if let Some(month) = self.month {
            return Ok(month);
        }
        let start = match &self.from {
            Some(text) => parse_bs(text, lenient)?,
            None if self.to.is_some() => today,
            None => return Ok(default),
        };
        let end = match &self.to {
            Some(text) => parse_bs(text, lenient)?,
            None => NepaliDate::MAX,
        };
        NepaliDateRange::new(start, end)
            .ok_or_else(|| CliError::usage(format!("--from {start} is after --to {end}")))
    }
}

/// clap's parser for `--month`.
fn month_arg(text: &str) -> Result<NepaliDateRange, String> {
    parse_month(text).map_err(|err| err.message)
}

/// Parses `YEAR-MONTH` (or `YEAR/MONTH`) into the range of that month.
pub(crate) fn parse_month(text: &str) -> Result<NepaliDateRange, CliError> {
    let bad = || CliError::usage(format!("expected YEAR-MONTH like 2081-04, got {text:?}"));
    let (y, m) = text.trim().split_once(['-', '/', '.']).ok_or_else(bad)?;
    let year: u16 = y.parse().map_err(|_| bad())?;
    let month: u8 = m.parse().map_err(|_| bad())?;
    NepaliDateRange::month(year, month).map_err(|err| CliError::date(err, text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ad_forms() {
        let want = GregorianDate::new(2024, 7, 30).ok();
        assert_eq!(parse_ad("2024-07-30").ok(), want);
        assert_eq!(parse_ad("2024/7/30").ok(), want);
        assert_eq!(parse_ad("२०२४.०७.३०").ok(), want);
        assert_eq!(
            parse_ad("2024-07").map_err(|e| e.code),
            Err("parse_wrong_group_count")
        );
        assert_eq!(
            parse_ad("2024-07-30-1").map_err(|e| e.code),
            Err("parse_wrong_group_count")
        );
        assert_eq!(
            parse_ad("20245-07-30").map_err(|e| e.code),
            Err("parse_number_too_long")
        );
        assert_eq!(
            parse_ad("2024-02-30").map_err(|e| e.code),
            Err("invalid_gregorian")
        );
        assert_eq!(
            parse_ad("x").map_err(|e| e.code),
            Err("parse_invalid_character")
        );
    }

    #[test]
    fn ad_outside_bs_range() {
        assert_eq!(
            ad_to_bs("1800-01-01").map_err(|e| e.code),
            Err("out_of_range")
        );
    }

    #[test]
    fn amounts() {
        let p = |s: &str| s.parse::<Amount>();
        assert_eq!(p("10"), Ok(Amount::Days(10)));
        assert_eq!(p("+10d"), Ok(Amount::Days(10)));
        assert_eq!(p("-2w"), Ok(Amount::Days(-14)));
        assert_eq!(p("3M"), Ok(Amount::Months(3)));
        assert_eq!(p("-1y"), Ok(Amount::Years(-1)));
        assert!(p("1q").is_err());
        assert!(p("d").is_err());
        assert_eq!(Amount::Days(-14).to_string(), "-14d");
    }

    #[test]
    fn month_range() -> Result<(), CliError> {
        let r = parse_month("2081-04")?;
        assert_eq!(r.len(), 32);
        assert!(parse_month("2081").is_err());
        assert_eq!(
            parse_month("2081-13").map_err(|e| e.code),
            Err("invalid_month")
        );
        Ok(())
    }
}
