//! `to-ad`, `to-bs`, `parse` and `validate`: many inputs per process, from the arguments or
//! from stdin one per line.

use std::io::{self, BufRead, Write};

use nepdate::{Lang, NepaliDate};

use crate::error::{CliError, EXIT_INVALID};
use crate::input::parse_bs;
use crate::model::{Conversion, ErrorDoc, Parsed, iso, iso_ad};
use crate::output::{Mode, Output, report};
use crate::{ops, render};

/// The inputs of a bulk command: the arguments, or stdin lines for none or `-`.
enum Inputs<'a> {
    Args(std::slice::Iter<'a, String>),
    Stdin(&'a mut dyn BufRead, String),
}

impl<'a> Inputs<'a> {
    fn new(args: &'a [String], stdin: &'a mut dyn BufRead) -> Self {
        if args.is_empty() || (args.len() == 1 && args.first().is_some_and(|a| a == "-")) {
            Inputs::Stdin(stdin, String::new())
        } else {
            Inputs::Args(args.iter())
        }
    }

    fn is_single(&self) -> bool {
        matches!(self, Inputs::Args(it) if it.len() == 1)
    }

    /// Calls `f` with each input. Blank stdin lines are skipped.
    fn each(&mut self, mut f: impl FnMut(&str) -> io::Result<()>) -> io::Result<()> {
        match self {
            Inputs::Args(it) => it.try_for_each(|a| f(a)),
            Inputs::Stdin(lock, buf) => loop {
                buf.clear();
                if lock.read_line(buf)? == 0 {
                    return Ok(());
                }
                let line = buf.trim();
                if !line.is_empty() {
                    f(line)?;
                }
            },
        }
    }
}

/// `to-ad` and `to-bs`: text prints the converted date per line; JSON prints one object for one
/// argument and an array otherwise; NDJSON prints one line per input. A bad input is an error
/// line in the JSON modes and a message on stderr in text, and the exit code becomes 1.
pub(super) fn convert(
    out: &mut Output,
    args: &[String],
    stdin: &mut dyn BufRead,
    f: impl Fn(&str) -> Result<NepaliDate, CliError>,
    to_ad: bool,
) -> Result<u8, CliError> {
    let mut inputs = Inputs::new(args, stdin);
    let single = inputs.is_single();
    let line_buffered = out.line_buffered;
    let mut failed = false;
    let mut first = true;
    let mode = out.mode;
    let lang = out.lang;
    if mode == Mode::Json && !single {
        out.w().write_all(b"[")?;
    }
    inputs.each(|text| {
        let result = f(text);
        failed |= result.is_err();
        match (mode, result) {
            (Mode::Text, Ok(d)) => {
                if lang == Lang::Ne {
                    let s = if to_ad { iso_ad(d) } else { iso(d) };
                    writeln!(out.w(), "{}", render::digits_iso(&s, lang))
                } else if to_ad {
                    writeln!(out.w(), "{}", d.to_gregorian())
                } else {
                    writeln!(
                        out.w(),
                        "{:04}-{:02}-{:02}",
                        d.year(),
                        d.month_number(),
                        d.day()
                    )
                }?;
                out.line_done(line_buffered)
            }
            (Mode::Text, Err(e)) => {
                out.flush()?;
                report(&e, false);
                Ok(())
            }
            (Mode::Json, r) if single => match r {
                Ok(d) => out.value(&Conversion::new(text, d)),
                Err(e) => out.value(&ErrorDoc::of(&e)),
            },
            (Mode::Json, r) => {
                if !first {
                    out.w().write_all(b",")?;
                }
                first = false;
                match r {
                    Ok(d) => serde_json::to_writer(out.w(), &Conversion::new(text, d))?,
                    Err(e) => serde_json::to_writer(out.w(), &ErrorDoc::of(&e))?,
                }
                Ok(())
            }
            (Mode::Ndjson, r) => {
                match r {
                    Ok(d) => conversion_line(out.w(), text, d)?,
                    Err(e) => out.value(&ErrorDoc::of(&e))?,
                }
                out.line_done(line_buffered)
            }
        }
    })?;
    if mode == Mode::Json && !single {
        out.w().write_all(b"]\n")?;
    }
    Ok(if failed { EXIT_INVALID } else { 0 })
}

/// One NDJSON line of a [`Conversion`], written field by field: the hot path of bulk mode.
/// The bytes are the same as `serde_json` writes for the struct (checked in the tests).
fn conversion_line(w: &mut dyn Write, input: &str, d: NepaliDate) -> io::Result<()> {
    let wd = d.weekday();
    w.write_all(b"{\"schema\":1,\"input\":")?;
    serde_json::to_writer(&mut *w, input)?;
    writeln!(
        w,
        ",\"bs\":\"{:04}-{:02}-{:02}\",\"ad\":\"{}\",\"weekday\":{{\"en\":\"{}\",\"ne\":\"{}\"}}}}",
        d.year(),
        d.month_number(),
        d.day(),
        d.to_gregorian(),
        wd.name(Lang::En),
        wd.name(Lang::Ne)
    )
}

/// `parse` and `validate`.
pub(super) fn convert_parsed(
    out: &mut Output,
    args: &[String],
    stdin: &mut dyn BufRead,
    lenient: bool,
    validate: bool,
) -> Result<u8, CliError> {
    let mut inputs = Inputs::new(args, stdin);
    let single = inputs.is_single();
    let mut results: Vec<Result<Parsed, CliError>> = Vec::new();
    let mode = out.mode;
    let lang = out.lang;
    let mut failed = false;
    inputs.each(|text| {
        let r = ops::parse(text, lenient);
        failed |= r.is_err();
        match mode {
            Mode::Text => match (&r, validate) {
                (Ok(p), false) => writeln!(out.w(), "{}", render::digits_iso(&p.bs, lang)),
                (Ok(p), true) => writeln!(out.w(), "ok     {}", p.input),
                (Err(e), true) => writeln!(
                    out.w(),
                    "error  {}  {}",
                    e.input.as_deref().unwrap_or(text),
                    e.message
                ),
                (Err(e), false) => {
                    out.flush()?;
                    report(e, false);
                    Ok(())
                }
            },
            Mode::Ndjson => match &r {
                Ok(p) => out.value(p),
                Err(e) => out.value(&ErrorDoc::of(e)),
            },
            Mode::Json => {
                results.push(r);
                Ok(())
            }
        }
    })?;
    if mode == Mode::Json {
        let values: Vec<serde_json::Value> = results
            .iter()
            .map(|r| match r {
                Ok(p) => serde_json::to_value(p),
                Err(e) => serde_json::to_value(ErrorDoc::of(e)),
            })
            .collect::<Result<_, _>>()
            .map_err(|e| CliError::usage(e.to_string()))?;
        match values.as_slice() {
            [one] if single => out.value(one),
            _ => out.value(&values),
        }?;
    }
    Ok(if failed { EXIT_INVALID } else { 0 })
}

pub(super) fn validate_quiet(
    args: &[String],
    stdin: &mut dyn BufRead,
    lenient: bool,
) -> Result<u8, CliError> {
    let mut ok = true;
    Inputs::new(args, stdin).each(|text| {
        ok &= parse_bs(text, lenient).is_ok();
        Ok(())
    })?;
    Ok(if ok { 0 } else { EXIT_INVALID })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    /// A writer the test keeps a handle to after `Output` takes ownership.
    struct Shared(Rc<RefCell<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.0.borrow_mut().write(b)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn run(mode: Mode, args: &[&str], stdin: &str) -> (u8, String) {
        let buf = Rc::new(RefCell::new(Vec::new()));
        let mut out = Output::sink(mode, Lang::En, Box::new(Shared(Rc::clone(&buf))));
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let code = convert(
            &mut out,
            &args,
            &mut stdin.as_bytes(),
            |t| parse_bs(t, false),
            true,
        )
        .unwrap_or(99);
        out.flush().ok();
        let text = String::from_utf8(buf.borrow().clone()).unwrap_or_default();
        (code, text)
    }

    #[test]
    fn fast_ndjson_line_matches_serde() -> io::Result<()> {
        for text in ["2081-04-15", " 2081/1/1 \"x\""] {
            let d = NepaliDate::new(2081, 4, 15).map_err(io::Error::other)?;
            let mut fast = Vec::new();
            conversion_line(&mut fast, text, d)?;
            let mut slow = serde_json::to_vec(&Conversion::new(text, d))?;
            slow.push(b'\n');
            assert_eq!(
                String::from_utf8_lossy(&fast),
                String::from_utf8_lossy(&slow)
            );
        }
        Ok(())
    }

    #[test]
    fn stdin_lines_in_order() {
        let (code, text) = run(Mode::Text, &[], "2081-04-15\n\n2081-01-01\n");
        assert_eq!((code, text.as_str()), (0, "2024-07-30\n2024-04-13\n"));
    }

    #[test]
    fn json_array_for_many_inputs() {
        let (code, text) = run(Mode::Json, &["2081-04-15", "2081-04-33"], "");
        assert_eq!(code, EXIT_INVALID);
        let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
        assert_eq!(v[0]["ad"], "2024-07-30");
        assert_eq!(v[1]["error"]["code"], "invalid_day");
    }
}
