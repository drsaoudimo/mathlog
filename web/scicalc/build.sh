#!/usr/bin/env bash
# Build the Mathlog scientific calculator web page.
#
#   examples/scicalc.mlog  --(mlc check / run)-->  sanity
#   examples/scicalc.mlog  --(mljs build)------->  web/scicalc/dist/app.js
#   web/scicalc/index.html --(copy)------------->  web/scicalc/dist/index.html
#
# Used locally and as the Vercel build command (see vercel.json).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"

OUT="web/scicalc/dist"
rm -rf "$OUT"
mkdir -p "$OUT"

echo "== mlc check examples/scicalc.mlog"
cargo run --quiet --release --bin mlc -- check examples/scicalc.mlog

echo "== interpreter demo (examples/scicalc.mlog main)"
cargo run --quiet --release --bin mlc -- run examples/scicalc.mlog

echo "== mljs build -> $OUT/app.js"
cargo run --quiet --release --bin mljs -- build examples/scicalc.mlog -o "$OUT"

# mljs writes a generic index.html; replace it with the calculator UI
cp web/scicalc/index.html "$OUT/index.html"

# the generated JS must contain the engine entry points
for fn in calc calc_check env_set stmt_is_assign; do
  grep -q "function $fn(" "$OUT/app.js" || { echo "missing $fn in app.js"; exit 1; }
done

if command -v node >/dev/null 2>&1; then
  echo "== node smoke test"
  node -e '
    var fs = require("fs");
    var src = fs.readFileSync(process.argv[1], "utf8");
    // NB: app.js defines globals such as `log`, `exp`, `pow` — keep our names distinct
    var captured = []; var origWrite = process.stdout.write.bind(process.stdout);
    process.stdout.write = function (s) { captured.push(s); return true; };
    (0, eval)(src);
    process.stdout.write = origWrite;
    var demo = captured.join("");
    if (demo.indexOf("2 + 3 * 4 =\n14\n") < 0) { console.error("FAIL main() demo output:\n" + demo); process.exit(1); }
    var env = env_set("", "x", "2 + 3 * 4");
    var checks = [
      ["2 + 3 * 4", 14], ["10 / 4", 2.5], ["2 ^ 10", 1024], ["sqrt(16) + 5!", 124],
      ["0.1 + 0.2", 0.3], ["x * 2 + 5", 33], ["-2 ^ 2", -4]
    ];
    var bad = 0;
    checks.forEach(function (c) {
      var got = calc(c[0], env);
      if (got !== c[1]) { bad++; console.error("FAIL", c[0], "=>", got, "expected", c[1]); }
    });
    if (calc_check("2 +", env) !== "syntax error") { bad++; console.error("FAIL calc_check"); }
    if (!is_err(calc("1 / 0", env))) { bad++; console.error("FAIL div zero"); }
    console.log(bad ? "smoke test FAILED" : "smoke test OK (" + checks.length + " checks)");
    process.exit(bad ? 1 : 0);
  ' "$OUT/app.js"
fi

echo "== done: $OUT"
