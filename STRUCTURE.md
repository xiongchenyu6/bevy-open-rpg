# 御剑行 (love-rpg)

A xianxia RPG in Bevy: one life on 41 stages in seven chapters. Every stage is a painted location in which 3D
people walk, talk and fight. A stage opens, its people and marks wait at named spots, what must be done opens the
way on, a boss ends the chapter, and the last one leads to one of four endings. There are no levels: a journey
grows by treasures, arts, demon marks, the seal of each chapter and by 道心 and 情缘.

## Runtime

- Bevy **0.19.1** without default features, see `Cargo.toml`. There is no native audio (alsa) and no gamepad
  (udev); the web build plays its sound through WebAudio (`sound.rs`). Windowing is Wayland only: run inside
  `nix develop` or direnv, which put Wayland, libxkbcommon and the Vulkan loader on `LD_LIBRARY_PATH`.
- `src/main.rs` calls `love_rpg::run()`, `src/lib.rs` opens the window and adds `GamePlugin` and the input.
- `AppState` (`state.rs`): `Title`, `NodeMap` (the hop to the next stage; the web build waits here for the files
  of a chapter), `RunScene` (a stage on foot), `Battle`, `Reward`, `Ending`. Conversations, the book and the atlas
  lie over `RunScene` and are resources, not states.
- `GamePlugin` (`game/mod.rs`) has neither camera nor input: `DesktopInputPlugin` turns keys, mouse and touch into
  `Intent`, and the capture binary writes `Intent` from a script. Everything reads `Intent` only. `input.rs` also
  weighs presses: a mouse acts at once, a finger chooses with the first touch and acts with the second, one that rests
  asks what a thing is, and a press meant for the last screen does nothing on the next (`Hush`).
- `core.rs`: `Intent`, `PlayerStats`, the fonts and `Rng`, from which all chance of a journey comes.
  `journey.rs`: `MapKind` (the places as the story names them), `Companion`, `BossKind`.

## The painted world (`src/game/world/`)

One Blender scene per location is the source of the picture and of the rules, so what looks like water or wall is
water or wall (`tools/world/README.md`). `assets/places/<place>/` holds `ground.place` (frame, walkable ground,
heights, lamps, named spots), `height.webp`, `aux.webp` and for every light the painting and its light map.
Map coordinates are metres; +x runs to the lower right of the picture, +y to the upper right.

- `place.rs` reads the location file; `ground.rs` moves people on the walkable ground, along edges, by paths, and
  around whoever stands in the way (`keep_off`).
- `painting.rs` with `shaders/painting.wgsl` shows the picture and what moves in it: water, wind, flames, boats, mist,
  lamps, shadows, and the stroke where somebody pointed (`Pointed`). `Mood` is light and weather, `Glow` a light that
  moves, `Quench` a place where the painting loses its light and its fires go out. The blue channel of `height.webp`
  says what a pixel is (`shaders/place.wgsl`): leaves, a flame, the air it licks into, a boat, a lamp afloat, water.
- `marks.rs` lays a dark touch under every foot and body and rings on the water people step into; `rain.rs` lets it
  rain in strokes; `fire.rs` tears tongues and sparks off the painted flames. Each has its shader of the same name.
- `people.rs` with `shaders/people.wgsl`: `people/<name>.glb` and its painted skin `<name>.webp`, inked outline, light
  taken from the painting around the person. What stands in front hides them, softly where it is leaves or a flame, and
  leaves a thin line; what does not reach their knees hides nothing (`painting::hides` is the same rule for tests). All
  humans share the clips of `people/human.glb`, matched by the names of the bones; creatures bring their own. `Motion`
  says what somebody does, `Gaze` where they look, `PersonLook` what the story does to their looks, `Held` what they
  have in hand.
- `view.rs`: the camera at the painter's angle. It never shows what lies beyond the painting, except below a
  conversation that covers it (`PlaceCamera::covered`). `Lens` leads from the location to the interface.

A new location needs its Blender scene, a line in `stages.rs`, one in `sound.rs` (`air`) and what feet meet there
(`tools/sound/surfaces.py`); tests name what is missing.

## The journey (`src/game/roguelike/`)

