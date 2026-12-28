# AGENTS.md

Guidance for coding agents working in this repository.

## What this repo is

**love-rpg** (御剑行 · 轮回) is a 2D turn-based xianxia roguelike RPG built code-first in
**Bevy 0.19.1**. It is a single Cargo package (edition 2024), not a workspace. There is one mode:
a run of 41 stages over seven chapters.

- `STRUCTURE.md` is the architecture source of truth. Read it before changing modules, and update it
  when module ownership, state, asset contracts or verification commands change.
- `GAME_SCOPE.md` holds the story and content scope.
- `ASSETS.md` lists the shipped art and its contracts.
- `IMPLEMENTATION_PLAN.md` is the work in progress: the painted overworld that replaces the tile grid.
- `MEMORY.md` holds findings that are expensive to rediscover.
- Use the `engine-guide` skill (`bevy.md`) for Bevy work and the `asset-gen` skill for art, 3D and
  audio. Check any Bevy API against the installed source under `~/.cargo/registry/src/`.

## Commands

Build and run inside `nix develop` or direnv: Wayland, libxkbcommon and the Vulkan loader come from
`flake.nix` through `LD_LIBRARY_PATH`.

```bash
cargo fmt
cargo check --all-targets   # fix compiler and Bevy API errors here first
cargo test --lib            # gameplay and content invariants
cargo build
cargo run                   # desktop (needs WAYLAND_DISPLAY)
bash scripts/run_audit.sh   # end-to-end: a full run through all 41 stages
```

CI builds and publishes the web version on every push to main. It does not run the Rust tests, so run
`cargo test --lib` and the audit before pushing.

### Offscreen capture

Screenshots and video come from `src/bin/capture.rs`, which renders the real `GamePlugin` offscreen
with a scripted `Intent`:

```bash
cargo run --bin capture -- <out_dir> <frame_count> [preset]
```

The default preset is `rogue`. An unknown name panics with the list of valid ones (`PRESETS`). Running
the binary directly needs `BEVY_ASSET_ROOT=$PWD`. When code and captured media disagree, trust the
media.

## Constraints

- Keep Bevy 0.19.1 and the trimmed feature set in `Cargo.toml`. Default features are off; audio
  (alsa) and gamepad (udev) are disabled to avoid native system libraries; windowing is Wayland only.
  Change versions or features only when the user asks.
- Keep the `vendor/bevy_firefly` patch in `Cargo.toml`: it drops X11, survives a view without lights,
  and does not let hidden lights shine.
- `assets/` contains only files the game loads. Load paths omit the `assets/` prefix. A white or
  missing texture is usually a wrong path or a missing image format feature; read the log first.
- All Chinese text uses `GameFont`; the embedded default font is Latin only.
- Scene entities carry `DespawnOnExit(<state>)`.
- Speaker names (`dialogue_ui.rs`) and enemy rhythms (`enemy_style` in `battle.rs`) are derived from
  image paths, so renaming a portrait or creature changes behaviour.

## Git

`Cargo.lock` is tracked. `.gitignore` covers build output, `/screenshots`, web build artifacts,
`.claude/` and `CLAUDE.md`.
