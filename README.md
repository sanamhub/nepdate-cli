<p align="center">
  <img src="https://raw.githubusercontent.com/sanamhub/nepdate-cli/main/docs/assets/nepdate-cli-128.png" width="128" alt="NepDate CLI logo">
</p>

<h1 align="center">nepdate-cli</h1>

<p align="center">
  The Bikram Sambat (Nepali) calendar on the command line, for people, scripts and AI agents.
</p>

<p align="center">
  <a href="https://github.com/sanamhub/nepdate-cli/actions/workflows/ci.yml"><img src="https://github.com/sanamhub/nepdate-cli/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/sanamhub/nepdate-cli/releases"><img src="https://img.shields.io/github/v/release/sanamhub/nepdate-cli?sort=semver&label=release" alt="Latest release"></a>
  <a href="docs/json.md"><img src="https://img.shields.io/badge/JSON-schema%201-informational" alt="JSON schema 1"></a>
  <a href="#scripts-and-ai-agents"><img src="https://img.shields.io/badge/MCP-server-informational" alt="MCP server"></a>
  <a href="docs/design.md#msrv"><img src="https://img.shields.io/badge/MSRV-1.85-informational" alt="MSRV 1.85"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License: MIT"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#commands">Commands</a> ·
  <a href="#scripts-and-ai-agents">Scripts and AI agents</a> ·
  <a href="docs/json.md">JSON schema</a> ·
  <a href="https://nepdate.com/">nepdate.com</a>
</p>

`nepdate` converts BS dates to AD and back, formats and parses them, prints month calendars,
and answers what the patro says about a day: tithi, public holiday and events. Every command has
`--json` output with a fixed schema, and `nepdate mcp` serves the same answers to AI agents over
the Model Context Protocol. One static binary, about 2 MB, offline, with no runtime to install.

```console
$ nepdate
2081/04/15 BS  Tuesday, Shrawan 15, 2081
2024-07-30 AD
Tithi     Dashami
Holiday   no
Events    Kheer Khane Din, World Day Against Human Trafficking, International Friendship Day
Day       109 of 366, month has 32 days
Fiscal    2081/82 Q1

$ nepdate cal 2081 4
        Shrawan 2081
 Su  Mo  Tu  We  Th  Fr  Sa
          1   2   3   4   5
  6   7   8   9  10  11  12
 13  14  15  16  17  18  19
 20* 21  22  23  24  25  26
 27  28  29  30  31  32
AD 2024-07-16 to 2024-08-16
20  Bhoto Jatra (Valley Holiday)
```

Supported range: BS 1901-01-01 to 2199-12-30 (AD 1844-04-11 to 2143-04-12). Patro data (tithi,
holidays, events) covers BS 2077-01-01 to 2084-08-20; outside it those fields are empty and the
holiday commands exit with code 3.

## Install

Linux and macOS:

```bash
curl -LsSf https://raw.githubusercontent.com/sanamhub/nepdate-cli/main/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/sanamhub/nepdate-cli/main/install.ps1 | iex
```

