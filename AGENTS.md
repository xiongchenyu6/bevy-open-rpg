# AGENTS.md

Guidance for coding agents working in this repository.

**love-rpg** (御剑行) is a xianxia RPG in **Bevy 0.19.1**: painted locations with 3D people in them, turn-based fights,
one journey of 41 stages in seven chapters. One Cargo package, edition 2024; desktop (Wayland) and web (WebGPU).

- `STRUCTURE.md` is the source of truth for the architecture. Read it before changing modules and keep it true.
- `GAME_SCOPE.md` holds story and content, `ASSETS.md` the art and how it is made, `tools/world/README.md` how a
  location is built, `MEMORY.md` what was expensive to find out.
- Check any Bevy API against the installed source under `~/.cargo/registry/src/`.

## Commands

Inside `nix develop` or direnv:

```bash
bash scripts/check.sh       # before every commit: format, clippy for desktop and web, tests
bash scripts/run_audit.sh   # plays the whole journey through the real game
bash scripts/balance.sh     # thousands of simulated fights and journeys, after changing rules or numbers
cargo run                   # desktop
bash scripts/build_web.sh && node tools/test_web_game.cjs   # the web build, played in Chrome
cargo run --bin capture -- <out> <frames> <preset>          # draws the real game without a window
```

CI builds and publishes the web version on every push to main and does not run the Rust tests: run the checks before
pushing. When code and captured pictures disagree, trust the pictures.

## Constraints

- Default features of Bevy are off; no native audio (alsa) and no gamepad (udev), so that no system library is needed.
- `assets/` contains only files the game loads. A white or missing texture is usually a wrong path; read the log first.
- Fonts hold only the letters in use: run `tools/ui/fonts.py` after new words. A test names what is missing.
- Everything on the screen has an arrangement for lying and for upright phones, and a tooltip where a sign has no words.
- Entities of a screen carry `DespawnOnExit(<state>)`.

`Cargo.lock` is tracked. `.gitignore` covers build output, `/screenshots`, web build artifacts, `.claude/` and
`CLAUDE.md`.
