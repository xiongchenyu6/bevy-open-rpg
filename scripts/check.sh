#!/usr/bin/env bash
# Everything that must hold before a commit. Run inside `nix develop`.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --target wasm32-unknown-unknown --features webgpu --bin love-rpg -- -D warnings
cargo test
python3 -m unittest discover -s tools -p 'test_*.py'
