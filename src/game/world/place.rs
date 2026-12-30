//! One painted location as the rules see it: the picture's frame, the ground, lamps and named spots.
//!
//! `tools/world/export.py` writes the file from the same geometry the painting follows, so a spot that
//! looks like water or wall is water or wall here too.
//!
//! Map coordinates are metres: +x runs to the lower right of the picture, +y to the upper right. Bevy's
//! world has the height on y, so map (x, y) at height h is world (x, h, -y).

use std::collections::HashMap;

use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    prelude::*,
};
use serde::Deserialize;

use super::ground::Ground;

#[cfg(test)]
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
};

/// Ground point and height to Bevy world position.
pub fn world(map: Vec2, height: f32) -> Vec3 {
    Vec3::new(map.x, height, -map.y)
}

/// Bevy world position to ground point.
pub fn map_of(world: Vec3) -> Vec2 {
    Vec2::new(world.x, -world.z)
}

/// Orthographic frame shared by the painting and the camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Metres the picture covers.
    pub size: Vec2,
    pub centre: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    /// From the viewer into the picture.
    pub view: Vec3,
}

impl Frame {
    pub fn new(size: Vec2, centre: Vec3, elevation: f32) -> Self {
        let (sin, cos, r) = (
            elevation.sin(),
            elevation.cos(),
            std::f32::consts::FRAC_1_SQRT_2,
        );
        Self {
            size,
            centre,
            right: Vec3::new(r, 0.0, -r),
            up: Vec3::new(-sin * r, cos, -sin * r),
            view: Vec3::new(-cos * r, -sin, -cos * r),
        }
    }

    /// Metres right of and above the picture's centre.
    pub fn plane(&self, p: Vec3) -> Vec2 {
        let d = p - self.centre;
        Vec2::new(d.dot(self.right), d.dot(self.up))
    }

    /// Picture position, 0..1 from the top left.
    pub fn uv(&self, p: Vec3) -> Vec2 {
        let q = self.plane(p) / self.size;
        Vec2::new(q.x + 0.5, 0.5 - q.y)
    }

    /// The point of the horizontal plane at `height` that is drawn at `plane`.
    pub fn at_height(&self, plane: Vec2, height: f32) -> Vec3 {
        let b = self.centre + self.right * plane.x + self.up * plane.y;
        b + self.view * ((height - b.y) / self.view.y)
    }

    /// Ground direction that points `screen.x` right and `screen.y` up in the picture.
    pub fn ground_direction(&self, screen: Vec2) -> Vec2 {
        let right = map_of(self.right);
        let up = map_of(Vec3::new(self.up.x, 0.0, self.up.z)).normalize();
        (right * screen.x + up * screen.y).normalize_or_zero()
    }

    pub fn rotation(&self) -> Quat {
        Quat::from_mat3(&Mat3::from_cols(self.right, self.up, -self.view))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub position: Vec3,
    pub fire: bool,
    pub flame: Option<Flame>,
}

/// A painted flame: the heights of its foot and its tip, and how far to the right of the light it is painted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flame {
    pub foot: f32,
    pub tip: f32,
    pub side: f32,
}

/// Metres above the ground up to which a flame burns people's clothes, and how far around its middle.
const LOW_FIRE: f32 = 0.6;
const SINGES: f32 = 0.45;

/// A named spot: where to stand, which way to face (radians from +x), how close counts as there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub at: Vec2,
    pub facing: f32,
    pub reach: f32,
}

/// Something to sit on at the fire of a camp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub at: Vec2,
    /// Metres from the ground to its top; 0: it is the ground itself.
    pub height: f32,
}

#[derive(Asset, TypePath, Debug)]
pub struct Place {
    pub frame: Frame,
    pub ground: Ground,
    /// Direction towards the light that throws the shadows, for each picture.
    pub keys: HashMap<String, Vec3>,
    pub lamps: Vec<Lamp>,
    pub anchors: HashMap<String, Anchor>,
    /// Around the camp's fire: the hero's, then those of who comes along.
    pub seats: Vec<Seat>,
}

#[derive(Deserialize)]
struct Header {
    size: [f32; 2],
    centre: [f32; 3],
    elevation: f32,
    grid: [usize; 2],
    cell: f32,
    origin: [f32; 2],
    keys: HashMap<String, [f32; 3]>,
    lamps: Vec<(f32, f32, f32, String)>,
    flames: Vec<(usize, f32, f32, f32)>,
    anchors: HashMap<String, Vec<f32>>,
    seats: Vec<(f32, f32, f32)>,
}

