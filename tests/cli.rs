//! Behaviour of the binary: exit codes, output modes, colour, stdin, and snapshots of what
//! people see. "Today" is fixed with `NEPDATE_TODAY` so the snapshots do not depend on the clock.

use assert_cmd::Command;
use insta::{assert_json_snapshot, assert_snapshot};
use serde_json::Value;

fn nepdate() -> Command {
    let mut cmd = Command::cargo_bin("nepdate").unwrap_or_else(|e| panic!("{e}"));
    cmd.env_remove("NO_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .env_remove("NEPDATE_LANG")
        .env("NEPDATE_TODAY", "2081-04-15")
        .env("COLUMNS", "100");
    cmd
}

fn stdout(args: &[&str]) -> String {
    let out = nepdate()
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap_or_else(|e| panic!("{e}"))
}

fn json(args: &[&str]) -> Value {
    serde_json::from_str(&stdout(args)).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn exit_codes() {
    nepdate()
        .args(["to-ad", "2081-04-15"])
        .assert()
        .success()
        .stdout("2024-07-30\n");
    nepdate().args(["to-ad", "2081-04-33"]).assert().code(1);
    nepdate().args(["to-ad", "--bogus"]).assert().code(2);
    nepdate()
        .args(["holidays", "--year", "2050"])
        .assert()
        .code(3);
    nepdate()
        .args(["validate", "-q", "2081-04-15", "2081-13-01"])
        .assert()
        .code(1)
        .stdout("");
    nepdate()
        .args(["validate", "-q", "2081-04-15"])
        .assert()
        .success();
}

#[test]
fn json_error_on_stderr() {
    let out = nepdate()
        .args(["info", "2081-04-33", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stdout, b"");
    let err: Value = serde_json::from_slice(&out.stderr).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(err["schema"], 1);
    assert_eq!(err["error"]["code"], "invalid_day");
    assert_eq!(err["error"]["input"], "2081-04-33");
}

#[test]
fn bulk_stdin_keeps_order_and_reports_bad_lines() {
    let out = nepdate()
        .args(["to-ad", "--ndjson"])
        .write_stdin("2081-04-15\n\nnot a date\n2081-01-01\n")
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.status.code(), Some(1));
    let lines: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or(Value::Null))
        .collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0]["ad"], "2024-07-30");
    assert_eq!(lines[1]["error"]["code"], "parse_invalid_character");
    assert_eq!(lines[2]["ad"], "2024-04-13");
}

#[test]
fn json_one_value_or_array() {
    assert!(json(&["to-bs", "2024-07-30", "--json"]).is_object());
    let arr = json(&["to-bs", "2024-07-30", "2024-04-13", "--json"]);
    assert_eq!(arr.as_array().map(Vec::len), Some(2));
    assert_eq!(arr[1]["bs"], "2081-01-01");
}

#[test]
fn no_colour_when_piped_or_no_color() {
    let piped = stdout(&["cal"]);
    assert!(!piped.contains('\u{1b}'));
    let forced = stdout(&["cal", "--color", "always"]);
    assert!(forced.contains('\u{1b}'));
    let out = nepdate()
        .args(["cal"])
        .env("NO_COLOR", "1")
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!String::from_utf8_lossy(&out.stdout).contains('\u{1b}'));
}

#[test]
fn nepali_output() {
    assert_eq!(stdout(&["to-ad", "2081-04-15", "-n"]), "२०२४-०७-३०\n");
    assert_eq!(
        stdout(&[
            "format",
            "2081-04-15",
            "--long",
            "--weekday",
            "--lang",
            "ne"
        ]),
        "मङ्गलवार, साउन १५, २०८१\n"
    );
}

#[test]
fn format_styles() {
    assert_eq!(
        stdout(&[
            "format",
            "2080-05-15",
            "--short",
            "--order",
            "dmy",
            "--sep",
            "dash",
            "--no-pad"
        ]),
        "15-5-2080\n"
    );
    assert_eq!(stdout(&["format", "2081-04-15", "yyyy'BS'"]), "2081BS\n");
    assert_eq!(
        stdout(&[
            "format",
            "2079-02-06",
            "--long",
            "--weekday",
            "--no-year",
            "--no-pad"
        ]),
        "Friday, Jestha 6\n"
    );
}

#[test]
fn lenient_flag() {
    assert_eq!(
        stdout(&["parse", "15 Shrawan 2081", "--lenient"]),
        "2081-04-15\n"
    );
    nepdate()
        .args(["parse", "15 Shrawan 2081"])
        .assert()
        .code(1);
}

#[test]
fn ics_is_valid_and_deterministic() {
    let a = stdout(&["ics", "--month", "2081-01", "--holidays-only"]);
    let b = stdout(&["ics", "--month", "2081-01", "--holidays-only"]);
    assert_eq!(a, b);
    assert!(a.starts_with("BEGIN:VCALENDAR\r\n"));
    assert!(a.ends_with("END:VCALENDAR\r\n"));
    assert!(a.contains("UID:bs-20810101@nepdate.com\r\n"));
    assert_eq!(
        a.matches("BEGIN:VEVENT").count(),
        a.matches("END:VEVENT").count()
    );
}

