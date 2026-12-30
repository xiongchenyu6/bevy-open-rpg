"""Build one location, render its reference passes and export its walkable ground.

blender -b -P tools/world/place.py -- <place> <outdir> [--scale 42.67] [--only beauty,data,walk] [--samples 48] [--moods night,dream]

Outputs: beauty.<mood>.png (lit reference for the painter), data.npz (height, normal and object id per pixel),
walk.npz (height, open and reachable cells), place.json (camera, anchors, lamps, objects). export.py turns them into game files.
"""
import argparse
import importlib.util
import json
import math
import os
import sys

import bpy
import numpy as np
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
ELEV = math.radians(36)
R2 = math.sqrt(0.5)
RIGHT = Vector((R2, R2, 0))
UP = Vector((-math.sin(ELEV) * R2, math.sin(ELEV) * R2, math.cos(ELEV)))
VIEW = Vector((-math.cos(ELEV) * R2, math.cos(ELEV) * R2, -math.sin(ELEV)))
CELL = 0.125          # walk grid resolution in metres
RADIUS = 0.28         # agent radius
KNEE, HEAD = 0.30, 1.65
PUDDLE = 0.05         # deeper water than this is not walked through


def camera(size, centre, scale):
    sc = bpy.context.scene
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    sc.collection.objects.link(cam); sc.camera = cam
    cam.data.type, cam.data.sensor_fit, cam.data.ortho_scale = "ORTHO", "HORIZONTAL", size[0]
    cam.location = Vector(centre) - VIEW * 150
    cam.rotation_euler = VIEW.to_track_quat("-Z", "Y").to_euler()
    cam.data.clip_end = 400
    sc.render.resolution_x, sc.render.resolution_y = round(size[0] * scale), round(size[1] * scale)
    sc.render.resolution_percentage = 100


def sun(rot, energy, colour, angle=0.06):
    light = bpy.data.lights.new("sun", "SUN"); light.energy, light.color, light.angle = energy, colour, angle
    o = bpy.data.objects.new("sun", light); o.rotation_euler = [math.radians(a) for a in rot]
    bpy.context.scene.collection.objects.link(o)


MOODS = {  # key light rotation, energy, colour; sky colour, strength; exposure
    "day": (((48, 0, 20), 3.6, (1.0, .95, .86)), ((.55, .68, .85), 0.75), 0.0),
    "overcast": (((30, 0, 10), 1.6, (.92, .96, 1.0)), ((.62, .70, .78), 1.0), 0.0),
    "dusk": (((68, 0, 75), 3.4, (1.0, .56, .28)), ((.36, .34, .55), 0.65), 0.0),
    "night": (((42, 0, -25), 1.5, (.42, .60, 1.0)), ((.07, .13, .24), 1.0), 0.6),
}


def beauty(out, moods, mood, samples):
    sc = bpy.context.scene
    key, sky, exposure = moods[mood]
    for o in [o for o in sc.objects if o.type == "LIGHT" and o.name.startswith("sun")]: bpy.data.objects.remove(o)
    sun(*key)
    world = bpy.data.worlds.new("sky"); sc.world = world; world.use_nodes = True
    bg = world.node_tree.nodes["Background"]; bg.inputs[0].default_value, bg.inputs[1].default_value = (*sky[0], 1), sky[1]
    sc.view_settings.exposure = exposure
    sc.render.engine = "CYCLES"
    prefs = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA"):
        try:
            prefs.compute_device_type = kind; prefs.get_devices()
            for d in prefs.devices:
                d.use = d.type == kind
            if any(d.use for d in prefs.devices):
                sc.cycles.device = "GPU"; break
        except TypeError:
            continue
    sc.cycles.samples, sc.cycles.use_denoising, sc.cycles.max_bounces = samples, True, 4
    sc.render.image_settings.file_format = "PNG"; sc.render.filepath = os.path.join(out, f"beauty.{mood}.png")
    bpy.ops.render.render(write_still=True)


