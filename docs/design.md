# nepdate CLI: design

A command-line tool for the Bikram Sambat calendar, built on the `nepdate` and `nepdate-patro`
1.0 crates. For people in a terminal and for scripts and AI agents. Every answer comes from the
libraries; the tool adds no calendar logic of its own. Decisions are in
[ADR-0001](adr/0001-command-line-tool.md); the JSON shapes are in [`json.md`](json.md).

Limits come from the libraries: dates BS 1901-01-01 to 2199-12-30 (AD 1844-04-11 to
2143-04-12), patro data BS 2077-01-01 to 2084-08-20.

## Names

| Thing | Name |
|---|---|
| Repository | `sanamhub/nepdate-cli` |
| Binary | `nepdate` |
| Cargo package | `nepalidate-cli`, `publish = false` |

`nepdate-cli` on crates.io belongs to another author and ships a `nepdate-cli` binary, so the
package takes another name. The binary `nepdate` clashes with nothing: the library crates have no
binary.

## Commands

| Command | Does | Library call |
|---|---|---|
| `nepdate`, `today` | Today in BS and AD, tithi, holiday, events | `NepaliDate::today`, `today_in`, `nepdate_patro::info` |
| `info [DATE]` | Everything about one day | core + patro |
| `to-ad [DATE...]` | BS to AD; stdin with no argument or `-` | `try_parse`, `to_gregorian` |
| `to-bs [DATE...]` | AD to BS; same | `GregorianDate::new`, `TryFrom` |
| `format DATE PATTERN` | `FORMATTING.md` §5 tokens, or `--short`, `--long` | `format_pattern`, `short`, `long` |
| `parse TEXT...` | Strict, or `--lenient` | `try_parse`, `try_parse_lenient` |
| `validate [DATE...]` | Exit 0 when all valid | `try_parse` |
| `cal [YEAR [MONTH]]` | Month grid, or `--year` for 12 | `NepaliDateRange::month`, patro |
| `holidays`, `events` | Days in a range (`--from --to`, `--year`, `--month`) | `public_holidays`, `info` |
| `next [-c N]` | Next public holidays | `public_holidays` |
| `add DATE AMOUNT` | `+10d`, `-2w`, `3m`, `-1y`; `--overflow clamp\|overflow` | `checked_add_*` |
| `diff A [B]` | `DateDiff` from A to B (default today) | `diff` |
| `fy [YEAR]` | Fiscal year and quarters | `FiscalYear` |
| `ics` | RFC 5545 all-day events, deterministic output | patro |
| `completions SHELL` | bash, zsh, fish, PowerShell, elvish | `clap_complete` |
| `mcp` | MCP server over stdio | all of the above |

`NEPDATE_TODAY=YYYY-MM-DD` (BS) fixes "today" for reproducible scripts and the tests.

## Output

| Mode | Shape |
|---|---|
| Text (default) | Aligned text; colour only on a terminal |
| `--json` | One JSON value |
| `--ndjson` | One JSON object per line |

- Text with `--lang ne` (`-n`, or `NEPDATE_LANG=ne`) uses Devanagari names and digits. JSON always
  carries both languages.
- Errors go to stderr: text, or a JSON error object in the JSON modes. In bulk mode a bad line is
  an error object in the stream at its position and the rest still convert.
- Colour: `--color auto|always|never`; `auto` follows `anstream`, which honours a terminal check,
  `NO_COLOR`, `CLICOLOR_FORCE` and `TERM=dumb`. Without colour, a calendar marks holidays with
  `*` and today with `<`.
- Bulk output is block buffered. `--line-buffered` flushes per line for a program that writes one
  date and waits for the answer.
- A closed stdout pipe (`nepdate to-ad < big | head`) ends with exit 0 and no message.

Exit codes: 0 success, 1 invalid date (bulk: any line), 2 usage error, 3 no patro data.

## Code layout

| Path | Holds |
|---|---|
| `src/main.rs` | Calls `nepalidate_cli::main` and nothing else |
| `src/lib.rs` | Argument parsing, `mcp` and `completions`, exit codes |
| `src/cli.rs` | clap definitions; amounts and `YEAR-MONTH` are parsed here into types |
| `src/commands/` | Handlers: `date.rs`, `calendar.rs`, `bulk.rs` |
| `src/ops.rs` | What each command computes, shared by the CLI and MCP |
| `src/model.rs` | JSON schema 1 structs |
| `src/output.rs`, `src/render.rs` | Where output goes, and text rendering |
| `src/input.rs`, `src/error.rs`, `src/ics.rs`, `src/mcp.rs` | Parsing, errors, iCalendar, MCP |

