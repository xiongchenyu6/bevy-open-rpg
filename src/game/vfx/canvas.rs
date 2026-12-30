//! The brush: turns strokes and marks into one mesh a frame.
//!
//! Everything is placed in *stage space*, in pixels (155 to a metre): x to the right, y up from the
//! ground, z over the ground towards the viewer. The camera looks down at 36 degrees, so a circle on the
//! ground comes out as the right ellipse and what is behind someone is hidden by them.

use std::{f32::consts::TAU, ops::Range};

use bevy::prelude::*;

/// Sine and cosine of the angle the camera looks down at.
const SIN: f32 = 0.587_785;
pub const COS: f32 = 0.809_017;

/// One pixel nearer to the viewer without moving on screen.
pub const NEARER: Vec3 = Vec3::new(0.0, SIN, COS);
/// One pixel up from the ground.
pub const UP: Vec3 = Vec3::Y;
/// One pixel up the screen without coming nearer: with [`Vec3::X`] the plane of the picture.
pub const SKY: Vec3 = Vec3::new(0.0, COS, -SIN);

/// Screen position and nearness of a stage point.
pub fn seen(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.y * COS - p.z * SIN, p.y * SIN + p.z * COS)
}

/// The stage point that is drawn at a screen position with a nearness: the inverse of [`seen`].
pub fn on_stage(q: Vec3) -> Vec3 {
    Vec3::new(q.x, q.y * COS + q.z * SIN, q.z * COS - q.y * SIN)
}

/// Stage point on the ground that is drawn at `at`.
pub fn on_ground(at: Vec2) -> Vec3 {
    Vec3::new(at.x, 0.0, -at.y / SIN)
}

// ---------------------------------------------------------------------------
// Time and chance
// ---------------------------------------------------------------------------

/// How far `t` is on the way from `a` to `b`, 0..1.
pub fn way(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

/// Starts fast and settles.
pub fn settle(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

/// Starts slowly and rushes in.
pub fn rush(x: f32) -> f32 {
    x.clamp(0.0, 1.0).powi(3)
}

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// 1 at the instant 0, gone after `time`; nothing before.
pub fn pulse(t: f32, time: f32) -> f32 {
    if t < 0.0 {
        0.0
    } else {
        (1.0 - t / time).max(0.0).powi(2)
    }
}

/// A fixed random number 0..1 for each `n`.
pub fn dice(n: f32) -> f32 {
    ((n * 12.9898 + 4.1414).sin() * 43_758.547).rem_euclid(1.0)
}

/// The same between -1 and 1.
pub fn throw(n: f32) -> f32 {
    dice(n) * 2.0 - 1.0
}

// ---------------------------------------------------------------------------
// Paint
// ---------------------------------------------------------------------------

/// What a mark is painted with. Colours are 0xRRGGBB.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    /// Rims, gaps and folds.
    pub ink: u32,
    pub body: u32,
    pub light: u32,
    pub alpha: f32,
    /// How much the light parts shine instead of covering, 0..1.
    pub shine: f32,
    /// Bristle gaps of a stroke; strength of the ink line of a mark.
    pub dry: f32,
    /// Share worn away at the head of a stroke, or of a whole mark.
    pub worn: f32,
    /// Share worn away at the start of a stroke.
    pub tail: f32,
    /// Which side of a stroke is light, -1..1; how soft the rim of a mark is, 0..1.
    pub lean: f32,
    pub seed: f32,
    /// Pixels the bristles have slid along the stroke.
    pub flow: f32,
}

impl Paint {
    pub const fn new(ink: u32, body: u32, light: u32) -> Self {
        Self {
            ink,
            body,
            light,
            alpha: 1.0,
            shine: 0.0,
            dry: 0.4,
            worn: 0.0,
            tail: 0.0,
            lean: 0.0,
            seed: 0.0,
            flow: 0.0,
        }
    }

    pub fn alpha(mut self, by: f32) -> Self {
        self.alpha *= by.clamp(0.0, 1.0);
        self
    }

    pub fn shine(mut self, shine: f32) -> Self {
        self.shine = shine.clamp(0.0, 1.0);
        self
    }

    pub const fn dry(mut self, dry: f32) -> Self {
        self.dry = dry.clamp(0.0, 1.0);
        self
    }

    /// Worn away evenly.
    pub fn worn(self, worn: f32) -> Self {
        self.fading(worn, worn)
    }

    /// Worn away by different shares at the start and at the head.
    pub fn fading(mut self, tail: f32, head: f32) -> Self {
        self.tail = tail.clamp(0.0, 1.0);
        self.worn = head.clamp(0.0, 1.0);
        self
    }

    pub fn lean(mut self, lean: f32) -> Self {
        self.lean = lean.clamp(-0.95, 0.95);
        self
    }

    pub fn seed(mut self, seed: f32) -> Self {
        self.seed = seed;
        self
    }

    pub fn flow(mut self, flow: f32) -> Self {
        self.flow = flow;
        self
    }
}

/// Width along a stroke, 0..1 from its start to its head.
pub type Shape = fn(f32) -> f32;

/// Thin start, belly near the head, quick lift.
pub fn sweep(u: f32) -> f32 {
    (u * 1.02).powf(0.8) * (1.0 - u.powi(7)).max(0.0).sqrt()
}

/// Pointed at both ends, thickest in the middle.
pub fn needle(u: f32) -> f32 {
    (u * std::f32::consts::PI).sin().max(0.0).powf(0.8)
}

/// The cut of a sword: drawn out at both ends, fullest just past the middle.
pub fn blade(u: f32) -> f32 {
    3.236 * u.powf(0.9) * (1.0 - u).max(0.0).powf(0.8)
}

/// Pressed down at the start, drawn out to a point: thorns, drips.
pub fn thorn(u: f32) -> f32 {
    (1.0 - u).powf(0.75) * (u * 14.0).min(1.0)
}

/// The same width all along, with rounded ends.
pub fn even(u: f32) -> f32 {
    ((u * 16.0).min(1.0) * ((1.0 - u) * 16.0).min(1.0)).sqrt()
}

/// A circle drawn in one breath: wet, heavy start and a long dry end.
pub fn enso(u: f32) -> f32 {
    (u * 12.0).min(1.0) * (1.0 - 0.62 * u) * ((1.0 - u) * 9.0).min(1.0).powf(0.6)
}

/// Cells of marks.webp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Splat(u8),
    Moon,
    Puff(u8),
    /// A cluster of leaves.
    Dabs,
    Sword,
    Petal,
    Leaf,
    /// A wailing ghost that looks along its x axis, hair and shroud streaming behind.
    Soul,
    Whale,
    Cracks,
    Burst,
    Lantern,
    Dragon,
    Peak,
}