- **`mod.rs`** — registers the systems of all screens and holds `RunState`: chapter, stage, treasures, arts, marks,
  道心/情缘, companions, what has been told and decided, falls. `JOURNEY_BEATS` names every stage with its place, its
  objective and what is said at the way on; `JOURNEY_MARKER_PLANS` what waits there; `JOURNEY_INTROS` what the party
  says on arrival; `CHAPTER_CLEAR_REWARDS` seal and breakthrough of each boss; `battle_mods_for` how strong foes are.
- **`graph.rs`** — `NodeKind`, what can wait at a spot. Chest, spring and guide are optional, all else opens the way on.
- **`content.rs`** — the words: 7 chapter cards, 21 stories in the order of their
  stages (the first of each chapter in `STORY_SCENES`, the others in `STORY_EXTRA`),
  22 events, each with a number for life (`event(id)`; 15 belong to one stage each,
  7 are the turns of 阿狸's three and 苏弦's two meetings), option costs/risks/rewards,
  seven boss confrontations, the red cord, what each stall sells (`stall`), camp setup
  prose and four endings. The fox relationship can be repaired; the musician's first choice changes
  her reunion gift.
- **`stages.rs`** — the 41 stages: place and light, who tells the story and at which
  spot, the stage's own event and enemies, the people who only live there (`Folk`), and
  those who come to light with the answer to the story (`Found`), with what they say.
  Whoever stays has a line for somebody who comes back (`adds`).
  A spot `<name>_seat` in the place's `ground.place` seats whoever belongs to `<name>`.
  Its tests pin which story and which meeting is told at which stage.
- **`scene.rs`** — the rules of a stage on foot, without a picture: `RunSceneState` (marks, which finds have been seen,
  where the hero is, what of the mechanism is lit), walking by key and by click (short ways at a walk), meeting foes,
  using what is near, leaving. A press means the highest walkable ground on its line of sight, and beside it the
  nearest edge as seen on the screen (`point`). `make_room` says who is walked around. A fight settles its mark only when it is won; a chest that proved to
  be a mimic stays one. `watch` steers the capture driver.
- **`standing.rs`** — who stands where, and what they do there: the party at the start, everybody a stage holds, the
  freed and the fallen after a boss. Its test looks at all of them on all stages, at the hero wherever he stops to
  talk, and at the party around every fire: the painting hides nobody by more than a tenth, and nobody stands in a
  fire. When it fails, the spot in `ground.place` has to move (`MOVED` in `tools/world/places/<place>.py`).
- **`cast.rs`** — puts the stage on the screen: location, hero, companions, locals, foes and finds, how they walk and
  turn to each other, who comes over when the words call them (`come_over`), who turns up and who leaves, and the
  lights of the mechanism: those that come on (`Glow`) and painted ones that go out (`Quench`).
- **`staging.rs`** — how a stage is played to the audience: `frame_scene` keeps whoever talks in the part of the screen
  that the conversation leaves free, `Camp` gives everybody a seat around the painted fire, where the painting hides
  nobody, and something to do there.
- **`gate.rs`** — the last gate is pushed shut while the story's last words are read. One clock moves the leaves, the
  four who push, the light that goes out and the camera; each page says how far it may run (`UNTIL`), and it hurries
  when the reader is ahead.
- **`hud.rs`** — vitals, the next thing to do (`aim`: the goal of the stage, then what is left of it by name, then the
  way on), the small map, names and hints next to people, the title of a location.
- **`page.rs`**, **`event.rs`**, **`dialogue_ui.rs`** — a conversation: its pages and answers, what an answer does,
  and how it looks. Costs are checked before the dice; an answer is settled once. A line may name who speaks
  (`@linger …`, or `@final_oracle=白衣人 …` for another name on the screen) and what the face shows
  (`@linger:sad …`; the moods are `glad`, `sad`, `firm` and `hurt`), and in front of all that who comes over
  meanwhile (`>aunt …`). A page that nobody speaks has no portrait. Whoever holds a key, the mouse button or a finger
  runs through the lines (`InteractiveInputState::rushes`), never through a question.
- **`plate.rs`** — the great moments as paintings: `#meeting …` in front of a line lays one over the stage while that
  line is read. The eye wanders over it between two points of `PLATES`, and ink closes before it and opens on it.