impl Place {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let head = bytes.strip_prefix(b"PLC1").ok_or("not a place file")?;
        let (len, rest) = head.split_at_checked(4).ok_or("place header cut off")?;
        let len = u32::from_le_bytes(len.try_into().expect("four bytes")) as usize;
        let (json, body) = rest.split_at_checked(len).ok_or("place header cut off")?;
        let h: Header = serde_json::from_slice(json).map_err(|e| format!("place header: {e}"))?;
        let mut raw = Vec::new();
        std::io::Read::read_to_end(&mut flate2::read::ZlibDecoder::new(body), &mut raw)
            .map_err(|e| format!("place grid: {e}"))?;
        let mut ground = Ground::new(h.grid, h.cell, h.origin.into(), &raw)?;
        for &(number, foot, ..) in &h.flames {
            let (x, y, ..) = h.lamps[number];
            let at = Vec2::new(x, y);
            if foot - ground.height(at) < LOW_FIRE {
                ground.keep_off(at, SINGES);
            }
        }
        let bevy = |v: [f32; 3]| world(Vec2::new(v[0], v[1]), v[2]);
        Ok(Self {
            frame: Frame::new(h.size.into(), bevy(h.centre), h.elevation),
            ground,
            keys: h
                .keys
                .into_iter()
                .map(|(picture, v)| (picture, bevy(v).normalize()))
                .collect(),
            lamps: h
                .lamps
                .into_iter()
                .enumerate()
                .filter(|(_, (.., kind))| kind != "cold")
                .map(|(number, (x, y, z, kind))| Lamp {
                    position: bevy([x, y, z]),
                    fire: kind == "fire",
                    flame: h
                        .flames
                        .iter()
                        .find(|f| f.0 == number)
                        .map(|&(_, foot, tip, side)| Flame { foot, tip, side }),
                })
                .collect(),
            anchors: h
                .anchors
                .into_iter()
                .map(|(name, a)| {
                    let anchor = Anchor {
                        at: Vec2::new(a[0], a[1]),
                        facing: a.get(2).copied().unwrap_or(0.0).to_radians(),
                        reach: a.get(3).copied().unwrap_or(1.6),
                    };
                    (name, anchor)
                })
                .collect(),
            seats: h
                .seats
                .into_iter()
                .map(|(x, y, height)| Seat {
                    at: Vec2::new(x, y),
                    height,
                })
                .collect(),
        })
    }

    /// The anchor called `name`, moved onto ground where a body of `radius` fits.
    pub fn anchor(&self, name: &str, radius: f32) -> Option<Anchor> {
        let a = *self.anchors.get(name)?;
        Some(Anchor {
            at: self.ground.nearest_open(a.at, radius)?,
            ..a
        })
    }

    /// The painted fires that burn at the height of somebody who stands there.
    pub fn fires_at(&self, at: Vec2) -> impl Iterator<Item = Vec2> {
        let level = self.ground.height(at);
        self.lamps.iter().filter_map(move |lamp| {
            let foot = lamp.flame?.foot - level;
            (-0.5..1.5).contains(&foot).then(|| map_of(lamp.position))
        })
    }

    /// Direction towards the light in `picture`.
    pub fn key(&self, picture: &str) -> Vec3 {
        self.keys
            .get(picture)
            .copied()
            .unwrap_or(Vec3::new(-0.5, 0.7, 0.5).normalize())
    }

    pub fn stand(&self, at: Vec2) -> Vec3 {
        world(at, self.ground.height(at))
    }

    /// The ground to stand on that is drawn at a point of the picture. Of all that lies on this line of sight it is
    /// the highest, for that is in front. `None` where there is none, or where the picture shows the side of a quay
    /// or of a bridge.
    pub fn ground_at(&self, plane: Vec2) -> Option<Vec2> {
        /// Metres of height from one look to the next.
        const FINE: f32 = 0.02;
        /// So high a side is still a step of what is on top of it.
        const RISER: f32 = 0.3;
        let (low, high) = self.ground.levels();
        let looks = ((high - low) / FINE).ceil() as i32 + 2;
        let heights = (0..looks).map(|look| high + FINE * (1 - look) as f32);
        let mut met = heights.filter_map(|height| {
            let spot = map_of(self.frame.at_height(plane, height));
            let above = self.ground.height(spot) - height;
            (above >= 0.0 && self.ground.clearance(spot) > 0.0).then_some((spot, above))
        });
        let (spot, above) = met.next()?;
        (above < RISER).then_some(spot)
    }
}

