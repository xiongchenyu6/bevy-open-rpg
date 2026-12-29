# Assets

Everything under `assets/` is loaded by the game; generation inputs stay outside the repository. New
art is made with the `asset-gen` skill. Paths in code omit the `assets/` prefix, and some are built
with `format!`: `props/landmark-{}.png`, `ui/icons/{}.png`, `ui/chapter{}_art.png`,
`ui/anim/chapter{}_sheet.png`.

| Directory | Contents | Contract |
|---|---|---|
| `backgrounds/battle-*.png` | 8 battle environments, chosen by `EncounterZone` | 1024×576 |
| `creatures/` | 9 enemies (`ai_*`, 256²) and 7 bosses (`boss_*`, 512²) | transparent; enemy rhythm follows the path (`enemy_style`) |
| `effects/` | contact shadow, vignette; `brush.webp` (bristles, load of paint, paper) and `marks.webp` (5×4 painted marks) for battle effects | drawn by code; the two WebPs are data, not colours: channels are explained in `tools/effects/paint.py` |
| `fonts/` | Noto Sans CJK SC Regular and its licence | shared by all text |
| `npcs/` | portraits, also used as map figures | the shown speaker name follows the path (`speaker_name_for_portrait`) |
| `props/` | 16 `landmark-*` buildings (256², feet at 128,250), gate, chest, spring, statue, lantern, crystal | footprints live in `scene_places.rs` |
| `shaders/` | terrain, brush strokes of battle effects, battle impact pass | |
| `tiles/` | 4 `ground-*` textures, `water_surface`, 10 `ai_*_wall` | 512²; `grid::TerrainMaterial` samples a centred 427 px crop in world space |
| `ui/` | title and ending paintings, chapter 2-7 stills and sheets, 15 cards, 40 icons, 15 nine-slice skins, landscapes of the atlas | sheets are 8×4 frames of 640×352 at 16 fps |
| `ui/ink/` | brush masks; the drawings of the book (`bamboo`, `road`, `swords`, `boat`) | white, the ink is in the alpha and gets its colour in the game; a drawing is 1536×768, one half for each page, its upper right empty for an inscription |
| `ui/paper/` | scrolls, sheet, seals; the book with its cover, title slip and silk bookmark | the paper areas of `book.webp` are constants in `book/layout.rs` |

PNGs must be 8 bits per channel: WebGPU has no 16-bit normalized format, and `scripts/build_web.sh`
rejects them.

## Tools

- `python3 tools/ui/book.py` (numpy, pillow) draws the bookmark, the cover and its title slip, dots and the fade;
  `python3 tools/ui/drawings.py` the four ink drawings of the book.
- `uv run --with pillow python tools/generate_ui_art.py` draws the command icons and the code-owned
  effects.
- `tools/ui/lettering.py` writes the name of the game (`ui/ink/name.webp`), `tools/ui/mist.py` makes the
  drifting mist (`ui/ink/mist.webp`) and `tools/ui/cloth.py` the silk of handscrolls
  (`ui/paper/cloth.webp`). They need numpy, Pillow and OpenCV; the letters also the full fonts.
- `python3 tools/effects/paint.py` (numpy, pillow) paints `brush.webp` and `marks.webp`.
- `uv run --with pillow python tools/verify_polish_assets.py` checks sheet geometry, alpha, distinct
  frames, environments, icons, effects and the font licence.
- `tools/atlas/scenes.py paint assets/ui/atlas` (numpy, OpenCV) paints the landscapes of the atlas.
- `scripts/cutout_harness.sh INPUT OUTPUT [SIZE]` cuts a figure out of its background and checks size
  and coverage.

## Known defects

`ai_moss_turtle`, `ai_thunder_roc`, `ai_shadow_swordsman`, `ai_stone_guardian`, `boss_dream_eclipse`
and `boss_miasma_root` lost parts of their bodies to background removal.

## Font

| Asset | Path | Source | Notes |
|-------|------|--------|-------|
| CJK font | `assets/fonts/NotoSansCJKsc-Regular.otf` | Noto CJK / SIL OFL | Smooth Chinese UI/dialogue glyphs; license at `assets/fonts/OFL.txt`. |
