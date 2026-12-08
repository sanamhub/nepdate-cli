//! Command-line definition. Help text here is what users read, so it stays short and exact.

use clap::{Parser, Subcommand, ValueEnum};

use crate::input::RangeArgs;

const AFTER_HELP: &str = "\
Dates are Bikram Sambat (BS) unless a command says AD, written like 2081-04-15 or २०८१/०४/१५.
Supported range: BS 1901-01-01 to 2199-12-30. Patro data (tithi, holidays, events): BS 2077-01-01
to 2084-08-20.

Exit codes: 0 success, 1 invalid date, 2 usage error, 3 no patro data for the range.";

#[derive(Debug, Parser)]
#[command(
    name = "nepdate",
    bin_name = "nepdate",
    version,
    about = "Bikram Sambat (Nepali) calendar: convert, format, calendar, holidays, tithi",
    after_help = AFTER_HELP,
    max_term_width = 100
)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Option<Command>,
    #[command(flatten)]
    pub(crate) global: Global,
}

#[derive(Debug, Clone, clap::Args)]
pub(crate) struct Global {
    /// Print one JSON value (schema 1, see docs/json.md)
    #[arg(long, global = true, conflicts_with = "ndjson")]
    pub(crate) json: bool,
    /// Print one JSON object per line
    #[arg(long, global = true)]
    pub(crate) ndjson: bool,
    /// Language of names and digits in text output
    #[arg(long, global = true, value_enum, default_value_t = LangArg::En, env = "NEPDATE_LANG")]
    pub(crate) lang: LangArg,
    /// Short for --lang ne
    #[arg(short = 'n', global = true)]
    pub(crate) nepali: bool,
    /// When to use colour
    #[arg(long, global = true, value_enum, default_value_t = ColorArg::Auto)]
    pub(crate) color: ColorArg,
    /// Time zone for "today" (IANA name); default Asia/Kathmandu
    #[arg(long, global = true, value_name = "ZONE")]
    pub(crate) tz: Option<String>,
    /// Read BS dates with the lenient parser (day-month-year, month names, गते)
    #[arg(long, global = true)]
    pub(crate) lenient: bool,
    /// Flush after each line of bulk output, for a program that sends one date and waits
    #[arg(long, global = true)]
    pub(crate) line_buffered: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum LangArg {
    En,
    Ne,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum ColorArg {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum OrderArg {
    Ymd,
    Ydm,
    Myd,
    Mdy,
    Dym,
    Dmy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum SepArg {
    Slash,
    Backslash,
    Dot,
    Underscore,
    Dash,
    Space,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum OverflowArg {
    /// Clamp to the last day of the target month
    Clamp,
    /// Spill the extra days into the next month
    Overflow,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Today in BS and AD, with tithi, holiday and events
    Today,
    /// Everything about one BS day (default: today)
    #[command(after_help = "Example: nepdate info 2081-04-15 --json")]
    Info {
        /// BS date
        date: Option<String>,
    },
    /// Convert BS dates to AD. Reads one date per line from stdin with no argument or `-`
    #[command(
        name = "to-ad",
        after_help = "Example: nepdate to-ad 2081-04-15\n         cat bs.txt | nepdate to-ad --ndjson"
    )]
    ToAd {
        /// BS dates
        dates: Vec<String>,
    },
    /// Convert AD dates to BS. Reads one date per line from stdin with no argument or `-`
    #[command(name = "to-bs", after_help = "Example: nepdate to-bs 2024-07-30")]
    ToBs {
        /// AD dates, year-month-day
        dates: Vec<String>,
    },
    /// Format a BS date with a pattern or the short and long styles
    #[command(after_help = "\
Pattern tokens: yyyy year, yy two-digit year, MMMM month name, MMM short name, MM month,
M unpadded month, dd day, d unpadded day, 'text' literal, \\x escaped character.
Single-letter patterns: d or g (2081/04/15), D (long), s (2081-04-15).

Examples: nepdate format 2081-04-15 'dd MMMM yyyy'
          nepdate format 2081-04-15 --short --order dmy --sep dash
          nepdate format 2081-04-15 --long --weekday -n")]
    Format {
        /// BS date
        date: String,
        /// Pattern (see below); omit with --short or --long
        #[arg(required_unless_present_any = ["short", "long"])]
        pattern: Option<String>,
        /// Short style: numbers with a separator
        #[arg(long, conflicts_with_all = ["long", "pattern"])]
        short: bool,
        /// Long style: [Weekday, ]Month day[, year]
        #[arg(long, conflicts_with = "pattern")]
        long: bool,
        /// Field order for --short
        #[arg(long, value_enum, default_value_t = OrderArg::Ymd, requires = "short")]
        order: OrderArg,
        /// Separator for --short
        #[arg(long, value_enum, default_value_t = SepArg::Slash, requires = "short")]
        sep: SepArg,
        /// No zero padding (--short, --long)
        #[arg(long)]
        no_pad: bool,
        /// Include the weekday (--long)
        #[arg(long, requires = "long")]
        weekday: bool,
        /// Leave out the year (--long)
        #[arg(long, requires = "long")]
        no_year: bool,
    },
    /// Parse text as a BS date and print it in canonical form
    #[command(after_help = "Example: nepdate parse '15 Shrawan 2081' --lenient")]
    Parse {
        /// Text to parse; stdin with no argument or `-`
        texts: Vec<String>,
    },
    /// Exit 0 when every input is a valid BS date, 1 otherwise
    Validate {
        /// BS dates; stdin with no argument or `-`
        dates: Vec<String>,
        /// Print nothing, only set the exit code
        #[arg(short, long)]
        quiet: bool,
    },
    /// Month calendar with holidays marked (default: this month)
    #[command(
        after_help = "Examples: nepdate cal\n          nepdate cal 2081 4\n          nepdate cal 2081 --year"
    )]
    Cal {
        /// BS year
        year: Option<u16>,
        /// Month 1 to 12
        month: Option<u8>,
        /// All 12 months of the year
        #[arg(long = "year", short = 'y', conflicts_with = "month")]
        year_view: bool,
    },
    /// Public holidays in a range (default: this BS year)
    Holidays {
        #[command(flatten)]
        range: RangeArgs,
    },
    /// Days with events in a range (default: this month)
    Events {
        #[command(flatten)]
        range: RangeArgs,
    },
    /// The next public holidays
    Next {
        /// How many
        #[arg(short = 'c', long, default_value_t = 1)]
        count: usize,
        /// Start from this BS date instead of today
        #[arg(long, value_name = "DATE")]
        from: Option<String>,
    },
    /// Add days, weeks, months or years to a BS date
    #[command(
        allow_negative_numbers = true,
        after_help = "Example: nepdate add 2081-04-32 +2m --overflow clamp"
    )]
    Add {
        /// BS date
        date: String,
        /// Amount: 10, +10d, -2w, 3m, -1y
        #[arg(allow_hyphen_values = true)]
        amount: crate::input::Amount,
        /// What to do when the day does not exist in the target month
        #[arg(long, value_enum, default_value_t = OverflowArg::Clamp)]
        overflow: OverflowArg,
    },
    /// Days, and years, months and days, from one BS date to another
    Diff {
        /// Start BS date
        from: String,
        /// End BS date (default: today)
        to: Option<String>,
    },
    /// A fiscal year (1 Shrawan to the end of Ashad) and its quarters
    #[command(after_help = "Examples: nepdate fy 2081\n          nepdate fy --date 2082-02-10")]
    Fy {
        /// The BS year the fiscal year starts in (default: the one containing today)
        year: Option<u16>,
        /// The fiscal year containing this BS date
        #[arg(long, conflicts_with = "year")]
        date: Option<String>,
    },
    /// iCalendar (.ics) file of holidays and events (default: this BS year)
    #[command(after_help = "Example: nepdate ics --year 2082 --holidays-only > holidays.ics")]
    Ics {
        #[command(flatten)]
        range: RangeArgs,
        /// Only public holidays
        #[arg(long)]
        holidays_only: bool,
    },
    /// Shell completion script
    #[command(
        after_help = "Example: nepdate completions bash > ~/.local/share/bash-completion/completions/nepdate"
    )]
    Completions {
        /// Shell
        shell: clap_complete::Shell,
    },
    /// Run as an MCP server over stdio, for AI agents
    Mcp,
}