impl Mark {
    const COLUMNS: u8 = 5;
    const ROWS: u8 = 4;

    /// Texture positions of the corners, counterclockwise from the lower left.
    fn cell(self) -> [Vec2; 4] {
        let i = match self {
            Self::Splat(n) => n % 4,
            Self::Moon => 4,
            Self::Puff(n) => 5 + n % 4,
            Self::Dabs => 9,
            Self::Sword => 10,
            Self::Petal => 11,
            Self::Leaf => 12,
            Self::Soul => 13,
            Self::Whale => 14,
            Self::Cracks => 15,
            Self::Burst => 16,
            Self::Lantern => 17,
            Self::Dragon => 18,
            Self::Peak => 19,
        };
        let at = Vec2::new((i % Self::COLUMNS) as f32, (i / Self::COLUMNS) as f32);
        let all = Vec2::new(Self::COLUMNS as f32, Self::ROWS as f32);
        // the outermost pixels stay outside, so that a small mark does not show its neighbour
        let (a, b) = ((at + 0.008) / all, (at + 0.992) / all);
        [
            Vec2::new(a.x, b.y),
            Vec2::new(b.x, b.y),
            Vec2::new(b.x, a.y),
            Vec2::new(a.x, a.y),
        ]
    }
}

// ---------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------

/// Points of a quadratic curve.
pub fn curve(a: Vec3, b: Vec3, c: Vec3, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            a.lerp(b, t).lerp(b.lerp(c, t), t)
        })
        .collect()
}

/// Between the second and the third of four posts, on a smooth curve through all of them.
pub fn between(p: [Vec3; 4], k: f32) -> Vec3 {
    let (a, b) = ((p[2] - p[0]) * 0.5, (p[3] - p[1]) * 0.5);
    let (k2, k3) = (k * k, k * k * k);
    p[1] * (2.0 * k3 - 3.0 * k2 + 1.0)
        + a * (k3 - 2.0 * k2 + k)
        + p[2] * (3.0 * k2 - 2.0 * k3)
        + b * (k3 - k2)
}

/// The point at `u` (0..1) of a smooth curve that passes `posts` at even intervals.
pub fn through(posts: &[Vec3], u: f32) -> Vec3 {
    let last = posts.len() - 1;
    let x = u.clamp(0.0, 1.0) * last as f32;
    let i = (x as usize).min(last - 1);
    let near = [i.saturating_sub(1), i, i + 1, (i + 2).min(last)];
    between(near.map(|i| posts[i]), x - i as f32)
}

/// Points of the curve `f` between `from` and `to`.
pub fn trace(from: f32, to: f32, n: usize, f: impl Fn(f32) -> Vec3) -> Vec<Vec3> {
    (0..=n)
        .map(|i| f(from + (to - from) * i as f32 / n as f32))
        .collect()
}

/// A lightning path: straight on the whole, broken at every scale.
pub fn jagged(a: Vec3, b: Vec3, wild: f32, seed: f32) -> Vec<Vec3> {
    let mut path = vec![a, b];
    let mut swing = wild;
    let mut n = seed * 17.3;
    for _ in 0..4 {
        let mut next = Vec::with_capacity(path.len() * 2);
        for pair in path.windows(2) {
            n += 1.0;
            let mid = pair[0].lerp(pair[1], 0.5 + 0.16 * throw(n + 0.5));
            next.push(pair[0]);
            next.push(mid + Vec3::new(throw(n), throw(n + 0.25), 0.4 * throw(n + 0.7)) * swing);
        }
        next.push(b);
        path = next;
        swing *= 0.52;
    }
    path
}

// ---------------------------------------------------------------------------
// Canvas
// ---------------------------------------------------------------------------

const STROKE: f32 = 0.0;
const MARK: f32 = 1.0;
const WASH: f32 = 2.0;
const FACET: f32 = 3.0;
const FLAME: f32 = 4.0;

/// Light an effect throws on the ground and on people.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub at: Vec3,
    pub colour: u32,
    pub strength: f32,
    /// Pixels until it has faded out.
    pub reach: f32,
}

#[derive(Resource, Default)]
pub struct Canvas {
    pub position: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 4]>,
    pub ink: Vec<[u8; 4]>,
    pub body: Vec<[u8; 4]>,
    pub light: Vec<[u8; 4]>,
    pub how: Vec<[f32; 4]>,
    index: Vec<u32>,
    pieces: Vec<(f32, Range<usize>)>,
    level: f32,
    /// Share of all colour and light that is gone.
    faded: f32,
    pub lights: Vec<Light>,
}

fn bytes(colour: u32, a: f32) -> [u8; 4] {
    let [_, r, g, b] = colour.to_be_bytes();
    [r, g, b, (a.clamp(0.0, 1.0) * 255.0) as u8]
}

/// One cross-section of a band.
#[derive(Clone, Copy)]
struct Rib {
    a: Vec3,
    b: Vec3,
    u: f32,
    along: f32,
    half: f32,
}

