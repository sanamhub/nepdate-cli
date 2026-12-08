//! The binary against the hub's vectors in `tests/vectors/` (copied from the hub's
//! `spec/vectors/` at the commit in `tests/vectors/HUB_COMMIT`). Each suite runs one process:
//! bulk stdin for conversion, `nepdate mcp` for the per-row commands.

use std::collections::HashMap;

use assert_cmd::Command;
use serde_json::{Value, json};

fn rows(file: &str) -> Vec<Vec<String>> {
    let path = format!("{}/tests/vectors/{file}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1) // header
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

fn nepdate() -> Command {
    let mut cmd = Command::cargo_bin("nepdate").unwrap_or_else(|e| panic!("{e}"));
    cmd.env_remove("NO_COLOR")
        .env_remove("NEPDATE_LANG")
        .env("NEPDATE_TODAY", "2081-04-15");
    cmd
}

fn ndjson(args: &[&str], stdin: String) -> Vec<Value> {
    let out = nepdate()
        .args(args)
        .write_stdin(stdin)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect()
}

/// Sends tool calls to `nepdate mcp` in one process and returns the structured results by id.
fn mcp(calls: &[(String, Value)]) -> HashMap<u64, Value> {
    let mut input = String::new();
    for (i, (name, args)) in calls.iter().enumerate() {
        let req = json!({"jsonrpc":"2.0","id":i,"method":"tools/call","params":{"name":name,"arguments":args}});
        input.push_str(&req.to_string());
        input.push('\n');
    }
    ndjson(&["mcp"], input)
        .into_iter()
        .map(|r| {
            (
                r["id"].as_u64().unwrap_or(u64::MAX),
                r["result"]["structuredContent"].clone(),
            )
        })
        .collect()
}

#[test]
fn dates_bs_to_ad_and_back() {
    let rows = rows("csharp-golden-dates.tsv");
    assert!(rows.len() > 1000);
    let column = |i: usize| {
        rows.iter()
            .map(|r| r[i].as_str())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (bs, ad) = (column(0), column(1));
    let to_ad = ndjson(&["to-ad", "--ndjson"], bs);
    let to_bs = ndjson(&["to-bs", "--ndjson"], ad);
    assert_eq!(to_ad.len(), rows.len());
    assert_eq!(to_bs.len(), rows.len());
    for ((row, a), b) in rows.iter().zip(&to_ad).zip(&to_bs) {
        assert_eq!(a["ad"], row[1].as_str(), "to-ad {}", row[0]);
        assert_eq!(a["weekday"]["en"], row[2].as_str(), "weekday {}", row[0]);
        assert_eq!(b["bs"], row[0].as_str(), "to-bs {}", row[1]);
    }
}

#[test]
fn dates_info() {
    let rows = rows("csharp-golden-dates.tsv");
    let calls: Vec<_> = rows
        .iter()
        .map(|r| ("date_info".to_owned(), json!({"date": r[0]})))
        .collect();
    let got = mcp(&calls);
    for (i, row) in rows.iter().enumerate() {
        let d = &got[&(i as u64)];
        assert_eq!(d["ad"], row[1].as_str(), "{}", row[0]);
        assert_eq!(d["day_of_year"].to_string(), row[3], "{}", row[0]);
        assert_eq!(d["month_length"].to_string(), row[4], "{}", row[0]);
        assert_eq!(d["long"]["en"], row[8].as_str(), "{}", row[0]);
        assert_eq!(d["long"]["ne"], row[10].as_str(), "{}", row[0]);
    }
}

#[test]
fn format_patterns() {
    let rows = rows("csharp-golden-format-pattern.tsv");
    let calls: Vec<_> = rows
        .iter()
        .map(|r| {
            (
                "format_date".to_owned(),
                json!({"date": r[0], "pattern": r[1]}),
            )
        })
        .collect();
    let got = mcp(&calls);
    let mut checked = 0;
    for (i, row) in rows.iter().enumerate() {
        // D-04 (spec/PARITY.md): MMM for Ashad and Ashoj is Asa and Aso, not C#'s Ash.
        if row[1].contains("MMM") && !row[1].contains("MMMM") && row[2].contains("Ash") {
            continue;
        }
        assert_eq!(
            got[&(i as u64)]["text"],
            row[2].as_str(),
            "{} {:?}",
            row[0],
            row[1]
        );
        checked += 1;
    }
    assert!(checked > 400, "{checked}");
}

/// `ERR:InvalidDay` in the spec vectors is the code `invalid_day` in JSON schema 1.
fn code(expected: &str) -> String {
    let kind = expected.trim_start_matches("ERR:");
    let mut snake = String::new();
    for (i, c) in kind.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            snake.push('_');
        }
        snake.push(c.to_ascii_lowercase());
    }
    let parse_kind = [
        "invalid_character",
        "wrong_group_count",
        "number_too_long",
        "ambiguous",
        "unrecognized",
    ];
    if parse_kind.contains(&snake.as_str()) {
        format!("parse_{snake}")
    } else {
        snake
    }
}

#[test]
fn parse_strict_and_lenient() {
    let rows = rows("parse.tsv");
    let mut calls = Vec::new();
    for r in &rows {
        calls.push((
            "parse_date".to_owned(),
            json!({"text": r[0], "lenient": false}),
        ));
        calls.push((
            "parse_date".to_owned(),
            json!({"text": r[0], "lenient": true}),
        ));
    }
    let got = mcp(&calls);
    for (i, row) in rows.iter().enumerate() {
        for (j, want) in [&row[1], &row[2]].into_iter().enumerate() {
            let r = &got[&((2 * i + j) as u64)];
            if want.starts_with("ERR") {
                assert_eq!(
                    r["error"]["code"],
                    code(want).as_str(),
                    "{:?} lenient={}",
                    row[0],
                    j == 1
                );
            } else {
                assert_eq!(r["bs"], want.as_str(), "{:?} lenient={}", row[0], j == 1);
            }
        }
    }
}

/// spec/PATRO.md §4.
#[test]
fn patro_anchors() {
    let cases: [(&str, Option<&str>, bool, &[&str]); 6] = [
        (
            "2081-01-01",
            Some("Panchami"),
            true,
            &["New Year", "Mesh Sankranti", "Bisket Jatra"],
        ),
        ("2081-01-02", Some("Shashthi"), false, &[]),
        ("2081-02-15", Some("Panchami"), true, &["Republic Day"]),
        (
            "2080-11-01",
            Some("Chaturthi"),
            false,
            &[
                "Mangala Chauthi Brata",
                "People's War Day",
                "Tilakund Chauthi",
                "Kumbha Sankranti",
                "World Radio Day",
            ],
        ),
        (
            "2081-04-15",
            Some("Dashami"),
            false,
            &[
                "Kheer Khane Din",
                "World Day Against Human Trafficking",
                "International Friendship Day",
            ],
        ),
        ("2070-06-15", None, false, &[]),
    ];
    for (date, tithi, holiday, events) in cases {
        let out = nepdate()
            .args(["info", date, "--json"])
            .output()
            .unwrap_or_else(|e| panic!("{e}"));
        let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}"));
        let p = &v["patro"];
        assert_eq!(p["tithi"]["en"].as_str(), tithi, "{date}");
        assert_eq!(p["public_holiday"], holiday, "{date}");
        let got: Vec<&str> = p["events"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|e| e["en"].as_str())
            .collect();
        assert_eq!(got, events, "{date}");
    }
}
