#!/usr/bin/env bash
# Parité du backend Kotlin/JVM (Android) : compile le Kotlin généré avec
# kotlinc et compare sa sortie à l'interpréteur Mathlog.
# Usage: tests/kotlin_parity.sh [exemple.mlog ...]        (défaut: les 8 exemples)
# Requiert: kotlinc (Kotlin 2.x) et java sur le PATH.
set -euo pipefail
cd "$(dirname "$0")/.."

KOTLINC="${KOTLINC:-kotlinc}"
if ! command -v "$KOTLINC" >/dev/null 2>&1; then
  echo "kotlinc introuvable — installe le toolkit Kotlin (ou KOTLINC=/chemin/kotlinc)" >&2
  exit 2
fi

EXAMPLES="${*:-hello factorial arrays for_loop first_app foreach capabilities adhan}"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

printf 'fun main() { System.out.print(runMathlog()) }\n' > "$TMP/Runner.kt"

pass=0
fail=0
for f in $EXAMPLES; do
  src="examples/$f.mlog"
  if [ ! -f "$src" ]; then
    echo "$f: missing $src"
    fail=$((fail + 1))
    continue
  fi
  if ! cargo run --quiet --bin mlc -- kt "$src" > "$TMP/P.kt" 2>"$TMP/err"; then
    echo "$f: GEN_FAIL $(head -1 "$TMP/err")"
    fail=$((fail + 1))
    continue
  fi
  if ! "$KOTLINC" -nowarn -include-runtime -d "$TMP/out.jar" "$TMP/P.kt" "$TMP/Runner.kt" \
      > "$TMP/compile.log" 2>&1; then
    echo "$f: COMPILE_FAIL"
    grep -m2 -E "error:" "$TMP/compile.log" | sed 's/^/    /'
    fail=$((fail + 1))
    continue
  fi
  java -jar "$TMP/out.jar" > "$TMP/got.txt" 2>&1
  cargo run --quiet --bin mlc -- run "$src" > "$TMP/exp.txt" 2>/dev/null
  if diff -q "$TMP/exp.txt" "$TMP/got.txt" >/dev/null; then
    echo "$f: PASS ($(head -1 "$TMP/got.txt"))"
    pass=$((pass + 1))
  else
    echo "$f: OUTPUT_DIFF"
    diff "$TMP/exp.txt" "$TMP/got.txt" | head -6 | sed 's/^/    /'
    fail=$((fail + 1))
  fi
done

echo "KOTLIN PARITY: $pass/$((pass + fail))"
[ "$fail" -eq 0 ]