#[test]
fn completions() {
    assert!(stdout(&["completions", "bash"]).contains("nepdate"));
    assert!(stdout(&["completions", "powershell"]).contains("nepdate"));
}

#[test]
fn mcp_handshake_over_stdio() {
    let input = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"today","arguments":{}}}"#,
        "\n",
    );
    let out = nepdate()
        .arg("mcp")
        .write_stdin(input)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(out.status.success());
    let replies: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or(Value::Null))
        .collect();
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[0]["result"]["protocolVersion"], "2025-11-25");
    assert!(
        replies[1]["result"]["tools"]
            .as_array()
            .is_some_and(|t| t.len() >= 10)
    );
    assert_eq!(
        replies[2]["result"]["structuredContent"]["bs"],
        "2081-04-15"
    );
}

#[test]
fn snapshot_today() {
    assert_snapshot!(stdout(&[]));
}

#[test]
fn snapshot_cal() {
    assert_snapshot!("cal_en", stdout(&["cal", "2081", "1"]));
    assert_snapshot!("cal_ne", stdout(&["cal", "2081", "1", "-n"]));
    assert_snapshot!("cal_year", stdout(&["cal", "2081", "--year"]));
}

#[test]
fn snapshot_lists() {
    assert_snapshot!("next", stdout(&["next", "-c", "3"]));
    assert_snapshot!("holidays", stdout(&["holidays", "--month", "2081-06"]));
    assert_snapshot!("fy", stdout(&["fy", "2081"]));
    assert_snapshot!("diff", stdout(&["diff", "2081-01-01", "2082-04-15"]));
}

#[test]
fn snapshot_json_schema() {
    assert_json_snapshot!("info_json", json(&["info", "2081-01-01", "--json"]));
    assert_json_snapshot!("next_json", json(&["next", "--json"]));
    assert_json_snapshot!("fy_json", json(&["fy", "2081", "--json"]));
    assert_json_snapshot!(
        "diff_json",
        json(&["diff", "2081-04-32", "2081-06-01", "--json"])
    );
    assert_json_snapshot!("add_json", json(&["add", "2081-04-32", "+2m", "--json"]));
    assert_json_snapshot!(
        "format_json",
        json(&["format", "2081-04-15", "dd MMMM yyyy", "--json"])
    );
}

#[test]
fn snapshot_help() {
    assert_snapshot!("help", stdout(&["--help"]));
    assert_snapshot!("help_format", stdout(&["format", "--help"]));
}

/// Deserializes JSON and fails on a key that appears twice in one object, which
/// `serde_json::Value` would silently drop.
struct Unique;

impl<'de> serde::de::DeserializeSeed<'de> for Unique {
    type Value = ();
    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> serde::de::Visitor<'de> for Unique {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("JSON")
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        let mut seen = std::collections::HashSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !seen.insert(key.clone()) {
                return Err(serde::de::Error::custom(format!("duplicate key {key:?}")));
            }
            map.next_value_seed(Unique)?;
        }
        Ok(())
    }
    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        while seq.next_element_seed(Unique)?.is_some() {}
        Ok(())
    }
    fn visit_bool<E>(self, _: bool) -> Result<(), E> {
        Ok(())
    }
    fn visit_i64<E>(self, _: i64) -> Result<(), E> {
        Ok(())
    }
    fn visit_u64<E>(self, _: u64) -> Result<(), E> {
        Ok(())
    }
    fn visit_f64<E>(self, _: f64) -> Result<(), E> {
        Ok(())
    }
    fn visit_str<E>(self, _: &str) -> Result<(), E> {
        Ok(())
    }
    fn visit_unit<E>(self) -> Result<(), E> {
        Ok(())
    }
    fn visit_none<E>(self) -> Result<(), E> {
        Ok(())
    }
}

#[test]
fn json_objects_have_unique_keys() {
    use serde::de::DeserializeSeed;
    let commands: &[&[&str]] = &[
        &["today"],
        &["cal", "2081", "4"],
        &["cal", "2081", "--year"],
        &["holidays", "--year", "2081"],
        &["events"],
        &["next", "-c", "5"],
        &["fy", "2081"],
        &["add", "2081-04-15", "1m"],
        &["diff", "2081-01-01"],
        &["format", "2081-04-15", "D"],
        &["parse", "2081-04-15"],
        &["to-ad", "2081-04-15", "2081-01-01"],
        &["to-bs", "2024-07-30"],
    ];
    for args in commands {
        let mut all = args.to_vec();
        all.push("--json");
        let text = stdout(&all);
        let mut de = serde_json::Deserializer::from_str(&text);
        Unique
            .deserialize(&mut de)
            .unwrap_or_else(|e| panic!("{args:?}: {e}"));
    }
}
