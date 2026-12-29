# 御剑行 · 轮回 (love-rpg)

A 仙侠-flavoured **roguelike turn-based RPG** built code-first in Bevy. One run
= one life, played entirely on real walkable tile maps: Title → chapter map
chain (each stage shows category icons for required objectives and optional
contacts; Space/Enter deliberately interacts nearby; grass tiles roll random
encounters after the opening map) → portal to the next map → chapter boss gate → next chapter →
final boss → one of four endings. No levels or
grinding — growth comes from 法宝 (relics), rewards, and boss-earned chapter
seals / breakthroughs.

## Runtime

- Bevy **0.19.1** (default features off; trimmed 2D feature set — see `Cargo.toml`).
  Audio (`bevy_audio`/alsa) and gamepad (`bevy_gilrs`/udev) are disabled to avoid
  native system-lib build deps; the web build plays its sound through WebAudio (see
  `sound.rs`). Windowing is **Wayland only**. On NixOS-like
  hosts, run inside `nix develop` / `direnv` so Wayland, libxkbcommon, and Vulkan
  runtime libraries are on `LD_LIBRARY_PATH`.
- Package: `love-rpg`, edition 2024.
- Dimension: 2D (`Camera2d`, sprites, `Text2d`, Bevy UI).

## App Entry

- `src/main.rs` → `love_rpg::run()`
- `src/lib.rs` → builds `App`, configures the 1280×720 window, registers `GamePlugin`.

## States (`src/game/state.rs`)

