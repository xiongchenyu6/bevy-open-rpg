#!/usr/bin/env bash
# Plays some thousand fights with the real rules and prints how often who wins. Run inside `nix develop`.
#   scripts/balance.sh [output folder]
set -euo pipefail
cd "$(dirname "$0")/.."
export SWEEP_OUT; SWEEP_OUT="$(realpath -m "${1:-screenshots/balance}")"
mkdir -p "$SWEEP_OUT"
cargo test --lib -- --ignored > "$SWEEP_OUT/log.txt" 2>&1 || { tail -40 "$SWEEP_OUT/log.txt"; exit 1; }
python3 tools/balance.py "$SWEEP_OUT"
