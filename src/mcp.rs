//! `nepdate mcp`: a Model Context Protocol server over stdio (newline-delimited JSON-RPC 2.0).
//!
//! It speaks both MCP eras: the current one, where every request carries its protocol version in
//! `params._meta` and clients may probe with `server/discover`, and the earlier one that starts
//! with `initialize`. Tools return the same JSON as the CLI's `--json` in `structuredContent`,
//! and the same JSON as text in `content` for clients that read only text.

use std::io::{self, BufRead, Write};

use nepdate::{FiscalYear, Lang, MonthOverflow, NepaliDate, NepaliDateRange};
use serde_json::{Value, json};

use crate::error::CliError;
use crate::input::{RangeArgs, parse_bs, parse_month, today};
use crate::ops;

/// Versions that put the protocol version in each request's `_meta`.
const MODERN: &[&str] = &["2026-07-28"];
/// Versions that negotiate once with `initialize`, newest first.
const LEGACY: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const UNSUPPORTED_VERSION: i64 = -32022;

const INSTRUCTIONS: &str = "Bikram Sambat (BS, the Nepali calendar) dates, conversion to and from AD (Gregorian), \
formatting, month calendars, and the patro: tithi, Nepal public holidays and events. \
Dates are ISO strings (2081-04-15); BS unless a field or tool says AD. Supported range BS 1901-01-01 to 2199-12-30; \
patro data BS 2077-01-01 to 2084-08-20. Names come in English (en) and Nepali (ne). \
'Today' is the date in Asia/Kathmandu unless a tz argument names another IANA zone.";

pub(crate) fn serve(reader: &mut dyn BufRead, stdout: &mut dyn Write) -> io::Result<()> {
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Ok(());
        }
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle_line(&line) {
            serde_json::to_writer(&mut *stdout, &reply)?;
            stdout.write_all(b"\n")?;
            stdout.flush()?;
        }
    }
}

/// Answers one message; `None` for a notification, which gets no reply.
pub(crate) fn handle_line(line: &str) -> Option<Value> {
    let msg: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(err) => return Some(error(&Value::Null, PARSE_ERROR, &err.to_string(), None)),
    };
    let Some(method) = msg.get("method").and_then(Value::as_str) else {
        // A response from the client (we send no requests) or garbage.
        return msg.get("id").map(|id| {
            error(
                id,
                INVALID_REQUEST,
                "expected a request with a method",
                None,
            )
        });
    };
    let id = msg.get("id")?.clone();
    let params = msg.get("params").cloned().unwrap_or(Value::Null);

    if let Some(version) = params
        .pointer("/_meta")
        .and_then(|m| m.get(VERSION_KEY))
        .and_then(Value::as_str)
    {
        if !MODERN.contains(&version) && method != "initialize" {
            let supported: Vec<&str> = MODERN.iter().chain(LEGACY).copied().collect();
            return Some(error(
                &id,
                UNSUPPORTED_VERSION,
                "Unsupported protocol version",
                Some(json!({ "supported": supported, "requested": version })),
            ));
        }
    }

    let result = match method {
        "initialize" => Ok(initialize(&params)),
        "server/discover" => Ok(discover()),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(tools_list()),
        "tools/call" => call(&params),
        _ => Err((METHOD_NOT_FOUND, format!("unknown method {method:?}"))),
    };
    Some(match result {
        Ok(value) => json!({ "jsonrpc": "2.0", "id": id, "result": value }),
        Err((code, message)) => error(&id, code, &message, None),
    })
}