impl Canvas {
    pub fn clear(&mut self) {
        self.position.clear();
        self.uv.clear();
        self.ink.clear();
        self.body.clear();
        self.light.clear();
        self.how.clear();
        self.index.clear();
        self.pieces.clear();
        self.lights.clear();
        self.level = 0.0;
        self.faded = 0.0;
    }

    /// Whatever is painted from now on has lost this share of its colour and light, 0..1.
    pub fn fade(&mut self, share: f32) {
        self.faded = share.clamp(0.0, 1.0);
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    /// Turns what `paint` paints from left to right: `x` comes to stand at `across - x`.
    pub fn mirrored(&mut self, across: f32, paint: impl FnOnce(&mut Self)) {
        let (points, lights) = (self.position.len(), self.lights.len());
        paint(self);
        for point in &mut self.position[points..] {
            point[0] = across - point[0];
        }
        for light in &mut self.lights[lights..] {
            light.at.x = across - light.at.x;
        }
    }

    /// What follows is laid over marks of a lower level and under those of a higher one.
    pub fn level(&mut self, level: f32) {
        self.level = level;
    }

    /// Triangles from the lowest level up.
    pub fn triangles(&mut self) -> Vec<u32> {
        self.pieces.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut out = Vec::with_capacity(self.index.len());
        for (_, range) in &self.pieces {
            out.extend_from_slice(&self.index[range.clone()]);
        }
        out
    }

    fn point(&mut self, at: Vec3, uv: [f32; 4], kind: f32, paint: &Paint, worn: f32) -> u32 {
        let n = self.position.len() as u32;
        self.position.push(at.to_array());
        self.uv.push(uv);
        self.ink
            .push(bytes(paint.ink, paint.alpha * (1.0 - self.faded)));
        self.body.push(bytes(paint.body, paint.shine));
        self.light.push(bytes(paint.light, paint.dry));
        self.how.push([kind, paint.seed, worn, paint.lean]);
        n
    }

    fn piece(&mut self, from: usize) {
        let to = self.index.len();
        match self.pieces.last_mut() {
            Some((level, range)) if *level == self.level && range.end == from => range.end = to,
            _ => self.pieces.push((self.level, from..to)),
        }
    }

    fn ribs(&mut self, ribs: &[Rib], paint: &Paint) {
        if ribs.len() < 2 || paint.alpha <= 0.004 || paint.worn.min(paint.tail) >= 1.0 {
            return;
        }
        let from = self.index.len();
        let mut last = None;
        for rib in ribs {
            let worn = paint.tail + (paint.worn - paint.tail) * rib.u;
            let s = rib.along - paint.flow;
            let half = rib.half.max(0.01);
            let a = self.point(rib.a, [rib.u, -half, s, half], STROKE, paint, worn);
            let b = self.point(rib.b, [rib.u, half, s, half], STROKE, paint, worn);
            if let Some((c, d)) = last {
                self.index.extend_from_slice(&[c, d, a, a, d, b]);
            }
            last = Some((a, b));
        }
        self.piece(from);
    }

    /// A stroke of the brush along `path`, `width` pixels at its widest, always facing the viewer.
    pub fn stroke(&mut self, path: &[Vec3], width: f32, shape: Shape, paint: Paint) {
        if path.len() < 2 {
            return;
        }
        // a path of few points still gets the whole curve of its width
        let parts = (8 / (path.len() - 1)).max(1);
        let mut q = Vec::with_capacity((path.len() - 1) * parts + 1);
        for pair in path.windows(2) {
            let (a, b) = (seen(pair[0]), seen(pair[1]));
            q.extend((0..parts).map(|i| a.lerp(b, i as f32 / parts as f32)));
        }
        let end = seen(path[path.len() - 1]);
        if width > 24.0 {
            // the round ends of a wide brush need points close together
            let (start, next, last) = (q[0], q[1.min(q.len() - 1)], q[q.len() - 1]);
            q.extend([0.5, 0.75, 0.9, 0.97].map(|k| last.lerp(end, k)));
            q.splice(1..1, [0.03, 0.1, 0.25, 0.5].map(|k| start.lerp(next, k)));
        }
        q.push(end);
        let n = q.len();
        let mut run = 0.0;
        let mut lengths = Vec::with_capacity(n);
        for i in 0..n {
            if i > 0 {
                run += q[i].truncate().distance(q[i - 1].truncate());
            }
            lengths.push(run);
        }
        if run < 0.5 {
            return;
        }
        // a brush that has just touched the paper has not spread yet
        let width = width.min(run * 0.6);
        let ribs: Vec<Rib> = (0..n)
            .map(|i| {
                let ahead = (q[(i + 1).min(n - 1)] - q[i])
                    .truncate()
                    .normalize_or_zero();
                let behind = (q[i] - q[i.saturating_sub(1)])
                    .truncate()
                    .normalize_or_zero();
                let dir =
                    (ahead + behind).normalize_or(if ahead == Vec2::ZERO { behind } else { ahead });
                let u = lengths[i] / run;
                let half = width * 0.5 * shape(u.clamp(0.0, 1.0)).max(0.0);
                let side = (dir.perp() * half).extend(0.0);
                Rib {
                    a: q[i] - side,
                    b: q[i] + side,
                    u,
                    along: lengths[i],
                    half,
                }
            })
            .collect();
        self.ribs(&ribs, &paint);
    }

    /// Paint pulled between two edges of equally many points: what a blade has swept, a wall of water.
    pub fn band(&mut self, inner: &[Vec3], outer: &[Vec3], paint: Paint) {
        let n = inner.len().min(outer.len());
        let mut along = 0.0;
        let mut before = Vec3::ZERO;
        let ribs: Vec<Rib> = (0..n)
            .map(|i| {
                let (a, b) = (seen(inner[i]), seen(outer[i]));
                let mid = (a + b) * 0.5;
                if i > 0 {
                    along += mid.truncate().distance(before.truncate());
                }
                before = mid;
                Rib {
                    a,
                    b,
                    u: i as f32 / (n - 1).max(1) as f32,
                    along,
                    half: a.truncate().distance(b.truncate()) * 0.5,
                }
            })
            .collect();
        self.ribs(&ribs, &paint);
    }

    /// Part of a circle on the ground, from angle `from` over `sweep` radians.
    #[allow(clippy::too_many_arguments)]
    pub fn ring(
        &mut self,
        middle: Vec3,
        radius: f32,
        width: f32,
        from: f32,
        sweep: f32,
        shape: Shape,
        paint: Paint,
    ) {
        let n = ((sweep.abs() / TAU * 56.0) as usize).max(4);
        let edge = |i: usize, side: f32| {
            let u = i as f32 / n as f32;
            let r = radius + side * width * 0.5 * shape(u).max(0.0);
            middle + around(from + sweep * u) * r.max(0.0)
        };
        let inner: Vec<Vec3> = (0..=n).map(|i| edge(i, -1.0)).collect();
        let outer: Vec<Vec3> = (0..=n).map(|i| edge(i, 1.0)).collect();
        self.band(&inner, &outer, paint);
    }

    fn quad(&mut self, corners: [Vec3; 4], uv: [Vec2; 4], kind: f32, paint: &Paint) {
        if paint.alpha <= 0.004 || kind == MARK && paint.worn >= 0.96 {
            return;
        }
        let from = self.index.len();
        let n: Vec<u32> = (0..4)
            .map(|i| {
                self.point(
                    corners[i],
                    [uv[i].x, uv[i].y, 0.0, 1.0],
                    kind,
                    paint,
                    paint.worn,
                )
            })
            .collect();
        self.index
            .extend_from_slice(&[n[0], n[1], n[2], n[0], n[2], n[3]]);
        self.piece(from);
    }

    /// A mark facing the viewer. `size` is its full width and height, negative to mirror it.
    pub fn mark(&mut self, mark: Mark, middle: Vec3, size: Vec2, angle: f32, paint: Paint) {
        let paint = match mark {
            // clouds have no hard rim
            Mark::Puff(_) => paint.lean(0.5),
            _ => paint,
        };
        let at = seen(middle);
        let (x, y) = (
            Vec2::from_angle(angle) * size.x * 0.5,
            Vec2::from_angle(angle).perp() * size.y * 0.5,
        );
        let corners = [-x - y, x - y, x + y, -x + y].map(|c| at + c.extend(0.0));
        self.quad(corners, mark.cell(), MARK, &paint);
    }

    /// A mark lying on the ground.
    pub fn decal(&mut self, mark: Mark, middle: Vec3, size: f32, angle: f32, paint: Paint) {
        let (x, z) = (
            around(angle) * size * 0.5,
            around(angle + TAU / 4.0) * size * 0.5,
        );
        let corners = [-x - z, x - z, x + z, -x + z].map(|c| seen(middle + c));
        self.quad(corners, mark.cell(), MARK, &paint);
    }

    /// A mark that points along `towards`, `length` long in space and `width` across.
    pub fn arrow(
        &mut self,
        mark: Mark,
        middle: Vec3,
        towards: Vec3,
        length: f32,
        width: f32,
        paint: Paint,
    ) {
        let half = seen(towards.normalize_or_zero() * length * 0.5);
        let at = seen(middle);
        let side = (half.truncate().normalize_or(Vec2::X).perp() * width * 0.5).extend(0.0);
        let corners = [-half - side, half - side, half + side, -half + side].map(|c| at + c);
        self.quad(corners, mark.cell(), MARK, &paint);
    }

    /// A soft patch of colour facing the viewer.
    pub fn wash(&mut self, middle: Vec3, size: Vec2, paint: Paint) {
        let at = seen(middle);
        let (x, y) = (Vec3::X * size.x * 0.5, Vec3::Y * size.y * 0.5);
        let corners = [-x - y, x - y, x + y, -x + y].map(|c| at + c);
        self.quad(corners, SQUARE, WASH, &paint);
    }

    /// A soft patch of colour on the ground.
    pub fn stain(&mut self, middle: Vec3, radius: f32, paint: Paint) {
        let (x, z) = (Vec3::X * radius, Vec3::NEG_Z * radius);
        let corners = [-x - z, x - z, x + z, -x + z].map(|c| seen(middle + c));
        self.quad(corners, SQUARE, WASH, &paint);
    }

    /// What hangs in the air darkens the ground below it, the more the lower it hangs. `size` is its width.
    pub fn shadow(&mut self, of: Vec3, size: f32, alpha: f32) {
        let near = 1.0 - (of.y / 500.0).clamp(0.0, 1.0);
        let level = std::mem::replace(&mut self.level, -1.2);
        // the light comes from the upper left
        self.stain(
            of.with_y(0.0) + Vec3::X * size * 0.22,
            size * (1.6 - 0.5 * near),
            Paint::new(0x10131c, 0x10131c, 0x10131c).alpha(alpha * near),
        );
        self.level = level;
    }

    /// Lays a colour over the whole painting, behind everyone.
    pub fn dusk(&mut self, colour: u32, alpha: f32) {
        let level = std::mem::replace(&mut self.level, -100.0);
        let far = -NEARER * 4000.0;
        let paint = Paint::new(colour, colour, colour).alpha(alpha);
        let (x, y) = (Vec3::X * 2200.0, Vec3::Y * 1400.0);
        let corners = [-x - y, x - y, x + y, -x + y].map(|c| seen(far) + c);
        self.quad(corners, [Vec2::ZERO; 4], WASH, &paint);
        self.level = level;
    }

    /// A pointed crystal or slab standing at `foot`: two lit sides, ink along the rim.
    pub fn spike(&mut self, foot: Vec3, tip: Vec3, width: f32, paint: Paint) {
        let (f, t) = (seen(foot), seen(tip));
        let axis = (t - f).truncate();
        if axis.length() < 2.0 || paint.alpha <= 0.004 {
            return;
        }
        let side = (axis.normalize().perp() * width * 0.5).extend(0.0);
        let r = |k: f32| 0.75 + 0.5 * dice(paint.seed + k);
        let up = |k: f32| f + (t - f) * k;
        let ridge = side * (0.35 * throw(paint.seed + 0.9));
        // left foot, left shoulder, tip, right shoulder, right foot; the ridge runs between
        let left = [
            up(0.0) + side * 0.72 * r(0.1),
            up(0.55 + 0.2 * throw(paint.seed)) + side * r(0.2),
        ];
        let right = [
            up(0.03) - side * 0.72 * r(0.3),
            up(0.5 + 0.2 * throw(paint.seed + 0.4)) - side * r(0.4),
        ];
        let mid = [up(-0.04) + ridge * 0.6, up(0.80) + ridge];
        let from = self.index.len();
        let lit = 0.12 * throw(paint.seed + 0.6);
        let bright = [0.86 + lit, 0.98, 0.34 + lit, 0.52];
        // the last corner of each triangle lies on the ridge, away from the rim
        for (tone, [a, b, c]) in [
            (bright[0], [left[0], left[1], mid[0]]),
            (bright[0], [mid[1], mid[0], left[1]]),
            (bright[1], [left[1], t, mid[1]]),
            (bright[2], [right[1], right[0], mid[0]]),
            (bright[2], [mid[0], mid[1], right[1]]),
            (bright[3], [t, right[1], mid[1]]),
        ] {
            let inside = width * 0.4;
            let on_ridge = |p: Vec3| p == mid[0] || p == mid[1];
            for p in [a, b, c] {
                let rim = if on_ridge(p) { inside } else { 0.0 };
                let low = 0.24 * (1.0 - ((p - f).truncate().dot(axis) / axis.length_squared()));
                let along = (p - f).truncate().dot(axis) / axis.length();
                let across = (p - f).truncate().dot(axis.perp()) / axis.length();
                let n = self.point(
                    p,
                    [rim, tone - low, along, across],
                    FACET,
                    &paint,
                    paint.worn,
                );
                self.index.push(n);
            }
        }
        self.piece(from);
    }

    /// A tooth of broken rock standing at `foot`: three rough faces side by side, a slanting top, ink where
    /// they meet.
    pub fn crag(&mut self, foot: Vec3, tip: Vec3, width: f32, paint: Paint) {
        let (f, t) = (seen(foot), seen(tip));
        let axis = (t - f).truncate();
        let long = axis.length();
        if long < 4.0 || paint.alpha <= 0.004 || paint.worn >= 1.0 {
            return;
        }
        let up = axis / long;
        let r = |k: f32| throw(paint.seed + k);
        let at = |x: f32, y: f32| f + (t - f) * y - (up.perp() * width * 0.5 * x).extend(0.0);
        // the edges between the faces, from left to right
        let feet = [
            at(-1.0, 0.0),
            at(-0.40 + 0.16 * r(0.1), -0.05),
            at(0.34 + 0.16 * r(0.2), -0.05),
            at(1.0, 0.0),
        ];
        let tops = [
            at(-0.66 + 0.16 * r(0.3), 0.62 + 0.20 * r(0.4)),
            at(-0.24 + 0.14 * r(0.5), 0.92 + 0.08 * r(0.6)),
            at(0.24 + 0.14 * r(0.7), 0.82 + 0.12 * r(0.8)),
            at(0.64 + 0.16 * r(0.9), 0.44 + 0.20 * r(1.1)),
        ];
        let from = self.index.len();
        const RIM: f32 = 0.0;
        const FOLD: f32 = 1.3;
        for (i, tone) in [0.80, 0.54, 0.24].into_iter().enumerate() {
            let line = |outer: bool| if outer { RIM } else { FOLD };
            self.face(
                &[feet[i], feet[i + 1], tops[i + 1], tops[i]],
                &[9.0, line(i == 2), FOLD, line(i == 0)],
                tone + 0.08 * r(1.3 + i as f32),
                f,
                axis,
                &paint,
            );
        }
        // what is seen of the top
        let back = [
            tops[1] + (t - f) * 0.07 - (up.perp() * width * 0.07).extend(0.0),
            tops[2] + (t - f) * 0.09 - (up.perp() * width * 0.09).extend(0.0),
        ];
        self.face(
            &[tops[0], tops[1], tops[2], tops[3], back[1], back[0]],
            &[FOLD, FOLD, FOLD, RIM, RIM, RIM],
            1.0,
            f,
            axis,
            &paint,
        );
        self.piece(from);
    }

    /// One face of a stone, brushed along `axis`. `lines` tells for each edge how far it is from an ink line.
    fn face(
        &mut self,
        edge: &[Vec3],
        lines: &[f32],
        tone: f32,
        foot: Vec3,
        axis: Vec2,
        paint: &Paint,
    ) {
        let middle = edge.iter().sum::<Vec3>() / edge.len() as f32;
        let far = |p: Vec3| (p - foot).truncate();
        let long = axis.length();
        for (i, line) in lines.iter().enumerate() {
            let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
            let side = (b - a).truncate();
            let inside = side
                .perp()
                .normalize_or_zero()
                .dot((middle - a).truncate())
                .abs();
            for (p, rim) in [(a, *line), (b, *line), (middle, line + inside)] {
                let along = far(p).dot(axis) / long;
                let shade = tone - 0.26 * (1.0 - along / long).clamp(0.0, 1.0);
                let across = far(p).dot(axis.perp()) / long;
                let n = self.point(p, [rim, shade, along, across], FACET, paint, paint.worn);
                self.index.push(n);
            }
        }
    }

    /// A broken piece of stone or ice, `size` pixels across, turned by `turn`; light comes from the upper left.
    pub fn chip(&mut self, middle: Vec3, size: f32, turn: f32, paint: Paint) {
        const SIDES: usize = 6;
        if size < 1.0 || paint.alpha <= 0.004 || paint.worn >= 1.0 {
            return;
        }
        let at = seen(middle);
        let corner = |i: usize| {
            let n = paint.seed + (i % SIDES) as f32 * 0.37;
            let a = turn + TAU * ((i % SIDES) as f32 + 0.62 * throw(n)) / SIDES as f32;
            Vec2::from_angle(a) * size * 0.5 * (0.62 + 0.42 * dice(n + 0.5))
        };
        let top = Vec2::from_angle(turn + 4.0 * paint.seed) * size * 0.14;
        let from = self.index.len();
        for i in 0..SIDES {
            let (a, b) = (corner(i), corner(i + 1));
            let faces = (a + b).normalize_or(Vec2::Y).dot(Vec2::new(-0.55, 0.83));
            let tone = 0.52 + 0.40 * faces + 0.10 * throw(paint.seed + i as f32);
            // every face is hatched in a direction of its own, which turns with the stone
            let grain = Vec2::from_angle(-turn - 1.9 * i as f32 - paint.seed);
            for (p, rim) in [(a, 0.0), (b, 0.0), (top, size * 0.34)] {
                let on = grain.rotate(p);
                let n = self.point(
                    at + p.extend(0.0),
                    [rim, tone, on.x, on.y],
                    FACET,
                    &paint,
                    paint.worn,
                );
                self.index.push(n);
            }
        }
        self.piece(from);
    }

    pub fn shine(&mut self, at: Vec3, colour: u32, strength: f32, reach: f32) {
        let strength = strength * (1.0 - self.faded);
        if strength > 0.02 {
            self.lights.push(Light {
                at,
                colour,
                strength,
                reach,
            });
        }
    }

    // -----------------------------------------------------------------------
    // Things made of several marks
    // -----------------------------------------------------------------------

    /// Short tapered flicks thrown from a point; they fall, and end where they land.
    pub fn flicks(&mut self, from: Vec3, t: f32, throw_: Throw, paint: Paint) {
        if t < 0.0 {
            return;
        }
        for i in 0..throw_.count {
            let n = throw_.seed + i as f32 * 1.37;
            let life = throw_.life * (0.55 + 0.45 * dice(n + 0.1));
            if t >= life {
                continue;
            }
            let dir = throw_.spread(n);
            let speed = throw_.speed * (0.35 + 0.65 * dice(n + 0.2));
            let at = |t: f32| {
                // slowed by the air, pulled by the ground
                let run = (1.0 - (-3.2 * t).exp()) / 3.2;
                let p = from + dir * speed * run - UP * 0.5 * throw_.weight * t * t;
                Vec3::new(p.x, p.y.max(2.0), p.z)
            };
            let back = 0.030 + 0.022 * dice(n + 0.3);
            let head = at(t + 0.012);
            let tail = at((t - back).max(-0.006));
            let fade = 1.0 - way(t, life * 0.55, life);
            self.stroke(
                &[tail, tail.lerp(head, 0.5), head],
                throw_.size * (0.6 + 0.8 * dice(n + 0.4)) * (0.35 + 0.65 * fade),
                sweep,
                paint.seed(n).worn(0.0).dry(0.1),
            );
        }
    }

    /// Dust knocked up in a circle: a dry brush scuffs outwards over the ground, soft clouds roll after it.
    pub fn dust(
        &mut self,
        middle: Vec3,
        t: f32,
        life: f32,
        radius: f32,
        count: usize,
        paint: Paint,
    ) {
        if !(0.0..life).contains(&t) {
            return;
        }
        let u = t / life;
        let k = way(t, -0.02, life * 0.5);
        for i in 0..count {
            let n = paint.seed + i as f32 * 3.7;
            let out = around(TAU * (i as f32 + 0.8 * throw(n)) / count as f32);
            let near = radius * (0.30 + 0.75 * settle(k) * (0.6 + 0.5 * dice(n + 0.1)));
            let long = radius * (0.70 + 0.6 * dice(n + 0.3)) * (1.0 - 0.25 * k);
            self.stroke(
                &[
                    middle + out * near,
                    middle + out * (near + long * 0.5) + UP * 6.0 * dice(n),
                    middle + out * (near + long),
                ],
                radius * (0.05 + 0.08 * dice(n + 0.5)),
                blade,
                paint
                    .dry(0.9)
                    .seed(n)
                    .alpha(0.8)
                    .fading(0.40 + 0.60 * k, 0.15 + 0.85 * k),
            );
        }
        let clouds = (count / 2).max(2);
        for i in 0..clouds {
            let n = paint.seed + i as f32 * 2.13;
            let a = (i as f32 + 0.6 * throw(n)) / clouds as f32 * TAU + 0.4;
            let r = radius * (0.30 + 0.62 * settle(u * 1.1)) * (0.75 + 0.4 * dice(n + 0.2));
            let size = radius * (0.40 + 0.62 * settle(u)) * (0.7 + 0.5 * dice(n + 0.4));
            let flip = if dice(n + 0.8) > 0.5 { -1.0 } else { 1.0 };
            self.mark(
                Mark::Puff(i as u8),
                middle + around(a) * r + UP * (size * 0.22 + 20.0 * u * dice(n + 0.6)),
                Vec2::new(size * 1.75 * flip, size * 0.86),
                0.22 * throw(n + 0.9),
                paint.alpha(0.62).worn(0.05 + 0.95 * u.powf(0.7)),
            );
        }
    }

    /// A tongue of fire standing on the ground. `life` 0..1 from kindling to going out: it shoots up and sinks back.
    #[allow(clippy::too_many_arguments)]
    pub fn flame(&mut self, foot: Vec3, height: f32, width: f32, t: f32, life: f32, paint: Paint) {
        if !(0.0..1.0).contains(&life) || height < 2.0 {
            return;
        }
        let die = smooth(way(life, 0.35, 1.0));
        let high = height * (0.25 + 0.75 * settle(life * 3.0)) * (1.0 - 0.70 * die);
        let width = width * (1.0 - 0.35 * die);
        // the ground glows where it stands
        let level = std::mem::replace(&mut self.level, -1.6);
        self.stain(
            foot.with_y(0.0),
            width * 0.85,
            Paint::new(paint.ink, paint.body, paint.light).alpha(0.55 * paint.alpha * (1.0 - die)),
        );
        self.level = level;
        let up = UP * high + Vec3::X * high * 0.22 * throw(paint.seed + 0.5);
        let side = Vec3::X * width * 0.5;
        let corners = [-side, side, up + side, up - side].map(|c| seen(foot + c));
        let from = self.index.len();
        let burnt = t * 1.5 + paint.seed;
        let paint = paint.worn(rush(way(life, 0.30, 1.0)) * 0.95);
        let n = [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)];
        let n: Vec<u32> = (0..4)
            .map(|i| {
                let uv = [n[i].0, n[i].1, burnt, high / width.max(1.0)];
                self.point(corners[i], uv, FLAME, &paint, paint.worn)
            })
            .collect();
        self.index
            .extend_from_slice(&[n[0], n[1], n[2], n[0], n[2], n[3]]);
        self.piece(from);
    }

