"""Creatures with a build of their own, one module each; rig_beast.py makes them.

A module holds, in metres of the finished creature (feet at 0, facing -Y, its left hand at +X):
  HEIGHT    of the whole model
  BONES     (name, parent, head, tail), parents first, the first one is `root`
  CLIPS     {clip: (seconds, repeats, pose(p, t, T))}; the game asks for: ready strike heavy cast charge guard hit stagger fall walk idle run roar
and, where needed:
  YAW       degrees to turn the generated model until it faces -Y
  FACES     triangles (20000)
  DROP      (centres, normals) -> mask of the faces to throw away
  ADD       (bmesh, colour layer of the loops) adds geometry of its own, painted by vertex colour with alpha 1
  TONE      exponent on the skin's brightness; below 1 lifts the shadows
  GLOW      [dict(at, radius, colour, near)]: skin inside the ball that is near the colour shines by itself; see skin.py
  PAINT     (skin, mesh) -> skin: paints on the finished N x N x 4 skin, rows from below; alpha 1 is no glow, .1 all
  UNWRAP    (body object): lays out the skin on the texture; chains.unwrap() makes few large pieces, 3 times as sharp
  MOUTH     opens closed lips, see cut_mouth
  VOXEL POWER SMOOTH WEIGHTS   how the skin follows the bones
  BACKS     (centres) -> mask of the faces that get a back of their own where a move shows their inside, which the game does not draw
"""
import importlib

KEYS = "HEIGHT BONES CLIPS YAW FACES DROP ADD TONE GLOW PAINT UNWRAP MOUTH VOXEL POWER SMOOTH WEIGHTS BACKS".split()


def load(name):
    module = importlib.import_module(f"beasts.{name}"); return {k.lower(): getattr(module, k) for k in KEYS if hasattr(module, k)}