fn error(id: &Value, code: i64, message: &str, data: Option<Value>) -> Value {
    let mut err = json!({ "code": code, "message": message });
    if let (Some(data), Some(obj)) = (data, err.as_object_mut()) {
        obj.insert("data".into(), data);
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": err })
}

fn server_info() -> Value {
    json!({ "name": "nepdate", "title": "NepDate", "version": env!("CARGO_PKG_VERSION") })
}

fn initialize(params: &Value) -> Value {
    let asked = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or("");
    let version = LEGACY
        .iter()
        .find(|v| **v == asked)
        .copied()
        .unwrap_or(LEGACY[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": server_info(),
        "instructions": INSTRUCTIONS,
    })
}

fn discover() -> Value {
    let supported: Vec<&str> = MODERN.iter().chain(LEGACY).copied().collect();
    json!({
        "resultType": "complete",
        "supportedVersions": supported,
        "capabilities": { "tools": {} },
        "instructions": INSTRUCTIONS,
        "_meta": { "io.modelcontextprotocol/serverInfo": server_info() },
        "ttlMs": 86_400_000,
        "cacheScope": "public",
    })
}

fn date_prop(what: &str) -> Value {
    json!({ "type": "string", "description": what })
}

fn tool(name: &str, title: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    let mut schema =
        json!({ "type": "object", "required": required, "additionalProperties": false });
    schema["properties"] = properties;
    json!({
        "name": name,
        "title": title,
        "description": description,
        "inputSchema": schema,
        "annotations": { "readOnlyHint": true, "openWorldHint": false, "idempotentHint": true },
    })
}

// One table of tool definitions; splitting it would only scatter the schema.
#[allow(clippy::too_many_lines)]
fn tools_list() -> Value {
    let tz = json!({ "type": "string", "description": "IANA time zone for today; default Asia/Kathmandu" });
    let lenient = json!({ "type": "boolean", "description": "Accept day-month-year, month names and गते (lenient parser)" });
    let range = json!({
        "from": date_prop("First BS day, e.g. 2081-01-01"),
        "to": date_prop("Last BS day, inclusive"),
        "year": { "type": "integer", "description": "A whole BS year instead of from/to" },
        "month": date_prop("A whole BS month, YEAR-MONTH, e.g. 2081-04"),
    });
    let tools = vec![
        tool(
            "today",
            "Today",
            "Today's BS date with AD date, weekday, tithi, holiday and events.",
            json!({ "tz": tz }),
            &[],
        ),
        tool(
            "date_info",
            "Date info",
            "Everything about one BS day: AD date, weekday, day of year, month length, fiscal year, quarter, tithi, public holiday, events.",
            json!({ "date": date_prop("BS date, e.g. 2081-04-15"), "lenient": lenient }),
            &["date"],
        ),
        tool(
            "bs_to_ad",
            "BS to AD",
            "Convert BS dates to AD. Each result or error is in order.",
            json!({ "dates": { "type": "array", "items": { "type": "string" }, "description": "BS dates" }, "lenient": lenient }),
            &["dates"],
        ),
        tool(
            "ad_to_bs",
            "AD to BS",
            "Convert AD (Gregorian) dates to BS. Each result or error is in order.",
            json!({ "dates": { "type": "array", "items": { "type": "string" }, "description": "AD dates, YYYY-MM-DD" } }),
            &["dates"],
        ),
        tool(
            "format_date",
            "Format date",
            "Format a BS date with a pattern: yyyy, yy, MMMM (month name), MMM, MM, M, dd, d, 'literal'. Single letters: d, D (long), s.",
            json!({ "date": date_prop("BS date"), "pattern": { "type": "string" }, "lang": { "type": "string", "enum": ["en", "ne"], "description": "ne for Devanagari names and digits" } }),
            &["date", "pattern"],
        ),
        tool(
            "parse_date",
            "Parse date",
            "Parse text as a BS date and return the canonical form, or an error code.",
            json!({ "text": { "type": "string" }, "lenient": lenient }),
            &["text"],
        ),
        tool(
            "calendar_month",
            "Month calendar",
            "Every day of a BS month with AD date, weekday (0 = Sunday), tithi, holiday and events. Without month, all 12 months of the year. Without year, this month.",
            json!({ "year": { "type": "integer" }, "month": { "type": "integer", "minimum": 1, "maximum": 12 }, "tz": tz }),
            &[],
        ),
        tool(
            "holidays",
            "Public holidays",
            "Nepal public holidays in a BS range (default: this BS year).",
            range.clone(),
            &[],
        ),
        tool(
            "events",
            "Events",
            "Days with festivals, observances and other events in a BS range (default: this month).",
            range,
            &[],
        ),
        tool(
            "next_holidays",
            "Next holidays",
            "The next public holidays on or after a BS date (default today), with days_away.",
            json!({ "from": date_prop("BS date to start from"), "count": { "type": "integer", "minimum": 1, "maximum": 100 }, "tz": tz }),
            &[],
        ),
        tool(
            "add_to_date",
            "Add to date",
            "Add days, weeks, months or years to a BS date. amount: 10, +10d, -2w, 3m, -1y.",
            json!({ "date": date_prop("BS date"), "amount": { "type": "string" }, "overflow": { "type": "string", "enum": ["clamp", "overflow"], "description": "When the day does not exist in the target month: clamp to its last day (default) or spill into the next month" } }),
            &["date", "amount"],
        ),
        tool(
            "date_diff",
            "Date difference",
            "Days from one BS date to another (default to: today), and the same span in years, months and days.",
            json!({ "from": date_prop("Start BS date"), "to": date_prop("End BS date"), "tz": tz }),
            &["from"],
        ),
        tool(
            "fiscal_year",
            "Fiscal year",
            "Nepal fiscal year (1 Shrawan to the end of Ashad) and its quarters, by start year or by a date in it (default: today).",
            json!({ "year": { "type": "integer", "description": "BS year the fiscal year starts in" }, "date": date_prop("A BS date inside the fiscal year"), "tz": tz }),
            &[],
        ),
    ];
    json!({ "resultType": "complete", "tools": tools, "ttlMs": 86_400_000, "cacheScope": "public" })
}

/// Runs a tool. Tool failures (a bad date) are results with `isError`, so the model can read
/// and fix them; an unknown tool is a protocol error.
fn call(params: &Value) -> Result<Value, (i64, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or((INVALID_PARAMS, "missing tool name".to_owned()))?;
    let empty = json!({});
    let args = params.get("arguments").unwrap_or(&empty);
    let outcome =
        run_tool(name, args).ok_or_else(|| (INVALID_PARAMS, format!("unknown tool {name:?}")))?;
    Ok(match outcome {
        Ok(value) => json!({
            "resultType": "complete",
            "content": [{ "type": "text", "text": value.to_string() }],
            "structuredContent": value,
        }),
        Err(err) => {
            let doc = serde_json::to_value(crate::model::ErrorDoc::of(&err)).unwrap_or(Value::Null);
            json!({
                "resultType": "complete",
                "content": [{ "type": "text", "text": doc.to_string() }],
                "structuredContent": doc,
                "isError": true,
            })
        }
    })
}

fn s<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

fn need<'a>(args: &'a Value, key: &str) -> Result<&'a str, CliError> {
    s(args, key).ok_or_else(|| CliError::usage(format!("missing string argument {key:?}")))
}

