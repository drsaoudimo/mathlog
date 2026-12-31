#!/usr/bin/env bash
# Build the graphical Mathlog browser and its generated JavaScript runtime.
# The browser engine is browser/mathlog_web.mlog + browser/js_subset.mlog;
# browser/index.html is only the graphical Host shell.
set -euo pipefail

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
cd "$ROOT"

# The sandbox keeps a temporary Rust toolchain outside PATH.  Normal development
# machines simply use their installed cargo.
if ! command -v cargo >/dev/null 2>&1 && [ -x /tmp/mathlog-rust/toolchain/bin/cargo ]; then
  export PATH="/tmp/mathlog-rust/toolchain/bin:$PATH"
  export LD_LIBRARY_PATH="/tmp/mathlog-rust/toolchain/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi

cargo build --release --bin mlc
./target/release/mlc check browser/mathlog_web.mlog

# Replace the old native text-browser artifact with the web deliverable.
rm -rf browser/dist
./target/release/mlc build browser/mathlog_web.mlog --target js -o browser/dist
cp browser/index.html browser/dist/index.html

for fn in js_exec js_dispatch browser_open browser_dispatch browser_back browser_forward; do
  grep -q "function $fn(" browser/dist/app.js || {
    echo "missing generated Mathlog function: $fn" >&2
    exit 1
  }
done

if command -v node >/dev/null 2>&1; then
  node browser/smoke.js browser/dist/app.js
  node browser/ui_smoke.js browser/dist/app.js browser/dist/index.html
else
  echo "node is not installed; skipped generated-JavaScript runtime smoke test" >&2
fi

printf 'Built graphical browser: %s/browser/dist/index.html\n' "$ROOT"
