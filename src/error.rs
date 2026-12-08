//! One error type for every command, with a stable code for JSON and an exit code.

use std::fmt;

use nepdate::{Error as DateError, ParseErrorKind};

/// Exit code for an invalid or out-of-range date (docs/design.md, exit codes).
pub(crate) const EXIT_INVALID: u8 = 1;
/// Exit code for a usage error. clap uses the same value for its own errors.
pub(crate) const EXIT_USAGE: u8 = 2;
/// Exit code when the patro data does not cover the requested range.
pub(crate) const EXIT_NO_DATA: u8 = 3;
/// Code of a write to a closed pipe, which ends the program quietly with exit 0.
pub(crate) const BROKEN_PIPE: &str = "broken_pipe";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CliError {
    /// Stable `snake_case` code, part of JSON schema 1.
    pub(crate) code: &'static str,
    pub(crate) message: String,
    /// The text the user gave, when the error is about one input.
    pub(crate) input: Option<String>,
    pub(crate) exit: u8,
}

impl CliError {
    pub(crate) fn usage(message: impl Into<String>) -> Self {
        Self {
            code: "usage",
            message: message.into(),
            input: None,
            exit: EXIT_USAGE,
        }
    }

    pub(crate) fn invalid(code: &'static str, message: impl Into<String>, input: &str) -> Self {
        Self {
            code,
            message: message.into(),
            input: Some(input.to_owned()),
            exit: EXIT_INVALID,
        }
    }

    pub(crate) fn no_data(message: impl Into<String>) -> Self {
        Self {
            code: "no_patro_data",
            message: message.into(),
            input: None,
            exit: EXIT_NO_DATA,
        }
    }

    pub(crate) fn io(err: &std::io::Error) -> Self {
        let code = if err.kind() == std::io::ErrorKind::BrokenPipe {
            BROKEN_PIPE
        } else {
            "io"
        };
        Self {
            code,
            message: err.to_string(),
            input: None,
            exit: EXIT_INVALID,
        }
    }

    /// Wraps a library error about `input`.
    pub(crate) fn date(err: DateError, input: &str) -> Self {
        Self::invalid(date_code(err), err.to_string(), input)
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.input {
            Some(input) => write!(f, "{}: {input:?}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for CliError {}

impl From<std::io::Error> for CliError {
    fn from(err: std::io::Error) -> Self {
        Self::io(&err)
    }
}

/// The JSON code for a library error. The list is fixed by JSON schema 1.
pub(crate) fn date_code(err: DateError) -> &'static str {
    match err {
        DateError::OutOfRange => "out_of_range",
        DateError::InvalidMonth(_) => "invalid_month",
        DateError::InvalidDay { .. } => "invalid_day",
        DateError::InvalidGregorian => "invalid_gregorian",
        DateError::Parse(ParseErrorKind::InvalidCharacter) => "parse_invalid_character",
        DateError::Parse(ParseErrorKind::WrongGroupCount) => "parse_wrong_group_count",
        DateError::Parse(ParseErrorKind::NumberTooLong) => "parse_number_too_long",
        DateError::Parse(ParseErrorKind::Ambiguous) => "parse_ambiguous",
        DateError::Parse(ParseErrorKind::Unrecognized) => "parse_unrecognized",
        // Both enums are non_exhaustive; a variant from a later library version lands here
        // until the CLI names it.
        DateError::Parse(_) => "parse_error",
        _ => "invalid_date",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_stable() {
        assert_eq!(date_code(DateError::OutOfRange), "out_of_range");
        assert_eq!(
            date_code(DateError::InvalidDay {
                month_length: 32,
                day: 33
            }),
            "invalid_day"
        );
        assert_eq!(
            date_code(DateError::Parse(ParseErrorKind::Ambiguous)),
            "parse_ambiguous"
        );
    }

    #[test]
    fn display_names_the_input() {
        let err = CliError::date(DateError::InvalidMonth(13), "2081/13/01");
        assert_eq!(
            err.to_string(),
            "invalid month 13: expected 1 to 12: \"2081/13/01\""
        );
        assert_eq!(err.exit, EXIT_INVALID);
    }
}