fn int<T: TryFrom<u64>>(args: &Value, key: &str) -> Result<Option<T>, CliError> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_u64()
            .and_then(|n| T::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| {
                CliError::usage(format!("argument {key:?} must be a small positive integer"))
            }),
    }
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<Value, CliError> {
    serde_json::to_value(value).map_err(|err| CliError::usage(err.to_string()))
}

fn run_tool(name: &str, args: &Value) -> Option<Result<Value, CliError>> {
    let lenient = args
        .get("lenient")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let now = || today(s(args, "tz"));
    let result = match name {
        "today" => now().and_then(|d| to_json(&ops::day(d))),
        "date_info" => need(args, "date")
            .and_then(|t| parse_bs(t, lenient))
            .and_then(|d| to_json(&ops::day(d))),
        "bs_to_ad" | "ad_to_bs" => batch(name, args, lenient),
        "format_date" => (|| {
            let date = parse_bs(need(args, "date")?, lenient)?;
            let lang = if s(args, "lang") == Some("ne") {
                Lang::Ne
            } else {
                Lang::En
            };
            to_json(&ops::format(
                date,
                ops::Style::Pattern(need(args, "pattern")?),
                lang,
            ))
        })(),
        "parse_date" => need(args, "text")
            .and_then(|t| ops::parse(t, lenient))
            .and_then(|p| to_json(&p)),
        "calendar_month" => (|| {
            let (year, month) = if let Some(y) = int::<u16>(args, "year")? {
                (y, int::<u8>(args, "month")?)
            } else {
                let t = now()?;
                (t.year(), Some(t.month_number()))
            };
            to_json(&ops::calendar(year, month)?)
        })(),
        "holidays" | "events" => (|| {
            let t = now()?;
            let range = RangeArgs {
                from: s(args, "from").map(str::to_owned),
                to: s(args, "to").map(str::to_owned),
                year: int(args, "year")?,
                month: s(args, "month").map(parse_month).transpose()?,
            };
            if name == "holidays" {
                let default = year_of(t)?;
                to_json(&ops::holidays(range.resolve(t, lenient, default)?)?)
            } else {
                let default = parse_month(&format!("{}-{}", t.year(), t.month_number()))?;
                to_json(&ops::events(range.resolve(t, lenient, default)?)?)
            }
        })(),
        "next_holidays" => (|| {
            let from = match s(args, "from") {
                Some(t) => parse_bs(t, lenient)?,
                None => now()?,
            };
            to_json(&ops::next_holidays(from, int(args, "count")?.unwrap_or(1))?)
        })(),
        "add_to_date" => (|| {
            let date = parse_bs(need(args, "date")?, lenient)?;
            let overflow = if s(args, "overflow") == Some("overflow") {
                MonthOverflow::Overflow
            } else {
                MonthOverflow::Clamp
            };
            let amount = need(args, "amount")?.parse().map_err(CliError::usage)?;
            to_json(&ops::add(date, amount, overflow)?)
        })(),
        "date_diff" => (|| {
            let from = parse_bs(need(args, "from")?, lenient)?;
            let to = match s(args, "to") {
                Some(t) => parse_bs(t, lenient)?,
                None => now()?,
            };
            to_json(&ops::diff(from, to))
        })(),
        "fiscal_year" => (|| {
            let fy = match (int::<u16>(args, "year")?, s(args, "date")) {
                (Some(y), _) => FiscalYear::new(y),
                (None, Some(t)) => parse_bs(t, lenient)?.fiscal_year(),
                (None, None) => now()?.fiscal_year(),
            };
            to_json(&ops::fiscal(fy)?)
        })(),
        _ => return None,
    };
    Some(result)
}

