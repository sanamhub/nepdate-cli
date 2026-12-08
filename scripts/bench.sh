#!/usr/bin/env bash
# Startup and bulk-conversion timings for a release build (targets in docs/design.md).
# Usage: scripts/bench.sh [path-to-nepdate]   (default: target/release/nepdate)
set -euo pipefail
bin="${1:-target/release/nepdate}"
runs=200
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

now_ns() { date +%s%N; }

# Startup: median wall time of one conversion, over $runs runs.
times=()
for _ in $(seq "$runs"); do
  t0=$(now_ns); "$bin" to-ad 2081-04-15 > /dev/null; t1=$(now_ns)
  times+=($(( (t1 - t0) / 1000 )))
done
median=$(printf '%s\n' "${times[@]}" | sort -n | awk '{a[NR]=$1} END {print a[int((NR+1)/2)]}')
echo "startup: median ${median} us over ${runs} runs"

# Bulk: 1,000,000 BS dates (every day from 2000-01-01, cycled) through stdin.
"$bin" to-bs --ndjson < /dev/null > /dev/null || true
awk 'BEGIN { n = 0; while (n < 1000000) for (m = 1; m <= 12 && n < 1000000; m++) for (d = 1; d <= 29 && n < 1000000; d++) { printf "%04d-%02d-%02d\n", 2000 + (n % 150), m, d; n++ } }' > "$tmp/bs.txt"
for mode in "" "--ndjson"; do
  t0=$(now_ns); "$bin" to-ad $mode < "$tmp/bs.txt" > "$tmp/out.txt"; t1=$(now_ns)
  echo "bulk to-ad ${mode:-text}: 1000000 lines in $(( (t1 - t0) / 1000000 )) ms ($(wc -l < "$tmp/out.txt") lines out)"
done