    /// Lightning with its branches: a wide dark stroke, a coloured one, a thin bright one.
    pub fn bolt(&mut self, a: Vec3, b: Vec3, width: f32, wild: f32, seed: f32, paint: Paint) {
        let path = jagged(a, b, wild, seed);
        for i in 0..3 {
            let n = seed + i as f32 * 3.1;
            let k = 3 + (dice(n) * 9.0) as usize;
            let start = path[k];
            let long = a.distance(b) * (0.16 + 0.16 * dice(n + 0.3));
            let dir =
                (b - a).normalize_or_zero() + Vec3::new(throw(n + 0.5), throw(n + 0.6), 0.0) * 0.9;
            let twig = jagged(
                start,
                start + dir.normalize_or_zero() * long,
                wild * 0.35,
                n,
            );
            self.spark(&twig, width * 0.45, thorn, paint);
        }
        self.spark(&path, width, even, paint);
    }

    fn spark(&mut self, path: &[Vec3], width: f32, shape: Shape, paint: Paint) {
        let one = |colour: u32| {
            Paint::new(colour, colour, colour)
                .alpha(paint.alpha)
                .worn(paint.worn)
        };
        self.stroke(
            path,
            width * 2.3,
            shape,
            one(paint.ink).alpha(0.6).dry(0.7).seed(paint.seed),
        );
        self.stroke(
            path,
            width,
            shape,
            one(paint.body).dry(0.1).seed(paint.seed),
        );
        self.stroke(
            path,
            width * 0.42,
            shape,
            one(paint.light).dry(0.0).shine(paint.shine),
        );
    }
}

