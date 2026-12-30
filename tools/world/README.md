# Painted locations

One Blender scene is the single source of truth for a location: what the player sees, where they can walk,
what hides them, where water is and what the wind moves. The picture is painted over the rendered scene.

    places/<place>.py      the scene: SIZE, CENTRE, MOODS, ANCHORS, build(), optional LIGHTS
    places/<place>.json    {"<mood>": {"seed": 1, "look": "...", "materials": "...", "detail": "..."}}  words for the painter; `materials`
                           replaces "weathered grey roof tiles, aged timber, stained white plaster, worn stone": name what is there
                           "ground": {"closed": [outline], "open": [outline], "raised": [[metres, outline]]}, for what only the
                           painter put there (see export.py): people walk around it, through it, over it; "seats": [[x, y, height]],
                           what the party sits on at the fire of a camp: a log, a flat stone, the ground, where no flame reaches them
    kit.py, props_*.py     buildings, ground, water, plants, props
    place.py               runs in Blender: beauty.<mood>.png, data.npz, walk.npz, place.json
    export.py              geometry -> assets/places/<place>/{height,aux}.webp, ground.place; picture -> <mood>.webp
    paint.py               beauty.<mood>.png -> painting (needs PAINTER and ENLARGER, see its header)
    level.py               does the painting still lie over its scene? run it after every new painting (see its header)
    thumbs.py              paintings -> assets/places/<place>/<mood>.small.webp, what the atlas shows of them; run it after every new painting
    ../sound/surfaces.py   what feet meet there -> src/game/sound/ground.txt; run it whenever a place was rebuilt

Three places have a part that comes to look different (`LATER` in `painting.rs`, `changed()` in `painting.wgsl`): the
middle mirror of `mirror_gallery` turns round (`mirror.turned.webp`), the pearl of `nuwa_altar` goes out
(`pearl.out.webp`), the gate of `final_pool` shuts (`gate.shut.webp`, and `gate.mask.webp` where a leaf can be seen:
inside the ring and not behind a dragon). Such a picture is a cut of the painting, repainted by klein, its colours fitted
to the painting, and transparent wherever nothing changes.

## Space

Metres, Z up. The camera is orthographic, looks from +X -Y towards -X +Y, elevation 36 degrees. On screen:
world (1,1) is right, (-1,1) is up (away), (1,-1) is down (near). SIZE (48, 30) is the picture in metres across
the screen; keep it. The game shows about 15 x 8.6 m at a time, so every 8 m needs something worth looking at.
A person is 1.7 m tall. Everything within 48 x 30 m must be filled out to the picture's corners: no empty void,
no visible end of the world. Check the corners in beauty.png.

## Anchors

`"name": (x, y, facing degrees with 0 = +X, reach metres)`. People and objects stand exactly there. Always:
`spawn`, `exit`, `guide`, `chest`, `spring`. Boss stages: `spawn`, `boss`. Others as the stage needs them: `story`, `event`,
`rest`, `market`, `fight1`, `fight2`, `elite`, `puzzle1`, `puzzle2`, `puzzle3`. An anchor is a place in the open where a person
can stand; the thing it belongs to (campfire, stall, well, crystal) is modelled right behind or beside it.
`spring` is by the water source that heals, `chest` in a corner that rewards looking around, `exit` at the road out,
fights on ground at least 6 m across, `boss` on an arena at least 14 m across. Anchors are at least 4 m apart and the
way from spawn to exit passes the required ones in a natural order. place.py reports unreachable anchors and export.py
reports hidden ones: both lists must say none.

The scene is built around `ANCHORS`: grass and stones keep clear of them. Once a place is painted they stay as they are,
and a spot that has to move is written into `MOVED = {"name": (x, y, facing, reach)}`, in metres on the map.

## What makes a place good

- A strong silhouette and one landmark that says where you are; a readable main path; side pockets.
- Nothing repeated in a row, nothing on a grid, no bare plains. Break edges with `wobble`, overlap plants and stones,
  vary height, lean, scale and rotation. Ground changes material where people walk.
- Evidence of the story: what the stage text mentions can be seen.
- Walkable ground and water never disagree: water is a `water*` object, banks and quays end in a visible edge.
- Nothing tall right in front (towards +X -Y) of walkable ground or anchors.
- Names matter: objects called willow, bamboo, tree, banana, shrub, grass, reed, banner, cloth, lotus sway in the wind;
  `water*` becomes moving water; `decal*` is laid over the finished painting.
- `mat(name)` colours come from PALETTE; `EMIT` ones glow; `lamp()` registers a light so it flickers and lights people.