Both download the latest release for your system, check it against the release's `SHA256SUMS`
and install `nepdate` to `~/.local/bin` or `%LOCALAPPDATA%\Programs\nepdate`. If that folder is
not on your PATH, they add it (your shell's start-up file, or the Windows user PATH), so
`nepdate` runs from anywhere in a new terminal. Set `NEPDATE_INSTALL_DIR` to choose another
folder, `NEPDATE_VERSION=v1.0.0` to pin a version, and `NEPDATE_NO_MODIFY_PATH=1` to leave PATH
alone.

To upgrade, run the same command again; `nepdate --version` shows what you have. To uninstall,
delete the `nepdate` binary and the PATH entry the installer added (a line under `# nepdate` in
your shell's start-up file, or the folder in the Windows user PATH).

Or download an archive from [GitHub Releases](https://github.com/sanamhub/nepdate-cli/releases):

| System | Archive |
|---|---|
| Linux x86_64, arm64 (static, any distribution) | `nepdate-x86_64-unknown-linux-musl.tar.gz`, `nepdate-aarch64-unknown-linux-musl.tar.gz` |
| macOS Apple silicon, Intel | `nepdate-aarch64-apple-darwin.tar.gz`, `nepdate-x86_64-apple-darwin.tar.gz` |
| Windows x64, arm64 | `nepdate-x86_64-pc-windows-msvc.zip`, `nepdate-aarch64-pc-windows-msvc.zip` |

Every file has a build provenance attestation: `gh attestation verify <file> -R sanamhub/nepdate-cli`
shows that this repository's release workflow built it.

From source, with Rust 1.85 or later:

```bash
cargo install --locked --git https://github.com/sanamhub/nepdate-cli
```

The `nepdate` crate on crates.io is the library, not this tool.

## Commands

| Command | Does |
|---|---|
| `nepdate`, `nepdate today` | Today in BS and AD, with tithi, holiday and events |
| `nepdate info 2081-04-15` | Everything about one day, including fiscal year and quarter |
| `nepdate to-ad 2081-04-15` | BS to AD; many dates as arguments or one per line on stdin |
| `nepdate to-bs 2024-07-30` | AD to BS; same input rules |
| `nepdate format 2081-04-15 'dd MMMM yyyy'` | Pattern tokens, or `--short` and `--long` styles |
| `nepdate parse '15 Shrawan 2081' --lenient` | Text to a canonical date |
| `nepdate validate 2081-04-33` | Exit 0 if every input is valid, 1 otherwise |
| `nepdate cal [YEAR [MONTH]]`, `cal 2081 --year` | Month or year calendar, holidays marked |
| `nepdate holidays --year 2081` | Public holidays in a range |
| `nepdate events --month 2081-06` | Days with events in a range |
| `nepdate next -c 3` | The next public holidays and how many days away |
| `nepdate add 2081-04-32 +2m` | Add days, weeks, months or years |
| `nepdate diff 2081-01-01 2082-04-15` | Days, and years, months and days, between two dates |
| `nepdate fy 2081` | Fiscal year range and quarters |
| `nepdate ics --year 2082 > holidays.ics` | iCalendar file for calendar apps |
| `nepdate completions bash` | Shell completions (bash, zsh, fish, PowerShell, elvish) |
| `nepdate mcp` | MCP server over stdio |

`nepdate <command> --help` shows every flag with examples. Dates are BS unless a command says AD,
written `2081-04-15`, `2081/04/15` or `२०८१/०४/१५`. Format tokens and parsing rules are the
NepDate spec's ([formatting](https://github.com/sanamhub/nepdate/blob/main/spec/FORMATTING.md),
[parsing](https://github.com/sanamhub/nepdate/blob/main/spec/PARSING.md)).

Common flags:

| Flag | Effect |
|---|---|
| `--json` | One JSON value on stdout ([schema](docs/json.md)) |
| `--ndjson` | One JSON object per line, for bulk input and lists |
| `-n`, `--lang ne` | Devanagari names and digits in text output (`NEPDATE_LANG=ne` sets it too) |
| `--color auto\|always\|never` | Colour only on a terminal by default; `NO_COLOR` turns it off |
| `--tz ZONE` | Time zone for "today"; default `Asia/Kathmandu` |
| `--lenient` | Accept day-month-year, month names and `गते` when reading BS dates |
| `--line-buffered` | Flush each bulk output line, for a program that writes one date and waits |

Exit codes: 0 success, 1 an invalid date (in bulk mode, at least one line failed), 2 a usage
error, 3 no patro data for the requested range.

## Scripts and AI agents

```console
$ nepdate to-bs 2024-07-30 --json
{
  "schema": 1,
  "input": "2024-07-30",
  "bs": "2081-04-15",
  "ad": "2024-07-30",
  "weekday": { "en": "Tuesday", "ne": "मङ्गलवार" }
}

$ cat dates.txt | nepdate to-ad --ndjson > converted.ndjson
```

JSON carries every name in both languages, dates as ISO strings, and a `"schema": 1` field that
only grows within schema 1. Errors are JSON on stderr with a stable `code`; in bulk mode a bad
line becomes an error object at its position and the rest still convert. Full shapes:
[`docs/json.md`](docs/json.md).

For agents that speak MCP, add `nepdate mcp` as a stdio server. For example, in a client's JSON
configuration:

```json
{ "mcpServers": { "nepdate": { "command": "nepdate", "args": ["mcp"] } } }
```

It offers 13 read-only tools (`today`, `date_info`, `bs_to_ad`, `ad_to_bs`, `format_date`,
`parse_date`, `calendar_month`, `holidays`, `events`, `next_holidays`, `add_to_date`,
`date_diff`, `fiscal_year`) whose structured results are the same JSON as `--json`. For agents
with a shell, [`skills/nepdate/SKILL.md`](skills/nepdate/SKILL.md) says which command answers
which question.

## Performance

Measured on a Windows 11 laptop, release build (`scripts/bench.sh`):

| Case | Result |
|---|---|
| One conversion, process start to exit | 1 ms over an empty Rust program (process creation on this machine is 15.7 ms) |
| 1,000,000 BS dates to AD, stdin to stdout, text | 0.38 s |
| Same, `--ndjson` | 0.79 s |
| Binary size, x86_64 Windows | 1.8 MB |

## Build

Rust 1.100 is pinned in `rust-toolchain.toml`; the minimum supported version is 1.85.

```bash
cargo build --release
cargo test
```

Design and decisions: [`docs/design.md`](docs/design.md), [`docs/adr/`](docs/adr/README.md).

## Repository

| Path | Holds |
|---|---|
| `src/` | The tool; [`docs/design.md`](docs/design.md) maps the modules |
| `tests/` | CLI tests, snapshots, and the NepDate shared test data |
| `skills/nepdate/` | Agent skill for assistants with a shell |
| `docs/` | Design, JSON schema, [ADRs](docs/adr/README.md), release runbook |
| `install.sh`, `install.ps1` | Installers |

[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md) · [Code of conduct](CODE_OF_CONDUCT.md)

<!-- family:start -->
## NepDate elsewhere

The same calendar, with the same answers, as libraries for [Rust](https://github.com/sanamhub/nepdate-rust), [TypeScript](https://github.com/sanamhub/nepdate-typescript), [Python](https://github.com/sanamhub/nepdate-python), [PHP](https://github.com/sanamhub/nepdate-php), [Java](https://github.com/sanamhub/nepdate-java), [Dart](https://github.com/sanamhub/nepdate-dart), [Kotlin](https://github.com/sanamhub/nepdate-kotlin), [Go](https://github.com/sanamhub/nepdate-go), [Swift](https://github.com/sanamhub/nepdate-swift), [C++](https://github.com/sanamhub/nepdate-cpp), [C](https://github.com/sanamhub/nepdate-c), [Ruby](https://github.com/sanamhub/nepdate-ruby), [Zig](https://github.com/sanamhub/nepdate-zig) and C#. Every library is listed at [nepdate.com](https://nepdate.com/).

For people rather than code: [MitiBar](https://nepdate.com/mitibar/) puts today's date on the Windows, macOS and Linux desktop, and [patro.nepdate.com](https://patro.nepdate.com/) is the calendar on the web.
<!-- family:end -->

## Data and license

`nepdate-cli` is built on the [`nepdate`](https://crates.io/crates/nepdate) and
[`nepdate-patro`](https://crates.io/crates/nepdate-patro) crates and adds no calendar logic of its
own. The calendar data and conversion rules come from [NepDate](https://nepdate.com). A wrong
date, holiday or tithi is a data issue for [sanamhub/nepdate](https://github.com/sanamhub/nepdate).

MIT ([`LICENSE`](LICENSE)); the data notice of the `nepdate` crates applies. Not affiliated with
the Government of Nepal. Holiday data is informational.
