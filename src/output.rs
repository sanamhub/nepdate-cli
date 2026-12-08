//! Where answers go: text for people, JSON or NDJSON for programs. Colour only on a terminal.

use std::io::{self, BufWriter, IsTerminal, Write};

use anstyle::{AnsiColor, Effects, Style};
use nepdate::Lang;
use serde::Serialize;

use crate::cli::{ColorArg, Global, LangArg};
use crate::error::CliError;
use crate::model::ErrorDoc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Text,
    Json,
    Ndjson,
}

pub(crate) struct Output {
    pub(crate) mode: Mode,
    pub(crate) lang: Lang,
    pub(crate) color: bool,
    /// Flush after every line of bulk output (`--line-buffered`).
    pub(crate) line_buffered: bool,
    out: Box<dyn Write>,
}

pub(crate) const HOLIDAY: Style = AnsiColor::Red.on_default().effects(Effects::BOLD);
pub(crate) const SATURDAY: Style = AnsiColor::Red.on_default();
pub(crate) const TODAY: Style = Style::new().effects(Effects::INVERT);
pub(crate) const DIM: Style = Style::new().effects(Effects::DIMMED);
pub(crate) const HEAD: Style = Style::new().effects(Effects::BOLD);

impl Output {
    pub(crate) fn new(global: &Global) -> Self {
        let mode = if global.json {
            Mode::Json
        } else if global.ndjson {
            Mode::Ndjson
        } else {
            Mode::Text
        };
        let lang = if global.nepali || global.lang == LangArg::Ne {
            Lang::Ne
        } else {
            Lang::En
        };
        let stdout = io::stdout();
        let choice = match global.color {
            ColorArg::Always => anstream::ColorChoice::Always,
            ColorArg::Never => anstream::ColorChoice::Never,
            ColorArg::Auto => anstream::AutoStream::choice(&stdout),
        };
        let color = mode == Mode::Text && choice != anstream::ColorChoice::Never;
        // anstream turns ANSI into console calls on old Windows consoles; without colour the
        // plain stream skips its per-byte scan, which matters in bulk mode.
        let out: Box<dyn Write> = if color {
            Box::new(BufWriter::new(anstream::AutoStream::new(
                stdout.lock(),
                choice,
            )))
        } else {
            Box::new(BufWriter::with_capacity(64 * 1024, stdout.lock()))
        };
        let line_buffered = global.line_buffered;
        Self {
            mode,
            lang,
            color,
            line_buffered,
            out,
        }
    }

    /// An output that collects into memory, for tests.
    #[cfg(test)]
    pub(crate) fn sink(mode: Mode, lang: Lang, out: Box<dyn Write>) -> Self {
        Self {
            mode,
            lang,
            color: false,
            line_buffered: false,
            out,
        }
    }

    pub(crate) fn json(&self) -> bool {
        self.mode != Mode::Text
    }

    pub(crate) fn w(&mut self) -> &mut dyn Write {
        &mut *self.out
    }

    /// Writes `value` as one JSON value (pretty with `--json`, one line with `--ndjson`).
    pub(crate) fn value<T: Serialize>(&mut self, value: &T) -> io::Result<()> {
        if self.mode == Mode::Json {
            serde_json::to_writer_pretty(&mut self.out, value)?;
        } else {
            serde_json::to_writer(&mut self.out, value)?;
        }
        self.out.write_all(b"\n")
    }

    /// Writes `text` in `style` when colour is on.
    pub(crate) fn styled(&mut self, style: Style, text: &str) -> io::Result<()> {
        if self.color && style != Style::new() {
            write!(self.out, "{style}{text}{style:#}")
        } else {
            self.out.write_all(text.as_bytes())
        }
    }

    pub(crate) fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }

    /// Flushes after a line with `--line-buffered`, so a program that writes one input and
    /// waits sees each answer at once. Otherwise output is block buffered for throughput.
    pub(crate) fn line_done(&mut self, line_buffered: bool) -> io::Result<()> {
        if line_buffered {
            self.out.flush()
        } else {
            Ok(())
        }
    }
}

/// Reports an error on stderr, as JSON in the JSON modes.
pub(crate) fn report(err: &CliError, json: bool) {
    let colour = anstream::AutoStream::choice(&io::stderr()) != anstream::ColorChoice::Never;
    let mut stderr = io::stderr().lock();
    let _ = if json {
        serde_json::to_writer(&mut stderr, &ErrorDoc::of(err))
            .and_then(|()| stderr.write_all(b"\n").map_err(serde_json::Error::io))
    } else if colour && stderr.is_terminal() {
        writeln!(
            stderr,
            "{}error:{} {err}",
            HOLIDAY.render(),
            HOLIDAY.render_reset()
        )
        .map_err(serde_json::Error::io)
    } else {
        writeln!(stderr, "error: {err}").map_err(serde_json::Error::io)
    };
}