#[cfg(test)]
impl Place {
    /// A location as the game brings it.
    pub fn shipped(name: &str) -> Self {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/places");
        let file = root.join(name).join("ground.place");
        let bytes = std::fs::read(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        Self::from_bytes(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    /// Every location that the game brings.
    pub fn all() -> Vec<String> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/places");
        let all = std::fs::read_dir(root).expect("locations");
        let name = |dir: std::io::Result<std::fs::DirEntry>| dir.expect("a location").file_name();
        let names = all.map(|dir| name(dir).to_string_lossy().into_owned());
        names.collect()
    }

    /// How high everything is that the painting of a location shows.
    pub fn shipped_heights(name: &str) -> Image {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/places");
        let file = root.join(name).join("height.webp");
        let bytes = std::fs::read(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        Image::from_buffer(
            &bytes,
            ImageType::Extension("webp"),
            CompressedImageFormats::NONE,
            false,
            ImageSampler::default(),
            RenderAssetUsages::default(),
        )
        .expect("the height picture")
    }

    /// Level ground 24 m square, dry except where `wet` says.
    pub fn sketch(anchors: &[(&str, Vec2)], wet: impl Fn(Vec2) -> bool) -> Self {
        Self::terraced(anchors, wet, |_| 0.0)
    }

    /// The same, as high as `height` says.
    pub fn terraced(
        anchors: &[(&str, Vec2)],
        wet: impl Fn(Vec2) -> bool,
        height: impl Fn(Vec2) -> f32,
    ) -> Self {
        const N: usize = 96;
        const CELL: f32 = 0.25;
        let spot = |i: usize| (Vec2::new((i % N) as f32, (i / N) as f32) + 0.5) * CELL;
        let blocked: Vec<Vec2> = (0..N * N).map(spot).filter(|p| wet(*p)).collect();
        let centimetres = |i: usize| ((height(spot(i)) + 8.0) * 100.0) as u16;
        let mut raw: Vec<u8> = (0..N * N)
            .flat_map(|i| centimetres(i).to_le_bytes())
            .collect();
        raw.extend((0..N * N).map(|i| {
            let p = spot(i);
            let shore = blocked
                .iter()
                .map(|b| (p.distance(*b) - CELL * 0.5).max(0.0))
                .fold(5.0, f32::min);
            let rim = p.min_element().min(N as f32 * CELL - p.max_element());
            (shore.min(rim) / 0.02) as u8
        }));
        Self {
            frame: Frame::new(Vec2::new(48.0, 30.0), Vec3::ZERO, 36f32.to_radians()),
            ground: Ground::new([N, N], CELL, Vec2::ZERO, &raw).expect("a full grid"),
            keys: HashMap::default(),
            lamps: Vec::new(),
            anchors: anchors
                .iter()
                .map(|(name, at)| {
                    (
                        name.to_string(),
                        Anchor {
                            at: *at,
                            facing: 0.0,
                            reach: 1.6,
                        },
                    )
                })
                .collect(),
            seats: Vec::new(),
        }
    }
}

#[derive(Default, TypePath)]
pub struct PlaceLoader;

impl AssetLoader for PlaceLoader {
    type Asset = Place;
    type Settings = ();
    type Error = std::io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> Result<Place, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Place::from_bytes(&bytes).map_err(std::io::Error::other)
    }

    fn extensions(&self) -> &[&str] {
        &["place"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> Frame {
        Frame::new(Vec2::new(48.0, 30.0), Vec3::ZERO, 36f32.to_radians())
    }

    #[test]
    fn frame_axes_are_orthonormal_and_face_the_viewer() {
        let f = frame();
        for (a, b) in [(f.right, f.up), (f.up, f.view), (f.view, f.right)] {
            assert!(a.dot(b).abs() < 1e-6);
            assert!((a.length() - 1.0).abs() < 1e-6);
        }
        assert!(f.right.cross(f.up).dot(-f.view) > 0.999);
    }

    #[test]
    fn picture_and_ground_convert_both_ways() {
        let f = frame();
        let p = world(Vec2::new(3.0, -7.5), 0.55);
        assert!(f.at_height(f.plane(p), 0.55).distance(p) < 1e-4);
    }

    #[test]
    fn screen_up_walks_up_the_picture() {
        let f = frame();
        let up = f.ground_direction(Vec2::Y);
        let q = f.plane(world(up, 0.0));
        assert!(q.x.abs() < 1e-5 && q.y > 0.5, "{q}");
    }

    #[test]
    fn the_ground_in_front_is_what_a_point_of_the_picture_shows() {
        let ledge = |p: Vec2| (p.y - 8.0).abs() < 0.2;
        let shown = |place: &Place, spot: Vec2, up: f32| {
            place.ground_at(place.frame.plane(place.stand(spot) + Vec3::Y * up))
        };
        // a quay two metres high beside low ground, seen from its low side
        let quay = Place::terraced(&[], ledge, |p| if p.y > 8.0 { 2.0 } else { 0.0 });
        for spot in [Vec2::new(12.0, 4.0), Vec2::new(12.0, 12.0)] {
            assert!(shown(&quay, spot, 0.0).unwrap().distance(spot) < 0.05);
        }
        // the wall between them is no ground, but its edge is
        assert_eq!(shown(&quay, Vec2::new(12.0, 7.6), 1.0), None);
        let edge = shown(&quay, Vec2::new(12.0, 8.4), -0.1).unwrap();
        assert!((8.1..8.5).contains(&edge.y), "{edge}");
        // from the other side the quay hides what lies behind it
        let quay = Place::terraced(&[], ledge, |p| if p.y > 8.0 { 0.0 } else { 2.0 });
        let seen = shown(&quay, Vec2::new(12.0, 8.6), 0.0).unwrap();
        assert!(seen.y < 8.0 && quay.ground.height(seen) > 1.9, "{seen}");
    }

    #[test]
    fn a_damaged_file_is_an_error() {
        assert!(Place::from_bytes(b"PLC1\xff\0\0\0").is_err());
        assert!(Place::from_bytes(b"nonsense").is_err());
    }
}
