# Assets

Everything under `assets/` is loaded by the game; what it was made from stays outside the repository. Paths in code
omit the `assets/` prefix, and many are built with `format!`. Pictures are WebP. All pictures and models were made for
this game with open models (FLUX.2 klein, Z-Image, TRELLIS.2, RealESRGAN) and finished by the tools below; the
geometry, the lettering, the brush marks and every sound are the work of the tools themselves.

| Directory | Contents | Made by |
|---|---|---|
| `places/<place>/` | `ground.place` (frame, walkable ground, heights, lamps, named spots), `height.webp`, `aux.webp` (water, wind, what hides people), for every light `<light>.webp` with `<light>.light.webp`, and `<light>.small.webp` for the atlas | `tools/world`, see its README |
| `people/` | `<name>.glb` (skinned mesh) and `<name>.webp` (painted skin); `human.glb` holds the clips of all humans, creatures and `chest` have their own | `tools/cast` |
| `faces/` | who speaks, by the name of the model; the four travellers also `_glad`, `_sad`, `_firm` and `_hurt`, all painted over the calm one | `tools/ui/art.py` |
| `plates/` | the great moments of the story, seen behind the words (`plate.rs`) | `tools/ui/art.py` |
| `events/` | one picture for every encounter, by its number | `tools/ui/art.py` |
| `ui/cards`, `ui/skills`, `ui/hex`, `ui/icons` | treasures and goods, arts, demon marks, signs | `tools/ui/art.py`; the signs of the page by `tools/page/signs.py` |
| `ui/title`, `ui/ending` | the key art, lying and standing; one picture for each ending | `tools/ui/art.py` |
| `ui/ink` | brush masks and the drawings of the book, white with the ink in the alpha: the game gives them their colour | `tools/ui/{lettering,mist,drawings}.py` |
| `ui/paper` | scrolls, sheet, seals, silk, the book with its cover and bookmark | `tools/ui/{book,cloth}.py` |
| `ui/atlas` | the country along the journey, lying and standing (`_up`), on white | `tools/atlas/scenes.py` |
| `effects/` | `brush.webp` (bristles, load of paint, paper) and `marks.webp` (5×4 painted marks): numbers, not colours | `tools/effects/paint.py` |
| `fonts/` | `body.ttf` (Noto Serif SC) and `brush.ttf` (Ma Shan Zheng), cut down to the letters in use, with their licence (SIL OFL 1.1) | `tools/ui/fonts.py` |
| `shaders/` | WGSL | |
| `sound/` | music, ambience, effects and their catalogue | `tools/sound` |

## Rules

- After new words run `tools/ui/fonts.py`; after a new painting `tools/world/thumbs.py`; after changing walkable ground
  `tools/sound/surfaces.py`; after a file that a chapter shows is added or renamed the test of `web_files.rs` with
  `WRITE_LISTS=1`. Tests name what was forgotten.
- `tools/ui/art.json` describes every picture of the interface with its prompt, seed and cut. The titles, the endings,
  `events/09`, `events/10` and `icons/flee` were finished by hand: do not make them again with `art.py`.
- `tools/cast/cast.json` describes the people. A person is painted as a sheet, turned into a mesh, bound to the common
  skeleton and painted again from the sheet; creatures have a skeleton and clips of their own in `tools/cast/beasts`.
- The paper areas of `ui/paper/book.webp` are constants in `book/layout.rs`; the distances of `tools/atlas/scenes.py`
  repeat those of `atlas/plan.rs`; the page's title in `web/styles.css` repeats `vista.wgsl` and `title.rs`.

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
