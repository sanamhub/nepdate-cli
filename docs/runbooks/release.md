# Releasing nepdate

1. On `main`, set `version` in `Cargo.toml` and move the `Unreleased` notes in `CHANGELOG.md`
   under `## [X.Y.Z] - YYYY-MM-DD`. Name the `nepdate` and `nepdate-patro` versions used.
2. Run the checks: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
   `cargo test --locked`, `cargo deny check`. Merge through a pull request.
3. Optional: run the `release` workflow by hand with `dry-run` on, to build every target first.
4. Tag the merged commit: `git tag vX.Y.Z && git push origin vX.Y.Z`. The workflow builds six
   archives, `SHA256SUMS` and attestations, and creates a draft release.
5. Check the draft: download the archive for your system, verify it with
   `sha256sum -c SHA256SUMS --ignore-missing` and `gh attestation verify <file> -R sanamhub/nepdate-cli`,
   then run `nepdate --version`, `nepdate`, `nepdate cal` and `nepdate to-ad 2081-04-15`.
6. Publish the draft. The install scripts follow `releases/latest`, so they serve it at once.
7. Check: `curl -LsSf https://raw.githubusercontent.com/sanamhub/nepdate-cli/main/install.sh | sh`
   on Linux or macOS and the PowerShell one-liner on Windows install the new version.
