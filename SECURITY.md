# Security policy

## Supported versions

The latest release of `nepdate`. Older versions get no fixes.

## Reporting a vulnerability

Report privately through
[GitHub security advisories](https://github.com/sanamhub/nepdate-cli/security/advisories/new).
Don't open a public issue. Expect a first reply within a week.

Say which version is affected and how to reproduce it. A wrong date, holiday or tithi isn't a
security problem: open a bug report, or a data error in the hub
([`sanamhub/nepdate`](https://github.com/sanamhub/nepdate)).

The install scripts download only from this repository's GitHub releases over HTTPS and refuse
an archive whose SHA-256 does not match the release's `SHA256SUMS`. A way around that check is a
security problem.