const SQUARE: [Vec2; 4] = [
    Vec2::new(-1.0, -1.0),
    Vec2::new(1.0, -1.0),
    Vec2::new(1.0, 1.0),
    Vec2::new(-1.0, 1.0),
];

/// Direction over the ground at an angle from the right, turning away from the viewer.
pub fn around(angle: f32) -> Vec3 {
    Vec3::new(angle.cos(), 0.0, -angle.sin())
}

/// Direction in the plane of the picture at an angle from the right, turning up.
pub fn facing(angle: f32) -> Vec3 {
    Vec3::X * angle.cos() + SKY * angle.sin()
}

/// How [`Canvas::flicks`] are thrown.
#[derive(Clone, Copy, Debug)]
pub struct Throw {
    pub count: usize,
    /// Pixels a second at the start.
    pub speed: f32,
    pub towards: Vec3,
    /// 0 all along `towards`, 1 every way.
    pub scatter: f32,
    /// Pull of the ground, pixels per second squared.
    pub weight: f32,
    pub life: f32,
    /// Width of the thickest.
    pub size: f32,
    pub seed: f32,
}

impl Default for Throw {
    fn default() -> Self {
        Self {
            count: 10,
            speed: 900.0,
            towards: Vec3::Y,
            scatter: 0.5,
            weight: 1400.0,
            life: 0.45,
            size: 8.0,
            seed: 0.0,
        }
    }
}

