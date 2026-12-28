#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:-$ROOT/screenshots/terrain-harness}"

mkdir -p "$OUT"
cd "$ROOT"

echo "[terrain-harness] checking terrain categories against collision"
cargo test --lib terrain_ | tee "$OUT/tests.log"
# A filter that matches nothing also exits 0.
grep -q '^test result: ok\. [1-9]' "$OUT/tests.log"

echo "[terrain-harness] building deterministic offscreen capture"
cargo build --bin capture

echo "[terrain-harness] capturing the mixed-terrain scene"
log="$OUT/capture.log"
if ! RUST_LOG=warn cargo run --bin capture -- "$OUT" 1 terrain-harness >"$log" 2>&1; then
  tail -n 80 "$log"
  exit 1
fi
echo "[terrain-harness] inspect: $OUT/frame00000.png"