- **`narrative.rs`** — `Cost`, what an answer promises and gives, compensation for what the hero already has, and
  `RunState::narrative_log`, the ledger of every settled decision from which journal and endings are written.
- **`puzzle.rs`** — the mechanisms: parts to touch in order, with a clue; a wrong touch costs nothing but time.
- **`commission.rs`** — errands of the locals. **`hex.rs`** — demon marks, gifts with a price.
- **`skill.rs`** — the twenty arts. `SkillDef::force` and `affliction` are shares of the hero's attack.
  `ALL_SKILLS` is the one source for rewards, battle and book.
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
- **`save.rs`** — the journey is saved while it is walked, on the desktop in `~/.local/share/love-rpg/`, in a browser
  in localStorage. A victory deletes the save; after a defeat it holds the next try, before the lost fight. Its line
  `place=` is for the page, which names the place on its button.
- **`title.rs`** — the living key art (`ui::vista`) with the written name and the entries as brush
  strokes. `Menu` knows where a saved journey stands (`Stand`); giving it up for a new one takes a
  second press. A journey from before the story was written anew cannot go on: a line says so until a new one begins. `SettingOut` begins or loads the run as soon as the chapter's files are there.
  `FirstPicture` holds everything the title shows; `tools/title_assets.txt` lists the same files
  for a browser's first download.
- **`reward.rs`** — three hanging scrolls over the place of the fight. `roll_rewards` makes the
  offers, each of another kind (a relic for certain after an elite or a boss); `settle` gives the chosen one and says
  where the journey goes on: back on the stage, in the next chapter with its breakthrough and
  chapter seal, or at the ending that the hero's heart decides.
- **`ending.rs`** — a victory unrolls as a handscroll: picture and story (`content::Ending`), figures,
  the three decisions that weighed most (`turning_points`) and the side stories' echoes, on one page
  or, on small screens, two. A defeat is one quiet picture with a new journey or the title to
  choose from.
- **`*_tests.rs`** beside these three play them headless with `ui::trial`, which lays a screen out
  with the real fonts, moves a pointer and presses keys, and checks that everything fits on five
  shapes of screen.
- **`web_files.rs`** — which files each stage shows; its test writes `tools/stage_files.txt` with `WRITE_LISTS=1`.

## The interface (`src/game/ui/`)

- `ink.rs`: a painted piece is a node with `Paint`, a mask made with a real brush (`assets/ui/ink`), a colour and
  sometimes a picture inside it. `Drawn` lets it appear as a brush would draw it, `Drying` takes it away, `Level` makes
  it a gauge, `Tone` eases its colour. `Kit` is what a screen builds with; `pieces.rs` holds what several share.
- `mod.rs`: the colours and `Canvas`, the screen in units of the interface (`narrow`, `short`). Every screen lays
  itself out for the canvas; a phone gets its own arrangement, not a smaller one.
- `Tooltip` on a node with `Interaction` explains a sign without words, on hover or a long touch.
- `unroll.rs`: scrolls that open. `vista.rs`: paintings that live. `ui_scroll.rs`: whatever is longer than its window.
- `trial.rs` lays screens out in tests with the real letters, moves a pointer, presses keys, and checks that all fits
  on every shape of screen.

## Battle (`battle.rs`, `battle/`)

A fight begins with `PendingEncounter { zone, kind, foe }` and runs through the phases `Menu`, `PlayerActing`,
`EnemyActing` and at the end `Won`, `Lost` or `Fled`. The rules only change `BattleState`; the location acts it out
and the screen tells what the picture cannot. `RunState` and `RunBattleMods` shape every fight (relics, hexes, camp,
companions, the vow of the chapter); the numbers of the foes and of the seven bosses with their second forms stand at
the head of the file and in `boss_phase2_transform`, `boss_special_attack` and `next_intent`. The haze of the
miasma root is `BattleState::miasma`, up to five layers that bite past every guard; a blow of an element it fears
takes one away, a broken stance all of them.

