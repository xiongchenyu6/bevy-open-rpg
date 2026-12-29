//! What the atlas is painted with: strokes along a curve, landscapes that take on colour, and small
//! paintings set down in a wash.

use bevy::{
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

#[derive(ShaderType, Clone, Debug)]
pub struct Stroke {
    colour: LinearRgba,
    /// The paper that shows beside the stroke, so that it stands out from what it crosses.
    clear: LinearRgba,
    a: Vec4,
    b: Vec4,
    size: Vec4,
    look: Vec4,
    /// How much is left out at its beginning and at its end.
    short: Vec4,
}

/// One stroke of a brush along a curve or around an ellipse.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Trail {
    #[uniform(0)]
    stroke: Stroke,
}

impl UiMaterial for Trail {
    fn fragment_shader() -> ShaderRef {
        "shaders/atlas_trail.wgsl".into()
    }
}

impl Trail {
    /// Along a curve of four points, `half` as wide as the stroke at its middle.
    /// Returns the node's rectangle with it, in the units of the points.
    pub fn along(curve: [Vec2; 4], half: f32, dash: f32, seed: f32, colour: Color) -> (Rect, Self) {
        let way = points(curve);
        let length = way.windows(2).map(|w| w[0].distance(w[1])).sum();
        let bounds = way
            .iter()
            .fold(Rect::from_corners(way[0], way[0]), |r, p| r.union_point(*p))
            .inflate(half * 3.2 + 2.0);
        let [a, b, c, d] = curve.map(|p| p - bounds.min);
        let stroke = Stroke {
            colour: colour.into(),
            clear: LinearRgba::NONE,
            a: Vec4::from((a, b)),
            b: Vec4::from((c, d)),
            size: Vec4::from((bounds.size(), length, 1.0)),
            look: Vec4::new(half, dash, seed, 0.0),
            short: Vec4::ZERO,
        };
        (bounds, Self { stroke })
    }

    /// Around the inside of a node of `size`.
    pub fn around(size: Vec2, half: f32, seed: f32, colour: Color) -> Self {
        let axes = size * 0.5 - half * 2.6;
        let stroke = Stroke {
            colour: colour.into(),
            clear: LinearRgba::NONE,
            a: Vec4::from((size * 0.5, axes)),
            b: Vec4::ZERO,
            size: Vec4::from((size, std::f32::consts::TAU * axes.element_sum() * 0.5, 1.0)),
            look: Vec4::new(half, 0.0, seed, 1.0),
            short: Vec4::ZERO,
        };
        Self { stroke }
    }

    /// With a margin of paper on both sides.
    pub fn clear(mut self, paper: Color) -> Self {
        self.stroke.clear = paper.into();
        self
    }

    /// Without so much of its beginning and its end.
    pub fn shortened(mut self, from: f32, to: f32) -> Self {
        self.stroke.short = Vec4::new(from, to, 0.0, 0.0);
        self
    }

    /// How far it is drawn, from nothing at 0 to all of it at 1.
    pub fn draw(&mut self, to: f32) {
        self.stroke.size.w = to;
    }
}

/// Points along a cubic curve.
fn points([a, b, c, d]: [Vec2; 4]) -> [Vec2; 25] {
    std::array::from_fn(|i| {
        let t = i as f32 / 24.0;
        let s = 1.0 - t;
        a * (s * s * s) + b * (3.0 * s * s * t) + c * (3.0 * s * t * t) + d * (t * t * t)
    })
}

#[derive(ShaderType, Clone, Debug)]
pub struct Wash {
    cut: Vec4,
    fade: Vec4,
    pale: LinearRgba,
    paper: LinearRgba,
    front: Vec4,
}

/// A landscape on paper, in colour up to a point and in pale ink from there on.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Land {
    #[uniform(0)]
    wash: Wash,
    #[texture(1)]
    #[sampler(2)]
    picture: Option<Handle<Image>>,
}

