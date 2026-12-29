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
| `sound/` | music, ambience, effects and their catalogue | made by `tools/sound`; see Sound |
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

## Sound

`assets/sound` is built, not edited: `tools/sound/build.py render` plays the scores and effects written in
`pieces.py`, `ambience.py` and `effects.py`, `ship` encodes them and writes `sound.json`, which
`web/sound.js` reads. MP3 is the one format that `decodeAudioData` takes in Chrome, Chromium without
licensed codecs, Firefox and Safari 17.

| Files | Contents | Contract |
|---|---|---|
| `music/*.mp3` | 14 pieces, `*_more` second layers for the fight against odds, 3 short pieces; `onslaught` and `siege` are `battle` and `boss` with their layers turned around | loops carry 0.2 s of their end before and of their start after them; about -20 LUFS, a fight with both layers |
| `ambience/*.mp3` | 13 beds for places and weather | same loop layout; the catalogue holds the level |
| `effects/*.mp3` | five tapes: `ui`, `road`, `fight`, `magic`, `beasts` | a click at 0.1 s, then the takes; the catalogue holds start, length, accent and gain of each |

The music, the synthesis and every melody are original. The recordings below are played as instruments
or worked into effects; none is shipped as it is. `tools/sound/sources.txt` names every file and
`tools/sound/fetch.py` holds the exact address of each.

[VCSL](https://github.com/sgossner/VCSL), Versilian Studios, CC0 1.0:

| Recordings | Heard as |
|---|---|
| Dan Tranh, Normal and Tremolo | guzheng, interface tones, `solved`, `bless`, `curse`, `breakthrough` |
| Strumstick, Finger | pipa |
| Concert Harp | harp in the inn, moon, mirror and dream pieces, `heal` |
| Baroque Tenor Recorder / Bass Recorder, Sustain | reed pipe of the southern tribes / xun |
| Wine Glasses; Vibraphone, Bowed | glass and bowed metal in the title, moon, mirror, dream and final pieces |
| Bass Drum 3; Frame Drum | dagu and tribal drums, `splash_title` |
| Clash Cymbals 1; Suspended Cymbal 1 | cymbals; the swell in `breakthrough` |
| Anvil; Slapstick | edge of sword blows, `parry`, latch of the `chest`; crack of blows, `hit_earth` |

[VSCO 2 Community Edition](https://github.com/sgossner/VSCO-2-CE), Versilian Studios, CC0 1.0:

| Recordings | Heard as |
|---|---|
| Solo Violin, Arco Vib | erhu |
| Flute, susNV | xiao and dizi |
| Cello, Viola and Violin Sections; Solo Contrabass | strings |
| F Horn; Tenor Trombone | brass of the boss and final pieces |
| Percussion: giant drum (mallet, hand, sticks) | tanggu and hand drums, weight of blows |
| Percussion: Gong, Fing_Cymb, bell_tree; Misc 2, NepaleseBells | gongs and bells, `sleeve_bell`, `ultimate`, `broken`, `gate`, `cast_dark`, `hit_dark`, `cast_radiance` |
| Percussion: log_drum, claves, wood_click, maraca | wood blocks and clappers, steps on wood, `ui_move`, `alert`, `hit_wood`, `bite` |

National Park Service sound libraries, public domain (credit: National Park Service),
`https://www.nps.gov/nps-audiovideo/legacy/mp3/nri/avElement/` (`nri-`) and `…/imr/avElement/` (`yell-`):

| Recording | Used in |
|---|---|
| `nri-Thunder` | `thunder_far`, `hit_thunder` |
| `nri-RockslideYOSE` | `gate`, `broken`, `cast_earth`, `hit_earth`, voices of the stone guardian |
| `nri-AlligatorEVER1` | voices of the moss turtle, the water serpent and the miasma root |
| `nri-GreenTreeFrogEvergladesNP`, `nri-PigFrogEvergladesNP`, `yell-ChorusFrogs` | ambience `marsh` |
| `yell-YELLGrizzlyBearVocalizations20160520Android1`, `yell-YELLMM8K2005918Bison` | voices of the fiends, the stone guardian and the qilin |
| `yell-ElkBugle1`, `yell-RavenBlackSandBasin` | voices of the roc and the qilin; voice of the roc and the crow in ambience `desolate` |
| `yell-YELLWolves20160111T20ms2`, `yell-YELLMJ23200837redfox` | voice of the dream eclipse; voice of the bat |
| `yell-NorrisPorcelainBasinFumerole` | voice of the miasma root |
| `yell-YELLPealeCabinWoodstove20160914T15ms` | ambience `fire` |

Wikimedia Commons: [Stream, river, water up close](https://commons.wikimedia.org/wiki/File:433589_jackthemurray_stream-river-water-up-close.wav)
by jackthemurray, CC0 1.0, in ambience `river` and `harbour`.