def emission(name, build):
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear()
    out, em = nt.nodes.new("ShaderNodeOutputMaterial"), nt.nodes.new("ShaderNodeEmission")
    nt.links.new(em.outputs[0], out.inputs[0]); build(nt, em); return m


def data_passes(out):
    """Point-sampled height, normal and object id for every pixel, packed into data.npz."""
    sc = bpy.context.scene; vl = bpy.context.view_layer
    sc.render.engine = "CYCLES"; sc.cycles.device = "CPU"; sc.cycles.samples = 1; sc.cycles.use_denoising = False; sc.cycles.max_bounces = 0
    sc.cycles.pixel_filter_type = "BOX"; sc.cycles.filter_width = 0.01; sc.render.film_transparent = True
    sc.view_settings.view_transform, sc.view_settings.exposure = "Raw", 0
    s = sc.render.image_settings; s.file_format, s.color_mode, s.color_depth = "OPEN_EXR", "RGBA", "32"

    def geometry(socket):
        def build(nt, em):
            g = nt.nodes.new("ShaderNodeNewGeometry"); nt.links.new(g.outputs[socket], em.inputs["Color"])
        return build

    def ident(nt, em):
        info, comb = nt.nodes.new("ShaderNodeObjectInfo"), nt.nodes.new("ShaderNodeCombineXYZ")
        nt.links.new(info.outputs["Object Index"], comb.inputs[0]); nt.links.new(comb.outputs[0], em.inputs["Color"])

    raw = {}
    for name, build in (("pos", geometry("Position")), ("normal", geometry("Normal")), ("ids", ident)):
        vl.material_override = emission(name, build)
        path = os.path.join(out, name + ".exr"); sc.render.filepath = path
        bpy.ops.render.render(write_still=True)
        img = bpy.data.images.load(path); img.colorspace_settings.name = "Non-Color"
        a = np.empty(len(img.pixels), np.float32); img.pixels.foreach_get(a)
        raw[name] = a.reshape(img.size[1], img.size[0], 4)[::-1, :, :3]; os.remove(path)
    vl.material_override = None
    np.savez_compressed(os.path.join(out, "data.npz"), z=np.clip(np.rint((raw["pos"][..., 2] + 8) * 1000), 0, 65535).astype(np.uint16),
                        normal=np.clip(np.rint(raw["normal"] * 127), -127, 127).astype(np.int8), ids=np.rint(raw["ids"][..., 0]).astype(np.uint16))


def triangles(objects):
    dg = bpy.context.evaluated_depsgraph_get(); out = []
    for o in objects:
        me = o.evaluated_get(dg).to_mesh(); me.calc_loop_triangles()
        v = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get("co", v); v = v.reshape(-1, 3)
        m = np.array(o.matrix_world); v = v @ m[:3, :3].T + m[:3, 3]
        t = np.empty(len(me.loop_triangles) * 3, np.int32); me.loop_triangles.foreach_get("vertices", t)
        out.append(v[t.reshape(-1, 3)])
    return np.concatenate(out) if out else np.zeros((0, 3, 3), np.float32)


def sample(tris, step):
    """Points covering each triangle no further apart than step."""
    if not len(tris):
        return np.zeros((0, 3), np.float32)
    edge = np.linalg.norm(tris - np.roll(tris, 1, axis=1), axis=2).max(1); out = []
    n = np.minimum(np.ceil(edge / step).astype(int), 900); n[n < 1] = 1
    for k in np.unique(n):
        t = tris[n == k]
        i, j = np.meshgrid(np.arange(k + 1), np.arange(k + 1), indexing="ij"); keep = i + j <= k
        a, b = (i[keep] / k).astype(np.float32), (j[keep] / k).astype(np.float32)
        out.append((t[:, None, 0] * (1 - a - b)[None, :, None] + t[:, None, 1] * a[None, :, None] + t[:, None, 2] * b[None, :, None]).reshape(-1, 3))
    return np.concatenate(out)


