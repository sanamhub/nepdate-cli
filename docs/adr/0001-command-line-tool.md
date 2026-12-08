# ADR-0001: A command-line tool on the Rust crates, with JSON and MCP for agents

- **Status:** proposed
- **Date:** 2026-12-08
- **Approved by:** (pending)

## Context

The NepDate libraries answer BS questions inside a program. People in a terminal, shell scripts
and AI agents have no program to put them in. An agent asked "what is today's Nepali date" or
"when is Dashain in 2082" should run one command and read a fixed shape, not guess month lengths.
The owner set the goals on 2026-12-08: fast, as feature rich as the libraries, usable by people
and agents, easy to install on Windows, macOS and Linux.

## Decision

1. **A Rust binary named `nepdate` on the published `nepdate` and `nepdate-patro` crates**, in its
   own repository, `sanamhub/nepdate-cli`. It holds no calendar logic or data of its own.
2. **The Cargo package is `nepalidate-cli` and is not published to crates.io.** `nepdate-cli` there
   belongs to another author. The tool ships as prebuilt binaries; `cargo install --git` covers
   Rust users.
3. **Its own SemVer line, first release 1.0.0**, outside the SDK lockstep as hub ADR-0007 decision
   6 allows for apps. The public interface is the commands, flags, exit codes and JSON schema 1
   (`docs/json.md`). The changelog names the library version of each release.
4. **Every command has `--json`, and list and bulk commands `--ndjson`.** JSON carries both
   languages, ISO dates and `"schema": 1`; schema 1 only grows. Errors carry stable codes. Exit
   codes: 0, 1 invalid date, 2 usage, 3 no patro data.
5. **`nepdate mcp` is an MCP server over stdio in 1.0**, with a hand-written protocol loop on
   `serde_json` that answers both the `server/discover` era and the `initialize` era. Tools return
   the same JSON as `--json`. An agent skill file, `skills/nepdate/SKILL.md`, ships with it.
6. **Distribution: GitHub release archives for six targets with `SHA256SUMS` and build provenance
   attestations, plus `install.sh` and `install.ps1`** that verify the checksum. Homebrew, Scoop,
   winget and npm are not part of 1.0.
7. **Third-party dependencies are mature, widely used crates at least 14 days old**, with security
   fixes as the exception.

## Consequences

- One binary of about 2 MB with no runtime. A million-line bulk conversion takes under a second.
- The JSON schema and the MCP tool list become promises; a breaking change is schema 2 and a
  major release of the tool.
- Two MCP eras to keep working until the older one fades from clients.
- No package-manager presence at 1.0: users run an install script or download an archive.
- A library data update reaches users only through a CLI patch release.

## Alternatives considered

- **A binary target inside `nepdate-rust`:** couples the tool's interface and release cadence to
  the libraries' lockstep, and puts clap in the library workspace.
- **Publishing as `nepdate-tool` on crates.io:** adds a registry name to keep and a second install
  route for a tool most users will not install with Cargo.
- **cargo-dist for releases and installers:** less code to own, but a generated workflow with its
  own conventions beside the family's hand-written, SHA-pinned ones.
- **The official Rust MCP SDK:** brings an async runtime into a tool that reads stdin line by line.
- **No MCP, skill file only:** agents with a shell are served, but clients without one are not.