impl Throw {
    fn spread(&self, n: f32) -> Vec3 {
        let any =
            Vec3::new(throw(n + 0.51), throw(n + 0.67), throw(n + 0.83)).normalize_or(Vec3::Y);
        (self.towards.normalize_or_zero() * (1.0 - self.scatter) + any * self.scatter * 1.3)
            .normalize_or(Vec3::Y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_and_screen_convert_both_ways() {
        let p = Vec3::new(30.0, 120.0, -45.0);
        assert!(on_stage(seen(p)).distance(p) < 0.01);
        let q = seen(on_ground(Vec2::new(-400.0, -52.0)));
        assert!((q.truncate() - Vec2::new(-400.0, -52.0)).length() < 0.01);
    }

    #[test]
    fn moving_nearer_keeps_the_place_on_screen() {
        let q = seen(NEARER * 100.0);
        assert!(q.truncate().length() < 0.01 && (q.z - 100.0).abs() < 0.01);
    }

    #[test]
    fn a_ground_ring_is_an_ellipse() {
        let mut c = Canvas::default();
        c.ring(Vec3::ZERO, 100.0, 0.0, 0.0, TAU, even, Paint::new(0, 0, 0));
        let (w, h) = c
            .position
            .iter()
            .fold((0f32, 0f32), |(w, h), p| (w.max(p[0]), h.max(p[1])));
        assert!((h / w - SIN).abs() < 0.01, "{h} / {w}");
    }

    #[test]
    fn a_shadow_lies_below_what_casts_it_and_darkens_as_it_comes_down() {
        let cast = |high: f32| {
            let mut c = Canvas::default();
            c.shadow(Vec3::new(50.0, high, 0.0), 40.0, 0.5);
            let middle = c.position.iter().map(|p| Vec3::from(*p)).sum::<Vec3>() / 4.0;
            (middle.truncate(), c.ink[0][3])
        };
        let ((far, faint), (near, dark)) = (cast(300.0), cast(20.0));
        // on the ground, a little to the right: the light comes from the left
        assert!(far.distance(near) < 0.01 && far.distance(Vec2::new(58.8, 0.0)) < 0.01);
        assert!(dark > 2 * faint, "{dark} {faint}");
    }

    #[test]
    fn a_dying_flame_sinks_into_the_ground() {
        let top = |life: f32| {
            let mut c = Canvas::default();
            c.flame(Vec3::ZERO, 200.0, 40.0, 0.0, life, Paint::new(0, 0, 0));
            c.position.iter().map(|p| p[1]).fold(0.0, f32::max)
        };
        assert!(top(0.4) > 2.0 * top(0.98), "{} {}", top(0.4), top(0.98));
    }

    /// Widest place of what is painted, and how much of its length is at least three quarters as wide.
    fn width(c: &Canvas) -> (f32, f32) {
        let ribs: Vec<f32> = c
            .position
            .chunks(2)
            .map(|p| (p[1][1] - p[0][1]).abs())
            .collect();
        let most = ribs.iter().copied().fold(0.0, f32::max);
        let full = ribs.iter().filter(|w| **w > most * 0.75).count();
        (most, full as f32 / ribs.len() as f32)
    }

    #[test]
    fn a_line_of_three_points_has_its_full_width_all_along() {
        let mut c = Canvas::default();
        let line = [Vec3::ZERO, Vec3::X * 50.0, Vec3::X * 100.0];
        c.stroke(&line, 10.0, even, Paint::new(0, 0, 0));
        let (most, full) = width(&c);
        assert!((most - 10.0).abs() < 0.1 && full > 0.7, "{most} {full}");
    }

    #[test]
    fn what_fades_loses_colour_and_light() {
        let paint = |share: f32| {
            let mut c = Canvas::default();
            c.fade(share);
            c.stain(Vec3::ZERO, 50.0, Paint::new(0, 0, 0));
            c.shine(Vec3::ZERO, 0xffffff, 1.0, 100.0);
            (c.ink[0][3], c.lights[0].strength)
        };
        assert_eq!(paint(0.0), (255, 1.0));
        assert_eq!(paint(0.5), (127, 0.5));
    }

    #[test]
    fn a_wide_brush_ends_round() {
        let mut c = Canvas::default();
        let line: Vec<Vec3> = (0..9).map(|i| Vec3::X * 40.0 * i as f32).collect();
        c.stroke(&line, 80.0, sweep, Paint::new(0, 0, 0));
        let wide: Vec<f32> = c
            .position
            .chunks(2)
            .map(|p| (p[1][1] - p[0][1]).abs())
            .collect();
        let drop = wide.windows(2).map(|w| w[0] - w[1]).fold(0.0, f32::max);
        assert!(drop < 26.0, "it is chopped off by {drop} pixels");
    }

    #[test]
    fn a_stroke_that_has_just_begun_is_no_blot() {
        let mut c = Canvas::default();
        let line = [Vec3::ZERO, Vec3::X * 10.0, Vec3::X * 20.0];
        c.stroke(&line, 90.0, even, Paint::new(0, 0, 0));
        assert!(width(&c).0 <= 12.01);
    }

    #[test]
    fn a_curve_through_posts_passes_all_of_them() {
        let posts = [
            Vec3::ZERO,
            Vec3::new(90.0, 40.0, 0.0),
            Vec3::Y * 120.0,
            Vec3::X * 200.0,
        ];
        for (i, post) in posts.iter().enumerate() {
            assert!(through(&posts, i as f32 / 3.0).distance(*post) < 0.01);
        }
    }

    #[test]
    fn levels_order_the_triangles() {
        let mut c = Canvas::default();
        let paint = Paint::new(0, 0, 0);
        c.level(2.0);
        c.wash(Vec3::ZERO, Vec2::ONE, paint);
        c.level(-1.0);
        c.wash(Vec3::ZERO, Vec2::ONE, paint);
        let first = c.triangles()[0];
        assert_eq!(first, 4, "the lower level comes first");
    }

    #[test]
    fn nothing_painted_is_not_a_number() {
        let mut c = Canvas::default();
        let paint = Paint::new(0, 0, 0);
        c.stroke(&[Vec3::ZERO; 4], 10.0, sweep, paint);
        c.stroke(
            &[Vec3::ZERO, Vec3::Z, Vec3::Z, Vec3::Y],
            10.0,
            needle,
            paint,
        );
        c.bolt(Vec3::ZERO, Vec3::X * 90.0, 8.0, 20.0, 1.0, paint);
        c.spike(Vec3::ZERO, Vec3::Y * 90.0, 20.0, paint);
        c.crag(Vec3::ZERO, Vec3::Y * 90.0, 20.0, paint);
        c.crag(Vec3::ZERO, Vec3::ZERO, 20.0, paint);
        c.chip(Vec3::ZERO, 20.0, 1.0, paint);
        c.flame(Vec3::ZERO, 80.0, 30.0, 0.0, 0.0, paint);
        assert!(
            c.position
                .iter()
                .flatten()
                .chain(c.uv.iter().flatten())
                .all(|x| x.is_finite())
        );
    }
}