def dilate(mask, r):
    n = int(math.ceil(r)); out = mask.copy()
    for dy in range(-n, n + 1):
        for dx in range(-n, n + 1):
            if (dx or dy) and dx * dx + dy * dy <= r * r + 0.01:
                out |= np.roll(np.roll(mask, dy, 0), dx, 1)
    return out


def level(tris):
    """The triangles that face up."""
    normal = np.cross(tris[:, 1] - tris[:, 0], tris[:, 2] - tris[:, 0]); normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-9)
    return tris[normal[:, 2] > 0.6]


def surface(tris, lo, shape):
    """Height of the highest triangle at every cell centre, -99 where there is none."""
    height = np.full(shape, -99.0, np.float32)
    for t in tris:
        x0, y0 = np.maximum(((t[:, :2].min(0) - lo) / CELL - 0.5).astype(int), 0); x1, y1 = np.minimum(((t[:, :2].max(0) - lo) / CELL + 1.5).astype(int), (shape[1], shape[0]))
        if x1 <= x0 or y1 <= y0:
            continue
        px, py = np.meshgrid(lo[0] + (np.arange(x0, x1) + 0.5) * CELL, lo[1] + (np.arange(y0, y1) + 0.5) * CELL)
        (ax, ay, az), (bx, by, bz), (cx, cy, cz) = t
        det = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
        if abs(det) < 1e-9:
            continue
        u = ((by - cy) * (px - cx) + (cx - bx) * (py - cy)) / det; v = ((cy - ay) * (px - cx) + (ax - cx) * (py - cy)) / det
        inside = (u >= -1e-4) & (v >= -1e-4) & (u + v <= 1.0001); view = height[y0:y1, x0:x1]
        view[inside] = np.maximum(view, u * az + v * bz + (1 - u - v) * cz)[inside]
    return height


def walk_grid(out, place):
    """Ground height and walkable cells, flood-filled from the spawn so nothing unreachable stays open."""
    scene = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    ground = level(triangles([o for o in scene if o["walk"]]))
    lo = np.floor(ground[..., :2].min((0, 1))) - 1; hi = np.ceil(ground[..., :2].max((0, 1))) + 1
    w, h = (np.ceil((hi - lo) / CELL).astype(int))
    height = surface(ground, lo, (h, w))
    water = surface(level(triangles([o for o in scene if o.name.startswith("water") and not o.get("ghost")])), lo, (h, w))
    obst = triangles([o for o in scene if o["block"]])
    obst = obst[(obst[..., 2].min(1) < 9)]
    p = sample(obst, CELL * 0.6)
    ix, iy = ((p[:, 0] - lo[0]) / CELL).astype(int), ((p[:, 1] - lo[1]) / CELL).astype(int)
    ok = (ix >= 0) & (iy >= 0) & (ix < w) & (iy < h); p, ix, iy = p[ok], ix[ok], iy[ok]
    g = height[iy, ix]; hit = (p[:, 2] > g + KNEE) & (p[:, 2] < g + HEAD)
    blocked = (height < -50) | (water > height + PUDDLE)
    blocked[iy[hit], ix[hit]] = True
    # a ledge taller than a step is a wall
    for axis in (0, 1):
        for s in (1, -1):
            blocked |= (np.abs(np.roll(height, s, axis) - height) > 0.42) & (np.roll(height, s, axis) < height)
    # nobody leaves the picture: feet stay inside it, with room above for the head
    gx, gy = np.meshgrid(lo[0] + (np.arange(w) + 0.5) * CELL, lo[1] + (np.arange(h) + 0.5) * CELL)
    d = np.stack([gx - place.CENTRE[0], gy - place.CENTRE[1], height - place.CENTRE[2]], -1); across, along = np.abs(d @ np.array(RIGHT)), d @ np.array(UP)
    blocked |= (across > place.SIZE[0] / 2 - 0.7) | (along < 0.4 - place.SIZE[1] / 2) | (along > place.SIZE[1] / 2 - 1.7)
    solid = dilate(blocked, RADIUS / CELL)
    sx, sy = place.ANCHORS["spawn"][:2]; seed = (int((sy - lo[1]) / CELL), int((sx - lo[0]) / CELL))
    free = ~solid; seen = np.zeros_like(free); front = np.zeros_like(free); front[seed] = free[seed]
    np.savez_compressed(os.path.join(out, "walk.npz"), height=height, walk=free, blocked=blocked, origin=lo, cell=CELL)
    assert free[seed], f"spawn {sx},{sy} is not on walkable ground: height {height[seed]:.2f}, blocked {blocked[seed]}"
    while front.any():
        seen |= front; grow = np.zeros_like(front)
        for axis in (0, 1):
            for s in (1, -1):
                step = np.roll(front, s, axis) & (np.abs(np.roll(height, s, axis) - height) < 0.42); grow |= step
        front = grow & free & ~seen
    np.savez_compressed(os.path.join(out, "walk.npz"), height=height, walk=seen, blocked=blocked, origin=lo, cell=CELL)
    lost = []
    for name, a in place.ANCHORS.items():
        cy, cx = int((a[1] - lo[1]) / CELL), int((a[0] - lo[0]) / CELL); r = int((a[3] if len(a) > 3 else 1.2) / CELL)
        if not seen[max(0, cy - r):cy + r + 1, max(0, cx - r):cx + r + 1].any():
            lost.append(name)
    print(f"WALK {w}x{h} cells, {seen.sum() * CELL * CELL:.0f} m2 reachable, unreachable anchors: {lost or 'none'}")
    return lo, lost