fn year_of(date: NepaliDate) -> Result<NepaliDateRange, CliError> {
    NepaliDateRange::year(date.year()).map_err(|err| CliError::date(err, &date.year().to_string()))
}

fn batch(name: &str, args: &Value, lenient: bool) -> Result<Value, CliError> {
    let dates = args
        .get("dates")
        .and_then(Value::as_array)
        .ok_or_else(|| CliError::usage("missing array argument \"dates\""))?;
    let results = dates
        .iter()
        .map(|d| {
            let text = d.as_str().unwrap_or("");
            let one = if name == "bs_to_ad" {
                ops::to_ad(text, lenient)
            } else {
                ops::to_bs(text)
            };
            match one {
                Ok(c) => to_json(&c),
                Err(err) => to_json(&crate::model::ErrorDoc::of(&err)),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({ "schema": crate::model::SCHEMA, "results": results }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(v: &Value) -> Value {
        handle_line(&v.to_string()).unwrap_or(Value::Null)
    }

    #[test]
    fn legacy_handshake() {
        let r = ask(
            &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}),
        );
        assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
        let r = ask(
            &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2099-01-01"}}),
        );
        assert_eq!(r["result"]["protocolVersion"], LEGACY[0]);
        assert!(handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());
    }

    #[test]
    fn modern_discover_and_version_check() {
        let r = ask(
            &json!({"jsonrpc":"2.0","id":"d","method":"server/discover","params":{"_meta":{VERSION_KEY:"2026-07-28"}}}),
        );
        assert_eq!(r["result"]["supportedVersions"][0], "2026-07-28");
        let r = ask(
            &json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"_meta":{VERSION_KEY:"1900-01-01"}}}),
        );
        assert_eq!(r["error"]["code"], UNSUPPORTED_VERSION);
        assert_eq!(r["error"]["data"]["requested"], "1900-01-01");
    }

    #[test]
    fn tool_call_and_tool_error() {
        let r = ask(
            &json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"bs_to_ad","arguments":{"dates":["2081-04-15","2081-04-33"]}}}),
        );
        let results = &r["result"]["structuredContent"]["results"];
        assert_eq!(results[0]["ad"], "2024-07-30");
        assert_eq!(results[1]["error"]["code"], "invalid_day");
        let r = ask(
            &json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"date_info","arguments":{"date":"x"}}}),
        );
        assert_eq!(r["result"]["isError"], true);
        let r =
            ask(&json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"nope"}}));
        assert_eq!(r["error"]["code"], INVALID_PARAMS);
    }

    #[test]
    fn every_listed_tool_runs() {
        let list = tools_list();
        for t in list["tools"].as_array().into_iter().flatten() {
            let name = t["name"].as_str().unwrap_or("");
            assert!(run_tool(name, &json!({"date":"2081-04-15","dates":[],"text":"2081-04-15","pattern":"yyyy","amount":"1d","from":"2081-01-01","year":2081})).is_some(), "{name}");
        }
    }

    #[test]
    fn parse_error() {
        let r = handle_line("{not json").unwrap_or(Value::Null);
        assert_eq!(r["error"]["code"], PARSE_ERROR);
    }
}
