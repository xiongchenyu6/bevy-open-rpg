//! A painting that lives: it drifts behind mist, its lights burn, and lanterns, rain or water are in
//! front of it.

use bevy::{
    asset::{LoadState, UntypedAssetId},
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use crate::game::world::painting::add_mips;

/// Which part of a picture is kept on screen, and what moves in it. Lengths are parts of the picture.
#[derive(ShaderType, Clone, Copy, Debug, PartialEq)]
pub struct Scene {
    /// What stays when its sides do not fit: 0 the left or upper end, 1 the other one.
    pub keep: Vec2,
    /// Who stands in front, and how far that reaches.
    pub body: Vec2,
    pub reach: Vec2,
    /// How far the eye has moved aside. What is near moves more.
    pub gaze: Vec2,
    /// How much of the picture is seen at once; the rest is room to drift.
    pub seen: f32,
    /// Where the water begins, on which the mist lies.
    pub shore: f32,
    /// Darkens the left side for what is written there.
    pub shade: f32,
    pub mist: f32,
    /// How bright the painted lights burn, and whether lanterns rise.
    pub lamps: f32,
    pub lanterns: f32,
    pub rain: f32,
    /// How far the wind moves the end of a cloth.
    pub wind: f32,
    /// Whether one sees who stands in front in water, over which rings run.
    pub water: f32,
    /// Hair and tassels that swing: where each is fixed (xy), and from there to its tip (zw).
    pub strands: [Vec4; 2],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Vista {
    #[uniform(0)]
    pub scene: Scene,
    #[texture(1)]
    #[sampler(2)]
    pub art: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub mist: Handle<Image>,
}

impl UiMaterial for Vista {
    fn fragment_shader() -> ShaderRef {
        "shaders/vista.wgsl".into()
    }
}

pub const MIST: &str = "ui/ink/mist.webp";

/// The files of a painting that is about to be shown.
#[derive(Clone, Debug)]
pub struct Canvases {
    art: Handle<Image>,
    mist: Handle<Image>,
}

/// Whether nothing is to be waited for any more: a file that cannot be had keeps nobody from playing.
pub fn settled(assets: &AssetServer, file: UntypedAssetId) -> bool {
    let state = assets.get_load_state(file);
    matches!(state, Some(LoadState::Loaded | LoadState::Failed(_)))
}

impl Canvases {
    pub fn load(assets: &AssetServer, art: &str) -> Self {
        let repeating = |settings: &mut ImageLoaderSettings| {
            settings.is_srgb = false;
            settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                ..ImageSamplerDescriptor::linear()
            });
        };
        Self {
            art: assets.load(art.to_string()),
            mist: assets.load_builder().with_settings(repeating).load(MIST),
        }
    }

    pub fn files(&self) -> [UntypedAssetId; 2] {
        [&self.art, &self.mist].map(|image| image.id().untyped())
    }

    /// Prepares the picture for its shader. Call it once, when the files are there.
    pub fn smooth(&self, images: &mut Assets<Image>) {
        if let Some(mut art) = images.get_mut(&self.art) {
            mark_lights(&mut art);
            // the small versions keep it calm while it drifts, and know how much light is near
            add_mips(&mut art);
        }
    }

    pub fn show(&self, scene: Scene) -> Vista {
        Vista {
            scene,
            art: self.art.clone(),
            mist: self.mist.clone(),
        }
    }
}

/// Notes in the alpha of a picture, which it does not need, where a light is painted.
fn mark_lights(image: &mut Image) {
    let whole = image.texture_descriptor.size;
    let texels = (whole.width * whole.height * 4) as usize;
    let Some(data) = image.data.as_mut().filter(|data| data.len() == texels) else {
        return;
    };
    for texel in data.as_chunks_mut::<4>().0 {
        let [r, g, b, a] = texel;
        *a = lit(*r, *g, *b);
    }
}

/// A flame is bright and yellow. Moonlight is not yellow, and cloth or skin is less so.
fn lit(r: u8, g: u8, b: u8) -> u8 {
    let yellow = i32::from(r.min(g)) - i32::from(b);
    let bright = i32::from(r) - 150;
    (yellow - 60).min(bright).clamp(0, 60) as u8 * 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flame_is_a_light_but_the_moon_and_a_robe_are_not() {
        assert!(lit(255, 200, 90) > 180);
        assert_eq!(lit(250, 250, 240), 0, "the moon");
        assert_eq!(lit(236, 226, 194), 0, "a cream robe");
        assert_eq!(lit(150, 40, 42), 0, "red cloth");
        assert_eq!(lit(224, 178, 146), 0, "skin");
    }
}
