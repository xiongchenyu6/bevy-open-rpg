#!/usr/bin/env bash
# The film at the top of the README, docs/showcase.webp, out of the capture tool's presets. Run inside `nix develop`; needs ffmpeg.
set -euo pipefail
cd "$(dirname "$0")/.."
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# first and last frame of a scene, every how many frames one is shown (2 is the true speed), preset, settings
scenes=(
  "64 100 2 rogue-title"
  "28 98 5 stage CAPTURE_STAGE=20"
  "100 184 2 stage CAPTURE_STAGE=20"
  "50 112 3 rogue-told-opening CAPTURE_STAGE=14"
  "14 84 2 battle-special CAPTURE_STAGE=3.5 CAPTURE_FOE=river_demon CAPTURE_PARTY=1"
  "30 66 3 rogue-told-story CAPTURE_STAGE=32 CAPTURE_PAGE=3"
  "150 206 2 battle-great CAPTURE_STAGE=5.1 CAPTURE_FOE=thunder_roc CAPTURE_PARTY=2"
  "40 76 3 rogue-atlas-last"
)

cargo build --quiet --bin capture
for i in "${!scenes[@]}"; do
  read -r _ last _ preset settings <<<"${scenes[i]}"
  mkdir "$work/$i"
  # shellcheck disable=SC2086 # the settings are several words
  env CAPTURE_SIZE=960x540 $settings target/debug/capture "$work/$i" $((last + 1)) "$preset" >"$work/$i.log" 2>&1 &
done
for job in $(jobs -p); do wait "$job" || { tail -n 20 "$work"/*.log; exit 1; }; done

n=0
for i in "${!scenes[@]}"; do
  read -r first last step _ <<<"${scenes[i]}"
  for f in $(seq "$first" "$step" "$last"); do
    ln -s "$(printf '%s/%d/frame%05d.png' "$work" "$i" "$f")" "$(printf '%s/%05d.png' "$work" "$n")"
    n=$((n + 1))
  done
done
ffmpeg -hide_banner -loglevel error -y -framerate 15 -i "$work/%05d.png" -vf scale=800:-2:flags=lanczos \
  -c:v libwebp_anim -quality 62 -compression_level 5 -loop 0 docs/showcase.webp
echo "docs/showcase.webp: $n pictures, $(stat -c %s docs/showcase.webp) bytes"
