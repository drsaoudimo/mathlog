#!/usr/bin/env bash
set -euo pipefail

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
cd "$ROOT"

# Mathlog's native target emits Rust only as the host ABI/runtime boundary;
# the browser engine and all document processing are in mathlog_browser.mlog.
cargo build --release --bin mlc
./target/release/mlc build browser/mathlog_browser.mlog --target rust -o browser/dist

printf 'Built %s/browser/dist/app\n' "$ROOT"