impl UiMaterial for Land {
    fn fragment_shader() -> ShaderRef {
        "shaders/atlas_land.wgsl".into()
    }
}

impl Land {
    /// `cut` is the part of the picture that is shown, `fade` how softly it ends at the left, top,
    /// right and bottom, `ahead` where the journey goes: all in parts of the node. `pale` is the ink
    /// for what is still to come.
    pub fn new(
        picture: Handle<Image>,
        cut: Rect,
        fade: Vec4,
        [paper, pale]: [Color; 2],
        ahead: Vec2,
    ) -> Self {
        Self {
            wash: Wash {
                cut: Vec4::from((cut.min, cut.size())),
                fade,
                pale: pale.into(),
                paper: paper.into(),
                front: Vec4::from((Vec2::ZERO, ahead)),
            },
            picture: Some(picture),
        }
    }

    /// The colour comes as far as `at` along the way, 1 being the whole node, and runs out over `soft`.
    pub fn paint_to(&mut self, at: f32, soft: f32) {
        let ahead = self.wash.front.zw();
        // towards the left it is measured from the right edge
        let edge = if ahead.x < 0.0 { -1.0 } else { 0.0 };
        self.wash.front = Vec4::from((Vec2::new(edge + at, soft), ahead));
    }
}

#[derive(ShaderType, Clone, Debug)]
pub struct Spread {
    tint: LinearRgba,
    look: Vec4,
    dry: Vec4,
}

/// A small painting whose edges run out into the paper, or a blot of ink.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Vignette {
    #[uniform(0)]
    spread: Spread,
    #[texture(1)]
    #[sampler(2)]
    picture: Option<Handle<Image>>,
}

impl UiMaterial for Vignette {
    fn fragment_shader() -> ShaderRef {
        "shaders/atlas_place.wgsl".into()
    }
}

impl Vignette {
    fn new(picture: Option<Handle<Image>>, size: Vec2, soft: f32, seed: f32, tint: Color) -> Self {
        Self {
            spread: Spread {
                tint: tint.into(),
                look: Vec4::from((size, soft, seed)),
                dry: Vec4::new(0.0, 0.0, 0.45, 0.0),
            },
            picture,
        }
    }

    /// `soft` is how far its paint runs out.
    pub fn painting(picture: Handle<Image>, size: Vec2, soft: f32, seed: f32) -> Self {
        let mut painting = Self::new(Some(picture), size, soft, seed, Color::WHITE);
        painting.spread.dry.x = 0.30;
        // a large one keeps its corners
        painting.spread.dry.z = 62.0 / size.min_element().max(100.0);
        painting
    }

    /// A round picture of somebody.
    pub fn portrait(picture: Handle<Image>, size: f32) -> Self {
        let mut portrait = Self::new(Some(picture), Vec2::splat(size), 1.5, 0.0, Color::WHITE);
        portrait.spread.dry.z = 1.0;
        portrait
    }

    /// A round drop of thick ink.
    pub fn drop(size: f32, seed: f32, ink: Color) -> Self {
        let mut drop = Self::new(None, Vec2::splat(size), size * 0.05, seed, ink);
        drop.spread.dry.z = 1.0;
        drop
    }

    pub fn tint(&mut self, tint: Color) {
        self.spread.tint = tint.into();
    }

    /// Thin ink that fell on the paper, ran out and dried unevenly.
    pub fn blot(size: Vec2, seed: f32, ink: Color) -> Self {
        let mut blot = Self::new(None, size, size.y * 0.11, seed, ink);
        (blot.spread.dry.y, blot.spread.dry.z, blot.spread.dry.w) = (0.9, 1.0, 0.8);
        blot
    }

    /// Mist, where something is written.
    pub fn mist(size: Vec2, seed: f32, paper: Color) -> Self {
        Self::new(None, size, size.min_element() * 0.22, seed, paper)
    }
}