BS dates stay strings until a handler parses them, because the strict or lenient parser is a
global flag and a bulk run must report each bad line without stopping. Handlers write through
`Output`, which owns a `dyn Write`, and bulk commands read from a `dyn BufRead`, so unit tests
run them in memory. Errors are one `CliError` with a stable code, not `anyhow`: the code is part
of JSON schema 1.

## MCP

`nepdate mcp` reads newline-delimited JSON-RPC 2.0 on stdin. It answers both MCP eras:
`server/discover` and per-request `_meta` protocol versions (2026-07-28), and the `initialize`
handshake (2025-11-25, 2025-06-18, 2025-03-26, 2024-11-05). An unknown modern version gets error
-32022 with the supported list. Tool failures are results with `isError: true` and the JSON error
object, so a model can read and fix its input. The protocol loop is hand-written on `serde_json`;
the Rust MCP SDK would add an async runtime to a tool that needs none.

## Performance

| Target | Measured (Windows 11 laptop, release) |
|---|---|
| Startup under 2 ms over an empty Rust binary | 0.8 to 1.2 ms over 15.7 ms process creation |
| 1,000,000 lines BS to AD under 1 s | 0.38 s text, 0.79 s `--ndjson` |
| Stripped binary under 3 MB | 1.8 MB |

`scripts/bench.sh` measures the bulk cases. The NDJSON hot path writes each line field by field;
a unit test checks the bytes equal `serde_json`'s.

## Dependencies

Mature, widely used crates only. Third-party versions are at least 14 days old when added; the
exceptions are the NepDate crates and `serde_json` 1.0.157, which fixes RUSTSEC-2026-0649 and
0650.

| Crate | Use |
|---|---|
| `nepdate` (feature `jiff`), `nepdate-patro` | Dates, today, patro |
| `jiff` | Time zone for `--tz` (same features as `nepdate`'s) |
| `clap` (derive, env), `clap_complete` | Arguments, help, completions |
| `serde`, `serde_json` | JSON output and MCP |
| `anstream`, `anstyle` | Colour and terminal detection (already in clap's tree) |
| `unicode-width` | Column alignment with Devanagari |
| `assert_cmd`, `insta` (dev) | CLI and snapshot tests |

## Versioning

Own SemVer line starting at 1.0.0, outside the SDK lockstep (hub ADR-0007 decision 6). The
public interface is the commands, flags, exit codes and JSON schema 1. A library data update is a
patch release; a new command or field is a minor.

## MSRV

1.85 (edition 2024), the libraries' and clap's minimum. CI builds it. The dev toolchain is 1.100.

## Distribution

| Channel | Status |
|---|---|
| GitHub release archives for 6 targets, `SHA256SUMS`, provenance attestations | `release.yml`, drafts only |
| `install.sh` (Linux, macOS), `install.ps1` (Windows), checksum verified | In this repository |
| `cargo install --git` | Works now |
| crates.io, cargo-binstall, Homebrew, Scoop, winget, npm | Not planned for 1.0 |

Targets: `x86_64` and `aarch64` for Linux (musl, static), macOS and Windows (MSVC).

The release workflow is hand-written in the family's style (pinned action SHAs, least-privilege
jobs, a draft the maintainer publishes) rather than generated by cargo-dist, so review and
Scorecard see the same kind of workflow as in the other repositories.

## Tests

- Unit tests: input parsing, amounts, ICS escaping and folding, MCP protocol, bulk mode against
  an in-memory reader and writer, NDJSON fast path against `serde_json`.
- `tests/vectors.rs`: the binary against the hub vectors in `tests/vectors/`: all 1,018 rows of
  `csharp-golden/dates.tsv` both ways and through `info`, `format-pattern.tsv` (except the D-04
  rows), `parse.tsv` strict and lenient, and the `PATRO.md` §4 anchors.
- `tests/cli.rs`: exit codes, JSON on stderr, bulk stdin, colour rules, Nepali output, ICS,
  completions, an MCP session, unique JSON keys, and `insta` snapshots of text, JSON and help.
