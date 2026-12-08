#!/bin/sh
# Installs the latest nepdate release on Linux or macOS.
#
#   curl -LsSf https://raw.githubusercontent.com/sanamhub/nepdate-cli/main/install.sh | sh
#
# Environment:
#   NEPDATE_INSTALL_DIR  where to put the binary (default: $HOME/.local/bin)
#   NEPDATE_VERSION      a release tag such as v1.0.0 (default: the latest release)
#   NEPDATE_DOWNLOAD_URL a mirror holding the archives and SHA256SUMS (overrides both above)
#   NEPDATE_NO_MODIFY_PATH set to 1 to leave shell start-up files alone
#
# The archive is checked against the release's SHA256SUMS before anything is installed. If the
# install directory is not on PATH, one line adding it goes into the start-up file of the user's
# shell (zsh, bash, fish, or ~/.profile for others). Run the same command again to upgrade.
set -eu

repo="sanamhub/nepdate-cli"
dir="${NEPDATE_INSTALL_DIR:-$HOME/.local/bin}"

fail() {
  echo "nepdate install: $*" >&2
  exit 1
}

case "$(uname -s)" in
  Linux) os="unknown-linux-musl" ;;
  Darwin) os="apple-darwin" ;;
  *) fail "unsupported system $(uname -s); on Windows use install.ps1" ;;
esac
case "$(uname -m)" in
  x86_64 | amd64) arch="x86_64" ;;
  aarch64 | arm64) arch="aarch64" ;;
  *) fail "unsupported CPU $(uname -m)" ;;
esac
target="$arch-$os"

if [ -n "${NEPDATE_DOWNLOAD_URL:-}" ]; then
  base="$NEPDATE_DOWNLOAD_URL"
elif [ -n "${NEPDATE_VERSION:-}" ]; then
  base="https://github.com/$repo/releases/download/$NEPDATE_VERSION"
else
  base="https://github.com/$repo/releases/latest/download"
fi

if command -v curl > /dev/null 2>&1; then
  fetch() { curl --proto '=https' --tlsv1.2 -fsSL "$1" -o "$2"; }
elif command -v wget > /dev/null 2>&1; then
  fetch() { wget -q --https-only "$1" -O "$2"; }
else
  fail "needs curl or wget"
fi

if command -v sha256sum > /dev/null 2>&1; then
  sha() { sha256sum "$1" | cut -d ' ' -f 1; }
elif command -v shasum > /dev/null 2>&1; then
  sha() { shasum -a 256 "$1" | cut -d ' ' -f 1; }
else
  fail "needs sha256sum or shasum to check the download"
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT INT TERM

archive="nepdate-$target.tar.gz"
echo "Downloading $archive"
fetch "$base/$archive" "$tmp/$archive" || fail "download failed: $base/$archive"
fetch "$base/SHA256SUMS" "$tmp/SHA256SUMS" || fail "download failed: $base/SHA256SUMS"

want="$(grep " $archive\$" "$tmp/SHA256SUMS" | cut -d ' ' -f 1)"
[ -n "$want" ] || fail "$archive is not listed in SHA256SUMS"
got="$(sha "$tmp/$archive")"
[ "$want" = "$got" ] || fail "checksum mismatch for $archive: expected $want, got $got"

tar -xzf "$tmp/$archive" -C "$tmp"
mkdir -p "$dir"
install -m 755 "$tmp/nepdate-$target/nepdate" "$dir/nepdate" 2> /dev/null ||
  { cp "$tmp/nepdate-$target/nepdate" "$dir/nepdate" && chmod 755 "$dir/nepdate"; }

echo "Installed $("$dir/nepdate" --version) to $dir/nepdate"
case ":$PATH:" in
  *":$dir:"*) exit 0 ;;
esac
if [ -n "${NEPDATE_NO_MODIFY_PATH:-}" ]; then
  echo "Add $dir to your PATH to run nepdate from anywhere."
  exit 0
fi

# Appends a line to a file unless the file already has it.
add_line() {
  mkdir -p "$(dirname "$1")"
  if [ ! -f "$1" ] || ! grep -qxF "$2" "$1"; then
    printf '\n# nepdate\n%s\n' "$2" >> "$1"
  fi
  echo "Added $dir to PATH in $1"
}

line="export PATH=\"$dir:\$PATH\""
case "$(basename "${SHELL:-sh}")" in
  zsh) add_line "${ZDOTDIR:-$HOME}/.zshrc" "$line" ;;
  bash)
    add_line "$HOME/.bashrc" "$line"
    # macOS terminals start login shells, which read ~/.bash_profile and not ~/.bashrc.
    if [ "$os" = "apple-darwin" ]; then add_line "$HOME/.bash_profile" "$line"; fi
    ;;
  fish) add_line "${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/nepdate.fish" "fish_add_path \"$dir\"" ;;
  *) add_line "$HOME/.profile" "$line" ;;
esac
echo "Open a new terminal to run nepdate from anywhere."
