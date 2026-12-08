# Contributing

Bug reports, fixes and documentation improvements are welcome. For a new command, flag or JSON
field, open an issue first so the design can be agreed before you write code.

This project follows the [Code of Conduct](CODE_OF_CONDUCT.md). Report security problems as
described in [SECURITY.md](SECURITY.md), not in a public issue.

## Scope

The tool computes nothing about the calendar itself: every answer comes from the
[`nepdate`](https://crates.io/crates/nepdate) and
[`nepdate-patro`](https://crates.io/crates/nepdate-patro) crates. A wrong date, holiday or tithi
is an issue for the hub, [`sanamhub/nepdate`](https://github.com/sanamhub/nepdate). The vectors
in `tests/vectors/` are copied from the hub's `spec/vectors/` at the commit in
`tests/vectors/HUB_COMMIT`; never edit them by hand.

## Setup

Rust 1.100 is pinned in [`rust-toolchain.toml`](rust-toolchain.toml); rustup installs it on first
use. The checks CI runs:

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo deny check        # optional locally: cargo install cargo-deny --locked
```

Snapshot tests use [insta](https://insta.rs). After an intended output change, run
`cargo insta review` (or `INSTA_UPDATE=always cargo test`) and check every changed snapshot.

## Pull requests

- Keep a pull request to one change.
- Add or update a test for any behaviour change.
- JSON schema 1 only grows: a new field is fine, a renamed or removed one waits for schema 2.
  Update [`docs/json.md`](docs/json.md) with the change.
- Add a line to the `Unreleased` section of [`CHANGELOG.md`](CHANGELOG.md) for anything a user
  would notice.
- A significant decision gets an ADR in [`docs/adr/`](docs/adr/README.md). Accepted ADRs are not
  edited; a later ADR supersedes an earlier one.
- A new dependency needs an ADR, and a third-party version at least 14 days old.
- CI must pass on Windows, Linux and macOS.

## Commit messages

[Conventional Commits](https://www.conventionalcommits.org/): `type(scope): summary`, imperative,
lower case, no trailing period. Types: `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `build`,
`ci`, `perf`. The body says why, not what.

## Releasing

Releases are described in [`docs/runbooks/release.md`](docs/runbooks/release.md). Do not tag or
publish without the maintainer.