`AppState`: `Title` (default) | `NodeMap` (stage transition; web waits here for required chapter resources) | `RunScene` (the walkable map — the run's main state) | `Battle` |
`Reward` | `Ending`. Dialogue and events are an overlay resource inside
`RunScene`, not a state.

## Roguelike core (`src/game/roguelike/`)

- **`mod.rs`** — `RoguelikePlugin` (system registration for all run screens);
  `RunState` (seven-chapter, 41-step journey route, position, relics, 道心/情缘 counters,
  chapter-local `缘忆` chronological history, outcome, revive flag); `Relic` enum
  (22 法宝,加成按持有求和叠加) with battle-modifier query
  methods; `CHAPTERS: [ChapterDef; 7]` + `JOURNEY_ROUTE_STAGES = 41`
  (title, encounter zones, boss pool,
  enemy hp/atk multipliers) plus `JOURNEY_BEATS` (named route beat, place,
  objective, what is said at the way on while it is shut and once it is open (`Way`), internal journey
  ledger automatically tracked on entry and archived on exit)
  plus `CHAPTER_PACING` (7 chapter minute budgets totaling 600 minutes, with
  stage estimates derived from `JOURNEY_MARKER_PLANS`)
  and `JOURNEY_MARKER_PLANS`
  (the required Fight/Elite/Event/Story/Rest/Market/Boss pacing for each
  route beat), plus `JOURNEY_INTROS` (one-shot authored scene and party lines
  shown when each generated stage opens); `RunCampTactic` + `RunState`
  camp-scene tracking (`营火照应` plus one next-battle tactic: 调息/剑守/灵护/凝灵);
  `RunBattleMods` + `battle_mods_for` (normal / elite ×1.4/×1.15 / boss chapter-growing
  HP/attack multipliers (0.72/0.68 plus 0.13 per cleared chapter)); `CHAPTER_CLEAR_REWARDS` (each boss's 章印, what
  becomes of it in pages (`after`) and in one line, and per-chapter stat gains replacing levels).
- **`graph.rs`** — `NodeKind` marker kinds:
  Fight战/Elite袭/Event遇/Story缘/Rest歇/Market市/Puzzle机/Boss魔 plus
  optional Chest宝/Spring泉/Guide人.
- **`content.rs`** — the words: 7 chapter cards, 21 stories in the order of their
  stages (the first of each chapter in `STORY_SCENES`, the others in `STORY_EXTRA`),
  22 events, each with a number for life (`event(id)`; 15 belong to one stage each,
  7 are the turns of 阿狸's three and 苏弦's two meetings), option costs/risks/rewards,
  seven boss confrontations, the red cord, market prices, camp setup prose and four
  endings. The fox relationship can be repaired; the musician's first choice changes
  her reunion gift.
- **`stages.rs`** — the 41 stages: place and light, who tells the story and at which
  spot, the stage's own event and enemies, and the people who only live there (`Folk`).
  A spot `<name>_seat` in the place's `ground.place` seats whoever belongs to `<name>`.
  Its tests pin which story and which meeting is told at which stage.
- **`narrative.rs`** — atomic `Cost`, reward previews and actual application,
  named skill/relic duplicate compensation, resolved choice journal,
  chain completion and honest ending echoes.
- **`dialogue_ui.rs`** — purpose-built skeuomorphic RPG modals switched dynamically by `DialogueSource`: `HorizontalDeck` renders center-screen 3-card painted Merchant Shop Shelves (`Market`: `item_potion.png` + cinnabar price buttons + separate exit button) and 2–4 card horizontal Campfire Tactic Decks (`Rest`: `camp_breath.png` / `camp_sword.png` / `camp_lotus.png` / `camp_drum.png`); `EncounterTome` renders a 2-page Illustrated Encounter/Mechanism Tome (`card_mechanism.png` / `card_relic.png` / speaker portrait + multi-column carved choice tiles); `SpeechScroll` renders bottom-anchored carved-lacquer narrative scrolls (`1–4`, `←/→`, and `↑/↓` keyboard + pointer controls, plus sculpted glossy mini-vital gauges).
- **`book.rs`** and `book/` — the bag is an open book with four ribbon bookmarks. `InventoryOpen` says whether it
  lies open, `Reading` where. `write` puts on paper only what has changed (the whole book, the page that was turned
  to, what is told about another picture), `motion.rs` opens it, turns its pages and puts it away. Pages: `hero.rs`
  (vitals, companions, 道心/情缘 with what the next step brings, the plan of the last camp, demon marks), `finds.rs`
  (treasures and arts as pictures, one of them told in full), `journal.rs` (where the journey stands, every decision
  by chapter with what came of it). `layout.rs` places all of it for each shape of screen: two pages, or a single
  sheet with the bookmarks below it on an upright phone or tablet.
- **`atlas/`** — the atlas (`M`, the mountain button, the small map on the HUD) on a painted scroll: a long one read
  from right to left, on an upright phone a hanging one read downwards. `mod.rs`: `Atlas` (which `View` lies open), keys
  and presses, `roll` (arrows, wheel, finger, soft ends), silk and rollers cut from `ui/paper/{handscroll,scroll}.webp`,
  opening and closing. `plan.rs`: where everything lies on every shape of screen. `journey.rs`: the whole way, in colour
  as far as the party has come. `here.rs`: the map of the present place and the list of `things` on it. `paint.rs` with
  `shaders/atlas_{trail,land,place}.wgsl`: strokes along a curve, landscapes, small paintings in a wash.
- **`event.rs`** — `RunDialogue` overlay for chapter cards, stories, events,
  rests and markets. It checks costs before RNG, records resolved choices
  once, settles pending local commissions, and displays selected-choice
  resources/costs/rewards/risks. Camps prepare a next-battle tactic; market
  purchases keep the stall open until goodbye. Story portraits follow
  the speaker and a chapter's first story choice records its vow.
- **`scene.rs`** — the run's core: `advance_stage` (on the `NodeMap` hop)
  reads the current route beat's `JOURNEY_MAPS` map kind and uses that place's
  authored 30×16 map as a topology blueprint for natural areas. Urban/ritual
  places use courtyards, canal crossings and partitioned approaches owned by
  `scene_layout.rs`; per-stage doors/bridges vary return visits. `scene_places.rs`
  owns matching generated architecture and reserved collision footprints. An exact
  largest-component pass then requires at least 150 connected walkable cells
  and a 24-step exploration span (layout persists in `RunSceneState.tiles`),
  then scatters the beat's required markers
  (pairwise-spread walkable tiles, plus a small chance of one extra surprise
  marker; boss stage = single demon gate); `spawn_run_scene` renders the whole
  logical map through `grid::TerrainMaterial` — a 30×16 terrain-id texture
  drives world-space sampling of floor/grass/wall/water sources, while the WGSL
  shader cross-fades neighbouring surfaces over a narrow band along a
  wandering line near the collision edge (bank and cliff-foot shading live in
  that band), so borders do not follow the square grid. Fog of war is
  one small texture (`RunFogOverlay`, 6 texels per cell, linear filtering)
  repainted as the clear area trails the hero. Water uses a
  dedicated ripple texture without islands or decorative land. Gameplay
  remains grid-based without rendering one opaque sprite per cell —
  hero, gold category icons for required objectives, a top journey banner with
  the current authored route beat/place/objective,
  one-shot `open_journey_intro` (the chapter's card on its first stage, then what the party sees here),
  `end_chapter` (what becomes of a boss, told where it fell and before its reward; the journey is saved
  meanwhile), `take_cord` (the red cord of the seventh chapter),
  automatic route progress and nearby interaction hints in the HUD,
  界门 spirit-gate sprite over the portal (boss gates reuse it violet-tinted), fill lights, HUD, and rebuilds losslessly after battles
  (`RunSceneState` persists). `run_scene_movement`: grid movement, marker
  Space/Enter beside a marker fires its payload (battle → `AppState::Battle`;
  others open the overlay in place); walking past is harmless. A battle marker
  (Fight, Elite, Boss, mimic) is remembered in `RunSceneState.battle_marker` and
  settled by `finish_battle`: a win clears it, a flight keeps it, and a chest
  that proved to be a mimic stays one (`mimic_awake`). Grass tiles roll
  8% random encounters outside the opening map. Portal advances
  the stage once all mandatory markers are cleared (`run.stage += 1` → hop).
  Route puzzle maps add required visible mechanisms (`NodeKind::Puzzle`) for
  moon crystals, moon discs, river lanterns, plague bells, mansion mirrors, thunder
  drums, and dream lamps. `puzzle.rs` owns these seven: clues with their card, the
  parts to touch in order (or, where all are alight, the one to put out), harmless
  retry; successful resolution settles once in scene movement and pays the actual
  route reward.
  Optional visible map life never blocks the gate: route contacts
  (`NodeKind::Guide`, local AI NPC sprite, portrait dialogue, `路人签`
  pickup/tracking plus `路人回声` receipt reward and chapter-local `路况`
  encounter pressure reduction plus `首领照应` boss-opening preparation), chests
  (`NodeKind::Chest`, ai_chest prop; 20%
  mimic elite fight / relic / potion / gold), and springs
  (`NodeKind::Spring`, ai_spring prop; one-shot 35% heal). 3–5 瘴气 hazard
  tiles (`RunSceneState.hazards`, violet mist) deal 8% max-hp poison on step
  (never lethal) with rising float text (`SceneFloatText`). BFS
  multi-source `flow` steers the capture driver.
- **`grid.rs`** — the 15 authored tile maps, `Tile`, `MapData` and
  `TerrainMaterial`. The painted overworld will replace it together with
  `scene.rs` (see `IMPLEMENTATION_PLAN.md`).
- **`skill.rs`** — the complete spell catalog: exactly 20 curated
  `SkillId` entries with hand-authored names, grades, costs, power, mechanics,
  optional poison/burn/freeze/stun application, and one unique `VfxStyle` each.
  `ALL_SKILLS` is the sole source for rewards, the battle menu and the book.
- **`save.rs`** — zero-dependency mid-run checkpoint persistence (`LOVE_RPG_SAVE_V2`,
  stored in `~/.local/share/love-rpg/run_save_v2.txt` on desktop or `localStorage`
  key `love-rpg-run-v2` on WebGPU). Auto-saves `PlayerStats`, `Rng`, `RunState`,
  and the active `RunSceneState` (tiles, fog memory, cleared markers, awake mimic, hero tile; never a battle in progress)
  during interactive `RunScene` sessions (`InteractiveInputState`) and deletes the
  checkpoint on `AppState::Ending` to preserve roguelike permadeath.
- **`title.rs`** — the living key art (`ui::vista`) with the written name and the entries as brush
  strokes. `Menu` knows where a saved journey stands (`Stand`); giving it up for a new one takes a
  second press. `SettingOut` begins or loads the run as soon as the chapter's files are there.
  `FirstPicture` holds everything the title shows; `tools/title_assets.txt` lists the same files
  for a browser's first download.
- **`reward.rs`** — three hanging scrolls over the place of the fight. `roll_rewards` makes the
  offers (a relic for certain after an elite or a boss); `settle` gives the chosen one and says
  where the journey goes on: back on the stage, in the next chapter with its breakthrough and
  chapter seal, or at the ending that the hero's heart decides.
- **`ending.rs`** — a victory unrolls as a handscroll: picture and story (`content::Ending`), figures,
  the three decisions that weighed most (`turning_points`) and the side stories' echoes, on one page
  or, on small screens, two. A defeat is one quiet picture with a new journey or the title to
  choose from.
- **`*_tests.rs`** beside these three play them headless with `ui::trial`, which lays a screen out
  with the real fonts, moves a pointer and presses keys, and checks that everything fits on five
  shapes of screen.

## Shared plugins (`src/game/`)

### `mod.rs` — `GamePlugin`
Registers the font, `AppState`, persistent
resources (`PlayerStats`, `Rng`, `Intent`), and
plugins: battle effects, battle, roguelike, sound.
Deliberately no camera/input — `DesktopInputPlugin` (keyboard → `Intent`
incl. Esc→cancel; spawns `Camera2d` with `ScalingMode::Fixed` 1280×720 so the
game fills any window) and the capture binary wire those separately. While in
`RunScene` the camera switches to a zoomed `FixedVertical(560)` follow-view
clamped to the bordered map (`scene::zoom_camera_in/out`, `camera_follow`).

### `battle.rs` — `BattlePlugin`
- `battle/impact_post.rs` (`BattleImpactPostPlugin`) drives the unified `Core2d`
  `FullscreenMaterial` optical post-processing pass (`assets/shaders/battle_impact_post.wgsl`)
  attached only during `AppState::Battle`: on a heavy blow the picture is ink on paper for
  75 ms and a ripple runs over the ground (`Shock::strike`); red soaks in from the edges of the
  picture after a blow to the hero and beats while HP is low (`feel::wound`). The UI lies above it.
- `battle/feel.rs` owns combat feel (`BattleFeel`). Rules still resolve when a
  command is confirmed; `feel::observe` turns each frame's actual HP loss into a
  contact cue (weight Light/Normal/Heavy/Crit, delay to the visible contact), so
  guards, heals and failed casts give no hit feedback. `BattleFeel::advance`
  integrates hit-stop exactly per frame and exposes `dt()`, the battle clock
  used by the phase timer, actor motion, float text and the effects of `vfx`.
  It also owns the capped, rate-limited camera shake, hit flash/squash/recoil
  poses, and HP hidden until contact (`pending_damage`). Tuning is constants at
  the top of the file. `feel::reset` runs on battle enter and exit.
- `ENEMIES[9]` zone pools + 7 boss defs, each with a distinct generated
  `creatures/boss_*.png` cutout; `PendingEncounter{zone, kind}` is the
  entry API.
- **Decision layer**: every enemy telegraphs its next move (`EnemyIntent`:
  Strike / Heavy 1.8× / Gather heal+def / Drain mp-steal, shown in the enemy
  info line; boss special turns telegraph as Heavy). The 6-item menu adds
  御守 (guard: −65% damage this turn, +4 mp). Attack/spell build 气势
  momentum (max 3, shown as ●●○); at full stacks
  绝技·剑气爆发 (~2× atk) spends it.
- **Boss phase 2**: at half HP every boss takes a transform turn
  (`boss_phase2_transform`, enemy line tagged ·真身) and gains a signature
  mechanic — MoonWraith drains mp per hit, RiverDemon rages (+atk/−def),
  MiasmaRoot regenerates each turn, MirrorMinister reflects 20% of player
  strikes (`mirror_backlash`), ThunderQilin chains Heavy intents,
  DreamEclipse casts specials every 2 turns (`boss_special_cadence`).
- **Curated skill resolution**: `仙术·秘卷` lists up to five
  learned skills per page from the 20-entry catalog. Poison ticks before the
  enemy action and can prevent it; freeze/stun then skip the action; burn ticks
  after it. Poison stacks to three, burn grows/extends to five turns, and a
  boss gains one turn of freeze immunity after breaking free.
- `RunState` (required) and `RunBattleMods` feed every battle: enemy stat scaling & elite naming at spawn;
  relic modifiers in `battle_input` (attack/spell bonuses, spell-cost delta,
  potion bonus, guaranteed flee, elite/boss ×1.25 hunter multiplier), consumed
  run camp tactics (opening HP/MP recovery, damage bonuses, mitigation, and HUD
  summary), run-party companions for battle UI/support/追击/回灵, and
  `begin_enemy_turn` (flat damage reduction); boss spawns read the
  current chapter's `本卷誓记` (`护心誓` lowers attack, `破势誓` lowers max HP,
  `同心誓` lightly lowers both); 雷泽鼓 opening strike; 1.6×
  message-timer tempo; victory grants gold + 嗜血珠 on-kill
  heal → `Reward`; defeat tries 檀木符 revive else → `Ending`; flee →
  `RunScene` (blocked in boss fights).

### `vfx/` — `VfxPlugin`

Battle effects, painted with a brush. An `Effect` is a function of time that paints how it looks at its
age onto the `Canvas`; nothing is remembered between frames, and hit-stop holds it like everything else on
`BattleFeel::dt`. The canvas becomes one mesh (`Sheet`, `BrushMaterial`, `assets/shaders/brush.wgsl`) that
stands in the location in 3D, so strokes pass behind and in front of people.

- `canvas.rs` — stage space (pixels, 155 to a metre; y up from the ground, z over the ground to the viewer),
  `Paint` (ink, body, light) and the primitives: `stroke`, `band`, `ring`, `mark`/`decal`/`arrow`
  (the twenty pictures of `marks.webp`), `wash`/`stain`/`dusk`, `shadow` (what flies or lies casts one),
  `spike` (ice), `crag`/`chip` (stone), `flicks`, `dust`, `flame`, `bolt`, `shine`.
- `skills.rs` — pigments, `contact_secs`, passages that several effects share (`gash`, the common cut;
  `ice_ring`, `shatter`, `stones`, `soul`) and the twenty choreographies.
- `blows.rs` — contact marks, `Trail` (the stroke a blade leaves, fed by `arena::follow_blades` from the
  bone of the hand), guard, ultimate, `blessing` (potions, companions' help), the blows of foes (`Assault`:
  `arena::assault_of` picks it by the clip the foe strikes with, so a palm does not leave claw marks),
  `tumble` (a body hits the ground) and `parting`: the ink of a beaten foe blows away while `people.wgsl`
  wipes the figure and its shadow off the picture (`PersonLook::dissolve`).
- `status.rs` — lasting afflictions, which fade when they end, and the moment they bite.

`arena::hold_sheet` keeps the sheet on the spot where the two stand and tells how far each has left their
place (`Strides`), for effects that stay with somebody (`Effect::staying_with`); `arena::shine` turns the
brightest `Canvas::lights` into lights of the location.

### `sound.rs` — `SoundPlugin`

Decides what should be heard; `web/sound.js` plays it, native builds keep the last 256
effects in `Sound::record` for tests.

- `Sound::play(name)` returns a `Cue` to place: `.gain` (1 is the mixed level), `.pitch`,
  `.pan`, `.after(seconds)`, `.landing(seconds)` (the loudest moment falls there). `sting`
  plays a short piece over the music.
- `score` composes the lasting `Scene` every frame from state, stage, weather, dialogue and
  fight: `air` maps each location to its piece, beds and echo; the second layer of a fight's
  piece joins against elites, true forms and at low HP. From the fourth chapter on the two
  layers change places (`onslaught`, `siege`). The player is told only when it changes.
- The watchers (`talk`, `panels`, `belongings`, `happenings`, `footsteps`, `thunder`) run in
  `Last` and compare with the frame before, so rules and screens need not know about sound.
  Steps come from the toe bones; `sound/ground.txt` says what lies under them.
- `battle/cues.rs` is the same for a fight and runs between `feel::observe` and the hit
  sparks: blows sound on the frame `BattleFeel` fires their contact, casts and swings are
  timed to it. `strokes` lists what a skill's picture strikes besides that contact; `arena`
  says what the enemy's blow looks like and when a felled body meets the ground. The effects
  `swords` and `stars` are written to the beats of their pictures in `vfx/skills.rs`.
- A new location needs a line in `air` and in `sound/ground.txt` (`tools/sound/surfaces.py`
  writes it from the place's build data; run it again after changing walkable ground); a test
  names what is missing.

### `core.rs` — shared types
`TILE/MAP_W/MAP_H`, `tile_to_world`, `GameFont`, `Intent` (move/confirm/up/
down abstraction driven by keyboard or capture scripts), `PlayerStats`,
xorshift `Rng` (drives all run randomness).

### `journey.rs`
`MapKind` (the 15 places), `Companion` and `BossKind`.

## State / Resources summary

- `AppState` (Title | NodeMap | RunScene | Battle | Reward | Ending)
- Persistent: `PlayerStats`, `Rng`, `GameFont`, `Intent`
- Run-scoped: `RunState` (inserted at title confirm, removed at ending),
  `RunBattleMods` (per battle), `RunSceneState`, `RunDialogue`, `RewardChoices`
- Battle-scoped: `BattleState`, `StatusVfxState`, `BattleAutomationView`

## Controls

- 地图: 方向键/WASD 移动 · 空格与身旁标记互动 · 清完标记走「门」过图 · M 舆图
- ESC 或行囊按钮: 打开/合上行囊之书 · 左/右 或 1–4 换页 · 方向键看图 · 滚轮、拖动、上/下 滚动 · 点书外合上
- 对话/选项: 上/下 选择 · 空格 确认
- 战斗: 上/下 选指令 · 空格/Enter 确认(攻击/御守/仙术/绝技/物品/逃跑)
- 标题/败局: 上/下、数字键或点选 · 空格确认
- 战利: 左/右、数字键或点选 · 空格收下
- 结局: 任意确认键先显示全文，再按翻页或回到标题

## Verification

- `cargo fmt` · `cargo check` · `cargo test --lib` · `cargo build`
- Desktop: `cargo run --bin love-rpg` inside `nix develop` (needs
  `WAYLAND_DISPLAY`)
- Headless proof: `cargo run --bin capture -- <out> <frames> rogue` with
  lavapipe (`VK_ICD_FILENAMES=/run/opengl-driver/share/vulkan/icd.d/lvp_icd.x86_64.json`);
  the `rogue` preset walks title → card → maps on a cadence script and
  auto-paths through walkable scenes via `RunSceneState.flow`;
  `rogue-inventory` opens the book and shows its four pages; `rogue-book` opens it, turns its pages and puts it away;
  `rogue-book-<hero|treasures|arts|journal>` shows a page late in the game, `rogue-book-first-<page>` in the first minutes.
  `rogue-skill` casts all
  20 skills through the battle menu (`CAPTURE_SKILL=3,7` picks some) and keeps the frames of each cast; `rogue-contact` casts eight differently timed skills through the real battle menu to check that damage lands with the visible hit; `rogue-status` uses the real battle menu
  and turn loop to prove poison, burn, freeze and stun. An unknown preset name panics
  with the list of valid ones.
- Terrain regression: `scripts/terrain_harness.sh <out>` runs the terrain
  category tests and captures a centered mixed-terrain RunScene.
- Map regression: `scripts/map_harness.sh <out>` checks all 15 biome topologies,
  all 41 stages' required-marker/mechanism/contact placement capacity, and
  repeated finale variants, then captures `route-map-01..15` from the real
  RunScene renderer into `map-contact-sheet.png`.
- Story regression: `scripts/story_harness.sh <out>` verifies authored scene
  capacity against every required「缘」marker, complete two-choice outcomes,
  speaker portraits, and chapter-local chronological draws, then captures the
  opening, southern old-drum and finale bell-oath choices into `story-contact-sheet.png`.
- Full-run regression: `scripts/run_audit.sh <out>` drives normal movement,
  dialogue, battle-menu, item/guard, and reward inputs at a fixed time step. It
  must reach a victory after visiting all 41 stages, archiving all 41 main-task
  receipts, and earning all seven chapter seals. The report includes real
  total/per-chapter runtime ledgers but explicitly does not count as a human
  ten-hour playtest. `VERIFY_DETERMINISM=1 scripts/run_audit.sh <out>` repeats
  the fixed-seed run and requires byte-identical reports after excluding host
  wall time.
- Chapter-start presets `rogue-ch2` to `rogue-ch7` begin a run directly at that
  chapter.
- Sound: `tools/sound` holds scores, instruments and effects as Python (numpy, scipy, numba,
  soundfile; ffmpeg). `fetch.py` gets the recordings (1 GB into `$SOUND_WORK/src`),
  `build.py render [name...]` and `build.py ship` make `assets/sound`; `check.py rolls | balance |
  seams | ranges | clashes | effects | beds | shipped` and `view.py` measure and draw the result.

## UI art (`assets/ui/`)

- `title/{wide,tall}.webp` — the key art for landscape and upright screens; `ending/*.webp` — one
  picture for each way a journey ends.
- `ink/name.webp` — the name of the game, with the moment at which each point is written in its red
  channel (`tools/ui/lettering.py`); `ink/mist.webp` — repeating mist for living paintings
  (`tools/ui/mist.py`); `paper/cloth.webp` — the silk of the hanging scroll as a band without a
  seam, for handscrolls (`tools/ui/cloth.py`).
- `chapter2..7_art.png` and `anim/chapter2..7_sheet.png` — chapter-card stills and
  32-frame atlases; chapter 1 shows `backgrounds/battle-village.png`.
- `assets/tiles/ai_*_wall.png`, `ground-*.png`, `water_surface.png` — terrain sources
  that `grid.rs` picks by `MapKind`.
- `assets/ui/skins/` — 15 张九宫格(`NodeImageMode::Sliced` + `VisualBox::BorderBox`)精雕细丝漆器底板、五阶品阶卡框(`card_rarity_common` / `fine` / `superior` / `epic` / `celestial`)、青铜流光血灵架势槽(`bar_frame` + `bar_fill_hp` / `bar_fill_mp` / `bar_fill_gold`)、内凹法宝槽、乌木描金匾额与朱砂印钮(`panel_lacquer` / `card_idle` / `card_selected` / `slot_socket` / `plaque_header` / `btn_cinnabar`)。
- `assets/ui/cards/` — 15 张 8-bit RGBA 手绘国风插画卡面(`item_potion` / `item_coin_chest` / `camp_breath` / `camp_sword` / `camp_lotus` / `camp_drum` / `card_relic` / `card_hex` / `card_mechanism` 及六大法宝分型立绘 `relic_blade` / `relic_armor` / `relic_mirror_orb` / `relic_talisman_bell` / `relic_sutra_scroll` / `relic_gourd_brew`),驱动集市货架、篝火营策牌组与秘境机关画卷;`assets/ui/icons/` 提供攻防/道心/情缘/法宝分型(`relic_mirror` / `relic_scroll` / `relic_bell` / `relic_gourd`)/异常状态(`status_poison` / `burn` / `freeze` / `stun`)/护罩(`buff_shield`)及十系元素八角纹章(`elem_*.png`)。
- `assets/ui/atlas/` — the country along the journey for the atlas: one picture for every chapter, two for the last,
  `beyond` for what nobody can know yet, each lying and standing (`_up`), on white, which is where the paper stays bare.
  `tools/atlas/scenes.py` paints them; its `Plan` repeats the distances of `atlas/plan.rs`, so change both together.
  The small pictures of the places are `assets/places/<place>/<mood>.small.webp` from `tools/world/thumbs.py`.

## Presentation polish (2026-10-06)

- `game/ui.rs` owns the 9-slice carved-lacquer/brass/cinnabar container builders
  (`lacquer_panel`, `card_frame`, `slot_socket`, `header_plaque`, `cinnabar_button`),
  ink/gold palette, clipped vital bars, soft contact shadows and automatic `UiScale`
  for the camera viewport. On WebGPU `ReadGate` lets only what `tools/title_assets.txt` lists
  through until a chapter is prepared. `ui::Tooltip` on a node with
  `Interaction` names an icon-only element in one shared panel while hovered/pressed;
  `ui::vignette` is the screen-edge darkening used by the run map and battle.
- `game/battle/ui.rs` leaves the center combat arena open: top 9-slice boss/intent
  plaque with framed live `EnemyPortraitImg`, sculpted glossy HP/Pressure gauges,
  and 4 graphical status ailment chips (`StatusChip`: poison/burn/freeze/stun);
  auto-hiding floating action toast (`BattleMessageBox`); bottom-left party vitals
  plaque with shield badge (`ShieldBadgePanel`), companion assist portrait strip
  (`CompanionChip`), and active camp tactic chip; and bottom-right 2×3 sculpted
  talisman command deck with `[1]–[6]` shortcut seals, 5-tier rarity spell frames,
  and glowing Celestial `绝技` ready frame. `SkillPage` retains the current
  five-spell page when Return is selected.
- `game/ui_scroll.rs` moves every `ScrollPanel` (the pages of the book) with wheel, finger, held mouse
  and keys, and lets it glide. Content is not removed to make a panel fit.
- RunScene HUD uses 9-slice lacquer plaques with iconized stage-marker completion
  chips (`HudMarkerChip`), 1-line compass direction, and a contextual bottom-center
  cinnabar prompt (`HudInteractBadge`) when standing beside an interactive marker or
  unlocked portal.
- Battle scenery is eight coherent painted perspective environments under
  `assets/backgrounds/battle-*.png`, selected by `EncounterZone`. A single
  generated enemy body avoids overlapping animated body slices. Hero/party
  feet have soft shadows; player attacks have anticipation/recovery and recoil.
- Proof options: `CAPTURE_SIZE=960x540` exercises viewport scaling;
  `CAPTURE_UI_AUDIT=1` asserts that visible buttons at rest are on the screen
  and writes `ui-audit.txt`. `rogue-polish-inventory` supplies all 22 relics,
  14 hexes and 20 spells; `rogue-polish-skills` browses all four five-spell pages and Return through normal inputs. `rogue-polish-ending` supplies all seals, vows and
  chain echoes. Both presets feed real wheel messages to demonstrate scrolling.


## Tactical combat (2026-10-07)

- `battle/tactics.rs` owns four enemy rhythms, pressure limits (6 normally,
  7 armored, 8 boss), one-action breaks, exposed followups and guard ripostes.
  Damage modifiers are applied before HP and float text; support never pressures.
- `battle.rs` owns honest Charge→Heavy/Special intent execution, actual enemy
  attack flags, per-action duration, contact-distance sword movement and shared
  `scaled_enemy` construction. Heavy/signature guards grant one counter and
  momentum. Break/controls cancel armed charges; no fake flinch on no-attack beats.
- `battle/ui.rs` presents pressure, opportunities and actionable descriptions.
- `battle/sim_tests.rs` runs production `battle_input`/`battle_tick` in a CPU-only
  ECS app with manual time, actual skill/menu navigation and only visual assets
  substituted. It preserves internal ECS entities when collecting visual spawns.
- `battle_mods_for` grows boss HP/ATK with chapters; first-chapter multipliers
  remain 0.72/0.68, increasing by 0.13 each subsequent chapter.
- `rogue-tactics` capture logs real outcomes to `tactics-trace.csv` and requires
  at least one break and one guarded counter. Full-run audit navigates affordable
  learned skills rather than blindly confirming slot zero.
- `scripts/combat_harness.sh <out>` runs standard checks, 1,536-fight policy
  sweep, 15-second footage/scaled UI and all41-stage audit. Latest proof is
  `screenshots/result/24/`; 204 tests passed, zero sweep timeouts, full-run PASS.

### Narrative continuity

Main-run `缘` scenes are authored in chronological order: chapter primary scene,
then `STORY_EXTRA`. `draw_story` does not consume RNG and never resets history.
Chapter cards explain the clue leading from the previous boss to the next region;
companions join at the existing party boundaries (Linger after the first stage,
Lin Yueheng in chapter 4, Nanyao in chapter 6). An enemy that a text names is set
by its stage (`Stage.foes`); the others are drawn from the region's pool.
`rogue-audit` writes every word of its journey, in the order it is told, to `told.txt`;
the presets `rogue-told-*` show one page of it.
`cargo test --lib story_content_` checks ordering across 64 seeds, retained
history, authored choices, and finale setup before the last bell.

## Narrative contracts and side stories (2026-10-07)

- `roguelike/narrative.rs` owns `Cost`, reward previews/application, named relic
  and skill duplicate compensation, `NarrativeRecord` and journal/ending echoes.
  `content.rs` authors option costs,
  rewards and named scenes. `event.rs` validates costs before RNG, resolves
  choices, records one-time receipts and only then advances chain progress.
- `RunState.narrative_log` is the resolved-choice/reward ledger; drawn-scene
  memory is not evidence that a choice has completed. `fox_kind == 2` denotes
  a repaired relationship; `qin_kind` remembers patron or quiet-listener choice.
- Guide markers remain available after asking directions. Their visited flag
  removes them from navigation targets while `is_visitable()` preserves
  interaction and visuals after battle returns. `RunDialogue` holds
  a pending local commission; Event/Story/Rest resolve it after a real choice,
  Market after goodbye, Puzzle after its completed mechanism.
- The selected choice displays its cost, reward and risk before confirmation.
  Actual receipts and the journal in the book expose the same resolved history.
- `scripts/narrative_harness.sh` runs the choice audit, real battle sweeps,
  keyboard-driven captures (`rogue-side-fox`, `rogue-side-funds`,
  `rogue-side-qin`, `rogue-story-reward`), scaled capture and full journey audit.
  `narrative_tests.rs` exercises production resolution, insufficient resources,
  branch repair, chronology, duplicate rewards and commissions.

`rogue-cost-proof` demonstrates
MoonBite pricing and a rejected low-mana input using the real battle screen.
Full-run audit reports terminal dialogue/menu/marker state and writes an actual
`final-frame.png`, so a stalled route has a reproducible visible diagnosis.

`battle::skill_cost` (base cost + relic modifier + hex surcharge) is shared by
input, UI, the book and capture. Loading a save without skills grants 剑芒
(`SkillId::SwordGleam`), so the spell command always has something to cast.
`skill_hit_damage` applies relic/camp bonuses once to a completed offensive
cast (including multi-hit totals), then the existing hunter and tactical
modifiers. Wards/heals do not get damage-only relic/camp bonuses. Real-input
regressions cover spell relic +9, pendant mana charges, multi-hit camp totals,
and normal/elite/boss hunter behavior.

## Player experience verification

The opening story is within three walkable steps of spawn and visible through
fog. Main objectives track automatically; portals archive them without a hand-in
modal. The ordinary desktop session is driven through Wayland keyboard/pointer
input by `tools/native_play_input.py`; it neither reads nor changes game state.
See `docs/playtests/player-review-2026-10-07.md` for observations and limitations.

`battle/playtest.rs` exercises 96 continuous imperfect-strategy journeys with
persistent resources and real battle/reward input. It excludes overworld rewards,
and reports deaths/timeouts rather than calling its results human experience.
Learned skills gain +2 power per chapter from chapter four, capped at +12 (+2/+4/+8/+12 from chapters four through seven). Boss
healing consumes a shared budget of 25% maximum HP, including passive/special
healing, preventing the observed Miasma Root stalemate. `rogue-audit` measures
accelerated battle/dialogue/exploration frames separately; none is human playtime.


## Location and novice difficulty verification

`scene_places.rs` reserves the ground occupied by each landmark and renders the
same placement after every battle rebuild. Transparent sprites retain feet
anchors; entrances/bridges stay reachable. The complete41-route CPU contract
checks footprint collision, approach reachability and asset existence. Existing
map tests require fifteen distinct biomes and different repeated finale layouts.
Blocked movement displays a throttled obstacle/water hint without trapping input.
`rogue-place-tour` captures normal intent-driven movement/dialogue/combat on the
revealed first location; `route-map-1` through15 cover all biomes.

Late bosses cap attack growth at1.20 in chapters six/seven, while HP/earlier
chapters remain unchanged. Fixed-loot and actual-story-reward imperfect journeys
are separate measurements: the latter resolves genuine mixed story choices and
applies real relic/camp/companion effects. Neither measures human enjoyment.

`src/bin/playtest.rs` is a developer-only ordinary window fixture runner for
opening/capital/final-battle checkpoints. It reuses `GamePlugin` and normal
`DesktopInputPlugin`; checkpoint construction applies actual narrative outcomes
and chapter growth, without scripting live player inputs. It does not replace
the main binary or constitute an inherited full-run human save.

Surface rendering uses four pure ground textures plus the pure water texture.
`Tile::Structure` is blocked and encoded4, but samples the biome floor rather
than unrelated trees/cliffs. Shader boundary class treats it as a blocker.
Architecture depth switches when the hero walks behind its foot row; bridges
remain underneath actors. Map generation reserves structure footprints before
objective placement, including a walkable central celestial-arch opening.

Bridge cells encode5 and are walkable while rendering river water underneath
the bridge sprite. Reservation keeps water adjoining the span/pier instead of
clearing it into dry strips. Architecture and shadows use any known footprint
cell for fog visibility; centre-only reveal must not hide a nearby building.
The full audit drives every real dialogue through Intent immediately, while
keeping ordinary presentation captures at their original readable cadence.

Portrait map HUD locally compensates viewport/DPI scaling for readable text,
using46%/36% top panels and44%/44% bottom panels with physical padding. Landscape
retains its original layout. The camera computes clamp bounds from actual viewport
aspect. Combat keeps enemy results when companion support resolves; guard/camp
messages quote actual capped mana restoration. Visible首领 tags remain Chinese.
Contacts/objectives avoid the projected overhang of architecture and corner HUD
safe-area zones, rather than appearing to stand on roofs or behind panels; top-row
labels flip beneath their icon so they do not clip at the upper border. Market and
rest markers anchor to the front approach of matching `"market"`, `"inn"`, or hut
landmarks when present, and every map objective uses a dedicated drawn category
icon (`market`, `camp`, `story`, `event`, `attack`, `combo`). The hero's warm
personal light tracks `SceneHero` continuously, lit landmarks carry fog-gated
warm/mystic lights, isometric diamond plinths and feeder roads connect architecture
cleanly into terrain (`Village` uses Jiangnan bluestone cobblestones and mossy
slate borders), miasma hazard cells layer a dark pool + pulsing rune ring + `瘴`
glyph for readability, and rainy stages (`余杭夜雨`, `白河疫雨`, `梦里客栈`) render
slanted rain streaks, puddle ripples, and opening-stage wet muddy footprints.
On `wasm32` landscape viewports, `HudPanel::Chapter` reserves right margin for
`#settings-entry` at all widths, while portrait viewports dock `#settings-entry`
at bottom-center.

Occluding architecture temporarily fades while the hero is behind its overhang,
keeping the player visible without changing collision/depth. Persistent native
input uses `tools/native_wayland_keyboard.sh` and `native_wayland_pointer.sh`;
`native_play_input.py` wraps the fixed-US keyboard, replacing the unreliable
one-key wtype mapping strategy. These tools never inspect/mutate game state.

## Browser content, install, and mobile contract

- `web/launcher.js` owns the pre-engine Chinese/English shell, WebGPU capability
  feedback, explicit Start, settings, and contextual movement/interact/inventory
  controls. Shell language changes before loading; the authored game stays Chinese.
  Pointer cancellation, focus loss and dialogue transitions clear movement input.
- `web/pwa.js` and `manifest.webmanifest` offer native install where supported and
  platform-specific instructions otherwise. Installation never bypasses WebGPU support.
- `web/game-cache.js`, `downloads.js`, `tools/sw-template.js` implement SHA256
  immutable-resource storage, explicit updates, old-session pinning, resumable
  preparation, offline management and fail-closed integrity checks. The generated
  `web/sw.js` embeds the sealed manifest; it is not a source file.
- `src/game/web_runtime.rs` installs a web-only real AssetReader gate before
  DefaultPlugins. Fonts/title can load immediately; shared-world reads wait for
  explicit chapter preparation. `NodeMap` advances in Update after the requested
  group is ready, before charging tolls/RNG or changing the stage. Native behavior
  does not depend on browser globals. The launcher waits for loaded title/font
  handles; failed loads report an error. There is no timer that hides loading.
- Groups follow actual loading: core (engine/font/title/shell), common (maps,
  actors, effects, portraits and other shared world resources), chapter2–chapter7
  (individual chapter still + animation sheets), optional (license/support files). Chapter 1
  uses the common village background.
- `scripts/build_web.sh` fingerprints Rust/Cargo/vendor/build inputs. With
  `WASM_REUSE_BASE_URL`, an exact verified published engine is reused for shell/art
  updates; changed compiled inputs rebuild normally. `tools/retain_web_releases.py`
  retains two previous immutable releases before the existing release→Pages flow.
- `web/sound.js` (`window.loveSound`) opens WebAudio with the first real key press, click or
  tap, plays the theme while the engine is loading, then loads `assets/sound` in the order it
  is needed and never blocks: a missing file costs one console warning. Music on the road
  rests for half a minute after every second round, so that the place is heard. Volumes and mute
  live in the settings dialog and `love-rpg-sound` in localStorage. The download group `sound`
  belongs to "download all", not to any chapter.
- Mobile cards keep logical 44px targets and scroll when tall; short landscape
  map cameras show a closer view. Existing native dialogue/battle/reward buttons
  remain the decision controls. `ui_scroll.rs` handles touch dragging as well as
  desktop wheels/page keys. No parallel map-entry toolbar is added.
- Verification: `python3 -m unittest discover -s tools -p 'test_*.py'`,
  `tools/test_pwa_cache.cjs` (real Chromium worker/update/offline tests),
  `tools/test_sound.cjs` (loop seams, timing, keys, missing files, settings, measured on the
  player's output; `TEST_BROWSER=firefox` or `webkit` tests it there), and
  `tools/test_web_game.cjs` (actual compiled WebGPU title/chapter/offline screenshots).
  Use `NODE_PATH` for Playwright and `CHROMIUM_EXECUTABLE_PATH` on Nix.
- The open book has the whole screen, its bookmarks and its seal lie at the edges: `window.loveInventory` tells the
  page to keep its own buttons away from there. The seal, Esc and a tap beside the book put it away.