- `rules.rs` — what a command does (`act`), what the foe's turn does (`foe_turn`), and what both would do (`foresee`,
  `answer`). A forecast is the same code on a copy of the fight, once with bad and once with good dice (`Dice`: the
  run's `Rng`, or `Loaded`). A new rule therefore needs no second place where the screen learns of it.
- `tactics.rs` — what a foe can mean to do (`EnemyIntent`) and the stance. Every foe has its own order of moves
  (`EnemyDef.moves`), which the screen shows two moves ahead. Blows add pressure,
  at `EnemyDef.stance` (6 to 12) it breaks, the foe misses its turn and the next blow hurts half as much again. Who
  guards against a heavy blow may counter it.
- `formation.rs` — where everyone stands and how close the camera is, worked out from the outlines of the figures
  (`body_of`; `body_tests.rs` measures them on the models) and from the room that the interface leaves free
  (`ui/layout.rs`), for lying, low and upright screens. It also finds the room for the foe's sign and for numbers.
- `posts.rs` — where in the location the fight takes place: open ground near the meeting point where nobody is hidden
  by something painted and something stands in the picture above their heads (`worth`). `posts_tests.rs` asks every
  fight of the journey on every screen.
- `arena.rs` — sends everyone there and holds camera, sheet and lights. They walk when it is a few steps and nothing is
  in the way (`Posts::afoot`); otherwise the picture changes under ink (`moments::wash`). Nobody looks on: whoever does
  not fight fades and is back on the road. `Sight` tells the interface
  where the two are on the screen, and where there is room for a sign.
- `acts.rs` — acts the fight out. `plan` turns what the rules decided into an `Act`, a way through the blow leg by leg
  with its clips; `perform` moves everyone along it, and `waiting` is how they stand in between.
- `moves.rs` — how each of them fights: clips with the second at which they strike and how far they reach, how they
  get to the other (`Approach`), what they hold. New clips or bodies need their numbers here and in `body_of`.
- `feel.rs` — contact timing. `observe` turns each loss of health into a cue (weight, delay to the visible contact);
  health and marks on the screen change with that contact (`pending_damage`), not with the rule. `dt()` is the clock of
  the fight, which hit-stop holds; shake, flash and poses come from here. Tuning is constants at the top of the file.
- `impact_post.rs` — one pass over the finished picture (`shaders/battle_impact_post.wgsl`): ink on paper for an instant
  after a heavy blow, ripples, red from the edges when the hero bleeds, colours that run out when he falls.
- `ui/` — the screen: `layout.rs` (where the parts are on every shape of screen), `sides.rs` (the hero's plate, the
  foe's facing it with health, stance and weak spots, the companions, all afflictions), `intent.rs` (the foe's next move
  over its head with what it takes, crossed out when the chosen command prevents it), `commands.rs` (six commands or
  the arts in their place, the strip that says what would come of the chosen one, the lessons of the first fight),
  `news.rs` (one line at the top), `moments.rs` (other ground, a boss steps up, victory, defeat) and `numbers.rs`.
- `sim_tests.rs`, `playtest.rs` — whole fights and journeys through the real systems without a picture. The sweeps are
  `#[ignore]`d tests; `scripts/balance.sh` plays them and prints who wins how often. They use fixed seeds, so a change
  that leaves the rules alone leaves the tables alone.

`battle::skill_cost` is what an art costs with all treasures and marks; input, screen, book and capture use it.

## Effects (`vfx/`)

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
- `blows.rs` — contact marks, `Trail` (the stroke a blade leaves, fed by `acts::follow_blades` from the
  bone of the hand), guard, ultimate, `blessing` (potions, companions' help), the blows of foes (`Assault`:
  `moves::assault_of` picks it by the clip the foe strikes with, so a palm does not leave claw marks),
  `tumble` (a body hits the ground) and `parting`: the ink of a beaten foe blows away while `people.wgsl`
  wipes the figure and its shadow off the picture (`PersonLook::dissolve`).
- `status.rs` — lasting afflictions, which fade when they end, and the moment they bite.
- `mirror.rs` with `shaders/mirror.wgsl` — still water that shows the stages the hero came through: the robe of the
  last boss and the pool at its feet, on the road as in the fight.

`arena::hold_sheet` keeps the sheet on the spot where the two stand and tells how far each has left their
place (`Strides`), for effects that stay with somebody (`Effect::staying_with`); `arena::shine` turns the
brightest `Canvas::lights` into lights of the location.

## Sound (`sound.rs`)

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
  timed to it. `strokes` lists what a skill's picture strikes besides that contact; `moves`
  says what the enemy's blow looks like and `acts` when a felled body meets the ground. The effects
  `swords` and `stars` are written to the beats of their pictures in `vfx/skills.rs`.
- A new location needs a line in `air` and in `sound/ground.txt` (`tools/sound/surfaces.py`
  writes it from the place's build data; run it again after changing walkable ground); a test
  names what is missing.

## Controls

- 地图: 方向键/WASD 移动 · 空格与身旁的人或标记互动 · 清完标记走「门」过图 · M 此地的图，再按是全程长卷，再按收起
- ESC 或行囊按钮: 打开/合上行囊之书 · 左/右 或 1–4 换页 · 方向键看图 · 滚轮、拖动、上/下 滚动 · 点书外合上
- 对话/选项: 上/下 选择 · 空格 确认 · 按住空格、鼠标或手指 快进到下一个选择
- 战斗: 方向键选指令(出剑/御守/仙术/绝技/灵药/脱身),空格/Enter 使出;1–6 直接使出,仙术里是 1–8;Esc 从仙术退回;
  鼠标指到即选、点击使出,手指先点选、再点使出
- 标题/败局: 上/下、数字键或点选 · 空格确认
- 战利: 左/右、数字键或点选 · 空格收下
- 结局: 任意确认键先显示全文，再按翻页或回到标题

## Verification

- `scripts/check.sh` is everything that must hold before a commit: format, clippy for desktop and web, tests.
- `scripts/run_audit.sh [out]` plays all 41 stages through the real game by `Intent`: every conversation, fight and
  reward. It must end in victory with all tasks and seven seals; `told.txt` holds every word of that journey.
  `VERIFY_DETERMINISM=1` plays it twice and compares. It proves that the journey can be finished, not that it is fun.
- `scripts/balance.sh [out]` plays some thousand fights and whole journeys by the rules alone, with players of
  different skill, and prints who wins how often.
- `cargo run --bin capture -- <out> <frames> <preset>` draws the game without a window and saves every frame. An
  unknown preset prints the list: `rogue-*` for the journey, `battle-*` for the states of a fight, `rogue-told-*` for
  conversations, `rogue-skill`, `rogue-foe`, `rogue-book*`, `rogue-atlas*`, `rogue-ch2` to `rogue-ch7`.
  `CAPTURE_STAGE=<chapter>.<stage>` goes to any stage, `CAPTURE_SIZE=390x844` shapes the screen, `CAPTURE_TOUCH=1`
  plays with a finger, `CAPTURE_FOE`, `CAPTURE_SECOND_FORM`, `CAPTURE_ELITE` and `CAPTURE_PARTY` say who fights,
  `CAPTURE_SKILL=3,7` which arts are cast, `CAPTURE_BARE=1` leaves the interface away.
- `cargo run --bin place -- <place> <out> …` shows one location with people in it, for judging a painting.
- `cargo run --bin playtest -- 5.3` opens a window at any stage of the journey; `playtest -- saves <folder>` writes a
  save at each of the 41, for looking at them in a browser.
- `tools/native_wayland_keyboard.sh`, `native_wayland_pointer.sh` and `native_play_input.py` press keys and move the
  pointer in a Wayland compositor of their own.
- The web page and the web build have checks of their own, see below.

## The page around the game

The page is plain HTML, CSS and ES modules in `web/`, without a build step. It opens as the title screen of
the game and turns into the running game without a cut.

- `index.html`, `styles.css` — the title painting over the whole window. Painting, name, seal and stroke stand
  exactly where `shaders/vista.wgsl` and `roguelike/title.rs` put them, so change both sides together. Tiny copies
  of the paintings are in the stylesheet and are seen, blurred, until the real ones have arrived:
  `tools/page/standins.py` puts them there again when a painting has changed.
- `launcher.js` — the one stroke that begins the game or goes on with the saved journey, whose place it names. It says
  what has to come before the first step, tells how much has arrived and what to do when something fails. `engine.js` compiles the engine while it arrives and waits for `loveUiReady`; no timer hides
  the loading.
- `stages.js` — reads where the saved journey stands; brings the files of its stage, or of the first one, while the title
  stands there. After that it brings a stage when the game asks for it, with a sheet of paper if that takes longer
  than a moment; asks once in a chapter where data costs money; fetches the next six stages ahead without a word,
  one after the other, and drops that at once when the player wants something else.
- `settings.js` (sound, pace of the writing, language, full screen, back to the title), `saved.js` (which chapters are saved, saving them all, making
  room), `install.js` (home screen), `sheet.js` (how a sheet of paper is put away), `stroke.js` (words on a brush stroke).
- `texts.js` and `names.js` — every word of the page in Chinese and English; what is written with the brush is in
  `names.js`. The game itself is told in Chinese. `web/fonts/` holds just the letters of these two files and of the
  names of the places, so run `tools/ui/fonts.py` after a new word.
- `store.js` and `tools/sw-template.js` — the saved copy. The service worker keeps files by their SHA-256, opens a
  saved release without a connection, takes a newer one only when the player wants it, and leaves an open tab with
  the release it began with. It asks for many small files at once and for few large ones. `web/sw.js` is generated with the list of files in it.
- `tools/page/icons.py` draws the app icons, `tools/page/signs.py` the icons that only the page shows.

Page and game speak through `window` (`src/game/web_runtime.rs`):

| set by the page | |
|---|---|
| `loveMenuOpen`, `loveDownloadsOpen` | a sheet of the page is open: the game rests and hears no key |
| `loveWritingPace` | how fast conversations are written, as a multiple of the usual speed |
| `loveGoHome` | the player wants to go back to the title; the game takes it back |
| `loveStageDownload` | `{stage, status}` with a stage like `2.5` and `downloading`, `ready` or `cancelled` |
| `lovePrepareStage(stage, onTheWay)` | the game asks for the files of a stage; `onTheWay` from one to the next there is no way back, only a pause |
| `loveReleaseStages()` | the journey is over, its files may go |

| set by the game | |
|---|---|
| `loveUiReady`, `loveUiError` | the title is drawn and listens; a file of the title has not come |
| `loveState`, `loveDialogue`, `loveReading` | what is on the screen, for the place of the settings button |

- `web_runtime.rs` installs a web-only AssetReader gate before DefaultPlugins: what `tools/title_assets.txt` lists
  is read at once, everything else waits until a stage is prepared. Native behaviour does not depend on the browser.
- Groups of files (`tools/generate_web_manifest.py`): `core` (page, engine, title), `common` (what any stage may
  show), `stage1.1`–`stage7.11` (`tools/stage_files.txt`, written by a test of `roguelike/web_files.rs`) and their sums
  `chapter1`–`chapter7`, `sound`, which never holds anything up, and `optional` (licences and lists).
- `scripts/build_web.sh` fingerprints the sources, Cargo files and build inputs. With
  `WASM_REUSE_BASE_URL`, an exact verified published engine is reused for shell/art
  updates; changed compiled inputs rebuild normally. `tools/retain_web_releases.py`
  retains two previous immutable releases before the existing release→Pages flow.
- `web/sound.js` (`window.loveSound`) opens WebAudio with the first real key press, click or tap, plays the theme while
  the engine is loading, then loads `assets/sound` in the order it is needed and never blocks: a missing file costs one
  console warning. Music on the road rests for half a minute after every second round, so that the place is heard.
  Volumes and mute are the fields with `data-sound` in the settings, kept under `love-rpg-sound` in localStorage. The
  group `sound` comes with "save all", not with any stage; what has been heard once is kept anyway.
- Checks: `python3 -m unittest discover -s tools -p 'test_*.py'`, and in a real Chromium with a stand-in for the
  engine (`tools/page/`): `node --test tools/test_page.cjs` (what a player meets) and `tools/test_saved_copy.cjs`
  (what the service worker promises). `tools/test_sound.cjs` measures the player's output: loop seams, timing, keys, missing
  files, settings; `TEST_BROWSER=firefox` or `webkit` does it there. `tools/test_web_game.cjs` plays the compiled game.
  `tools/page/photos.cjs` takes pictures and films of every state of the page. All need `playwright-core` in
  `NODE_PATH` and a browser in `CHROMIUM_EXECUTABLE_PATH`.
- The open book has the whole screen, its bookmarks and its seal lie at the edges: `window.loveReading` tells the
  page to keep its own buttons away from there. The seal, Esc and a tap beside the book put it away.