def main():
    ap = argparse.ArgumentParser(); ap.add_argument("place"); ap.add_argument("out"); ap.add_argument("--scale", type=float, default=128 / 3)
    ap.add_argument("--only", default="beauty,data,walk"); ap.add_argument("--samples", type=int, default=48); ap.add_argument("--moods")
    a = ap.parse_args(sys.argv[sys.argv.index("--") + 1:]); os.makedirs(a.out, exist_ok=True); steps = a.only.split(",")
    bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.preferences.addon_enable(module="cycles")
    spec = importlib.util.spec_from_file_location(a.place, os.path.join(HERE, "places", a.place + ".py")); place = importlib.util.module_from_spec(spec); spec.loader.exec_module(place)
    place.build(); moods = {**MOODS, **getattr(place, "LIGHTS", {})}; wanted = a.moods.split(",") if a.moods else place.MOODS
    names = {}
    for i, o in enumerate(o for o in bpy.context.scene.objects if o.type == "MESH"):
        o.pass_index = i + 1; names[i + 1] = [o.name, bool(o["walk"]), bool(o["block"])]
    for o in bpy.context.scene.objects:
        o.hide_render = bool(o.get("ghost"))
    camera(place.SIZE, place.CENTRE, a.scale)
    if "walk" in steps:
        walk_grid(a.out, place)
    if "beauty" in steps:
        for mood in wanted: beauty(a.out, moods, mood, a.samples)
    if "data" in steps:
        data_passes(a.out)
    json.dump({"size": place.SIZE, "centre": place.CENTRE, "scale": a.scale, "elevation": ELEV, "anchors": {**place.ANCHORS, **getattr(place, "MOVED", {})},
               "lamps": sys.modules["kit"].LAMPS, "keys": {m: moods[m][0][0] for m in place.MOODS}, "objects": names}, open(os.path.join(a.out, "place.json"), "w"), indent=1)
    print("PLACE", a.place, len(names), "objects", sum(len(o.data.polygons) for o in bpy.context.scene.objects if o.type == "MESH"), "faces")


main()
