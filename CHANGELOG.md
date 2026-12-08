# Changelog

All notable changes to the `nepdate` command-line tool are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the tool follows
[Semantic Versioning](https://semver.org/). Its public interface is the commands, flags, exit
codes and JSON schema 1 ([`docs/json.md`](docs/json.md)). The tool has its own version line,
outside the NepDate SDK line; each release names the library version it is built on.

## [Unreleased]

## [1.0.0] - Unreleased

Built on `nepdate` 1.0.0 and `nepdate-patro` 1.0.0.

### Added

- Commands: `today`, `info`, `to-ad`, `to-bs`, `format`, `parse`, `validate`, `cal`, `holidays`,
  `events`, `next`, `add`, `diff`, `fy`, `ics`, `completions` and `mcp`.
- `--json` and `--ndjson` output with JSON schema 1; errors as JSON on stderr with stable codes.
- Bulk conversion from stdin, one date per line, with per-line errors.
- Devanagari names and digits with `--lang ne` or `-n`.
- An MCP server over stdio (`nepdate mcp`) with 13 read-only tools.
- Install scripts for Linux, macOS and Windows that check the release's SHA256SUMS and put
  `nepdate` on PATH.
