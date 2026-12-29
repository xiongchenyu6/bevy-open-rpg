//! The tile grid under a stage: authored layouts, collision and the terrain material.

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
    shader::ShaderRef,
    sprite_render::Material2d,
};

use crate::game::{
    core::{MAP_H, MAP_W, TILE},
    state::AppState,
    journey::MapKind,
};

/// Each row must be exactly `MAP_W` chars and there must be `MAP_H` rows.
/// Legend:
///   `#` tree/wall   `~` water   `.` path   `,` grass encounter
///   `N` npc         `P` spawn    `>` portal to the next map
const MAP_VILLAGE: [&str; MAP_H as usize] = [
    "##############################",
    "#............,,,,,....N....>.#",
    "#.####.......,,,,,...........#",
    "#.####.......,,,,,..N####....#",
    "#.####...............####....#",
    "#........~~~~~.......####....#",
    "#........~~~~~.......####....#",
    "#..P..N..~~~~~...............#",
    "#...............N...,,,,.....#",
    "#.......####........,,,,.....#",
    "#.......####........,,,,.....#",
    "#.......####........,,,,.....#",
    "#.......####.................#",
    "#..........,,,,,.............#",
    "#..........,,,,,.............#",
    "##############################",
];

const MAP_BAMBOO: [&str; MAP_H as usize] = [
    "##############################",
    "#P......,,,,,,.......####...>#",
    "#.......,,,,,,.......####....#",
    "#..####.......~~~~..........N#",
    "#..####.......~~~~...........#",
    "#.............~~~~.....####..#",
    "#.....N...............####...#",
    "#........,,,,,,,,.N..........#",
    "#........,,,,,,,,............#",
    "#..####..............~~~~....#",
    "#..####..............~~~~....#",
    "#.............####...........#",
    "#.............####.....N.....#",
    "#....,,,,,...................#",
    "#....,,,,,...................#",
    "##############################",
];

const MAP_CAVE: [&str; MAP_H as usize] = [
    "##############################",
    "#P....####..............,,,,>#",
    "#.....####..............,,,,.#",
    "#............~~~~~~..........#",
    "#............~~~~~~....N.....#",
    "#..######....................#",
    "#..######.....,,,,,,.........#",
    "#.............,,,,,,.........#",
    "#.........N..................#",
    "#..............######........#",
    "#....~~~~......######........#",
    "#....~~~~....................#",
    "#.............,,,,,,....N....#",
    "#.............,,,,,,.........#",
    "#.............N..............#",
    "##############################",
];

const MAP_MOON_ECHO_CORRIDOR: [&str; MAP_H as usize] = [
    "##############################",
    "#P..,,,,....####......~~~~..>#",
    "#...,,,,....####......~~~~...#",
    "#..N....####.....,,,,....###.#",
    "#.......####.....,,,,....###.#",
    "#..~~~~......N.......####....#",
    "#..~~~~..............####....#",
    "#......,,,,,,.....~~~~.....N.#",
    "#..####.....~~~~.....####....#",
    "#..####.....~~~~.....####....#",
    "#....N......,,,,,,...........#",
    "#...........,,,,,,...........#",
    "#....####..........~~~~......#",
    "#....####...N......~~~~......#",
    "#.........N...,,,,,,.........#",
    "##############################",
];

const MAP_RIVER_TOWN: [&str; MAP_H as usize] = [
    "##############################",
    "#P......####....~~~~~....N>..#",
    "#.......####....~~~~~........#",
    "#..N.........~~~~~~.....###..#",
    "#............~~~~~~.....###..#",
    "#....####...........,,,,.....#",
    "#....####....N......,,,,.....#",
    "#............~~~~..........N.#",
    "#..####......~~~~......####..#",
    "#..####......~~~~......####..#",
    "#........,,,,,,............N.#",
    "#........,,,,,,..............#",
    "#....N..............~~~~.....#",
    "#.............####...~~~~....#",
    "#....,,,,,....####...........#",
    "##############################",
];

const MAP_RIVER_REED_BED: [&str; MAP_H as usize] = [
    "##############################",
    "#P..~~~~....,,,,..####.....>.#",
    "#...~~~~..N.,,,,.............#",
    "#..N....~~~~.....####..###...#",
    "#.......~~~~.....####..###...#",
    "#..,,,,......N....~~~~.......#",
    "#..,,,,..~~~~....N..~~~~.....#",
    "#......####,,,,,,....N..N....#",
    "#..~~~~####.....~~~~.........#",
    "#..~~~~....,,,,..####........#",
    "#....N....N,,,,..####........#",
    "#......~~~~....####..N.......#",
    "#..####..~~~~................#",
    "#..####......,,,,,,..........#",
    "#....,,,,,....~~~~...........#",
    "##############################",
];

const MAP_PLAGUE_VILLAGE: [&str; MAP_H as usize] = [
    "##############################",
    "#P..####..,,,,,,,,....N>.....#",
    "#...####..,,,,,,,,...........#",
    "#..N....~~~~~..####..........#",
    "#.......~~~~~..####..........#",
    "#..####......,,,,,,..........#",
    "#..####....N.,,,,,,..........#",
    "#......~~~~....####......N...#",
    "#..,,,,~~~~....####..........#",
    "#..,,,,....####.....~~~~.....#",
    "#......N...####.....~~~~.....#",
    "#....N.....,,,,,,............#",
    "#....N.....,,,,,,..####......#",
    "#..~~~~.........####.........#",
    "#..~~~~....,,,,,####.........#",
    "##############################",
];

const MAP_PLAGUE_SHRINE_PATH: [&str; MAP_H as usize] = [
    "##############################",
    "#P..~~~~....####....,,,,..N>.#",
    "#...~~~~....####....,,,,.....#",
    "#..####..N..~~~~.....###.....#",
    "#..####.....~~~~..,,,,.......#",
    "#..,,,,......N...####........#",
    "#..,,,,..~~~~....####........#",
    "#......######..~~~~.....N....#",
    "#..####..~~~~....N..,,,,.....#",
    "#..####..N.......~~~~........#",
    "#....N..,,,,,,....~~~~.......#",
    "#.......,,,,,,..####...N.....#",
    "#..~~~~....####......,,,,....#",
    "#..~~~~..N.####......,,,,....#",
    "#....####....,,,,.......N....#",
    "##############################",
];

const MAP_CAPITAL: [&str; MAP_H as usize] = [
    "##############################",
    "#P..####....,,,,.....N>......#",
    "#...####....,,,,..####.......#",
    "#..N....####.....~~~~..###...#",
    "#.......####.....~~~~..###...#",
    "#..,,,,......####............#",
    "#..,,,,..N...####.....####...#",
    "#.......~~~~.........N.####..#",
    "#..####..~~~~....,,,,........#",
    "#..####..........,,,,..####..#",
    "#......####,,,,,,......N.....#",
    "#......####,,,,,,............#",
    "#....N.....~~~~....####......#",
    "#..........~~~~....####......#",
    "#....,,,,.............####...#",
    "##############################",
];

const MAP_CAPITAL_MANSION: [&str; MAP_H as usize] = [
    "##############################",
    "#P..####..,,,,..####..N....>.#",
    "#...####..,,,,..####.........#",
    "#..N....~~~~~.....###........#",
    "#..####.~~~~~..#######.......#",
    "#....##......N....,,,,.......#",
    "#....##..####.....,,,,.......#",
    "#..~~~~..####.........N......#",
    "#..~~~~......####..~~~~......#",
    "#..####......####..~~~~......#",
    "#......,,,,,,....####...N....#",
    "#......,,,,,,....####........#",
    "#....N...####.....~~~~.......#",
    "#........####.....~~~~.......#",
    "#....,,,,....####............#",
    "##############################",
];

const MAP_MANSION_MIRROR_GALLERY: [&str; MAP_H as usize] = [
    "##############################",
    "#P....####....~~~~.....N...>.#",
    "#.....####....~~~~...........#",
    "#..N.........,,,,,.....###...#",
    "#............,,,,,.....###...#",
    "#....####...........~~~~.....#",
    "#....####....N......~~~~.....#",
    "#............,,,,..........N.#",
    "#..####......~~~~......####..#",
    "#..####......~~~~......####..#",
    "#........,,,,,,............N.#",
    "#........,,,,,,..............#",
    "#....N..............~~~~.....#",
    "#.............####...~~~~....#",
    "#....,,,,,....####...........#",
    "##############################",
];

const MAP_SOUTHERN_ROAD: [&str; MAP_H as usize] = [
    "##############################",
    "#P..,,,,....~~~~....####...N>#",
    "#...,,,,....~~~~.............#",
    "#..N....####.....,,,,....###.#",
    "#.......####.....,,,,....###.#",
    "#..~~~~......N.......####....#",
    "#..~~~~..............####....#",
    "#......,,,,,,.....~~~~.....N.#",
    "#..####.....~~~~.....####....#",
    "#..####.....~~~~.....####....#",
    "#....N......,,,,,,...........#",
    "#...........,,,,,,......N....#",
    "#....####..........~~~~......#",
    "#....####..N.......~~~~......#",
    "#....,,,,,......####.....N...#",
    "##############################",
];

const MAP_THUNDER_DRUM_PATH: [&str; MAP_H as usize] = [
    "##############################",
    "#P..~~~~....,,,,....####...N>#",
    "#...~~~~....,,,,....####.....#",
    "#..N..~~####.....,,,,....###.#",
    "#.....~~####.....,,,,....###.#",
    "#..####......N....~~~~.......#",
    "#..####....,,,,....~~~~......#",
    "#......~~~~~~....####.....N..#",
    "#..####..~~~~....####........#",
    "#..####..,,,,....~~~~........#",
    "#....N..,,,,,,....~~~~.......#",
    "#.......####,,,,,,....N......#",
    "#..~~~~.####......,,,,.......#",
    "#..~~~~....N..####,,,,.......#",
    "#....,,,,....####.......N....#",
    "##############################",
];

const MAP_FINAL_SANCTUM: [&str; MAP_H as usize] = [
    "##############################",
    "#P....####~~~~....####.N>....#",
    "#.....####~~~~....####.......#",
    "#..N....,,,,....~~~~....###..#",
    "#..####.,,,,....~~~~....###..#",
    "#..####......N....####.......#",
    "#......~~~~....N...####......#",
    "#..~~~~....,,,,......####.N..#",
    "#..~~~~....,,,,......####....#",
    "#....####..~~~~....,,,,......#",
    "#....####..~~~~..N.,,,,......#",
    "#..N.......####....~~~~......#",
    "#....N.....####....~~~~......#",
    "#......,,,,....####..........#",
    "#....,,,,......####..........#",
    "##############################",
];

const MAP_DREAM_WATERWAY: [&str; MAP_H as usize] = [
    "##############################",
    "#P..~~~~####....~~~~...N>....#",
    "#...~~~~####....~~~~.........#",
    "#..N....,,,,..~~~~....###....#",
    "#..####.,,,,..~~~~....###....#",
    "#..####.....N..,,,,..~~~~....#",
    "#......~~~~....N....~~~~.....#",
    "#..~~~~####....,,,,......N...#",
    "#..~~~~####....,,,,..####....#",
    "#....,,,,..~~~~....####......#",
    "#....,,,,..~~~~..N.####......#",
    "#..####......~~~~....,,,,....#",
    "#....N....####~~~~....,,,,...#",
    "#........####..~~~~.....N....#",
    "#....~~~~....####.....N......#",
    "##############################",
];

fn map_rows(kind: MapKind) -> &'static [&'static str; MAP_H as usize] {
    match kind {
        MapKind::Village => &MAP_VILLAGE,
        MapKind::Bamboo => &MAP_BAMBOO,
        MapKind::Cave => &MAP_CAVE,
        MapKind::MoonEchoCorridor => &MAP_MOON_ECHO_CORRIDOR,
        MapKind::RiverTown => &MAP_RIVER_TOWN,
        MapKind::RiverReedBed => &MAP_RIVER_REED_BED,
        MapKind::PlagueVillage => &MAP_PLAGUE_VILLAGE,
        MapKind::PlagueShrinePath => &MAP_PLAGUE_SHRINE_PATH,
        MapKind::Capital => &MAP_CAPITAL,
        MapKind::CapitalMansion => &MAP_CAPITAL_MANSION,
        MapKind::MansionMirrorGallery => &MAP_MANSION_MIRROR_GALLERY,
        MapKind::SouthernRoad => &MAP_SOUTHERN_ROAD,
        MapKind::ThunderDrumPath => &MAP_THUNDER_DRUM_PATH,
        MapKind::FinalSanctum => &MAP_FINAL_SANCTUM,
        MapKind::DreamWaterway => &MAP_DREAM_WATERWAY,
    }
}

#[derive(Resource)]
pub struct GridAssets {
    ground_earth: Handle<Image>,
    ground_grass: Handle<Image>,
    ground_stone: Handle<Image>,
    ground_rock: Handle<Image>,
    water: Handle<Image>,
    moon_cave_wall: Handle<Image>,
    reed_wall: Handle<Image>,
    plague_wall: Handle<Image>,
    capital_wall: Handle<Image>,
    mansion_wall: Handle<Image>,
    mirror_wall: Handle<Image>,
    south_wall: Handle<Image>,
    thunder_wall: Handle<Image>,
    abyss_wall: Handle<Image>,
    dream_wall: Handle<Image>,
}

impl GridAssets {
    pub(super) fn load(assets: &AssetServer) -> Self {
        Self {
            ground_earth: assets.load("tiles/ground-earth.png"),
            ground_grass: assets.load("tiles/ground-grass.png"),
            ground_stone: assets.load("tiles/ground-stone.png"),
            ground_rock: assets.load("tiles/ground-rock.png"),
            water: assets.load("tiles/water_surface.png"),
            moon_cave_wall: assets.load("tiles/ai_moon_cave_wall.png"),
            reed_wall: assets.load("tiles/ai_reed_wall.png"),
            plague_wall: assets.load("tiles/ai_plague_wall.png"),
            capital_wall: assets.load("tiles/ai_capital_wall.png"),
            mansion_wall: assets.load("tiles/ai_mansion_wall.png"),
            mirror_wall: assets.load("tiles/ai_mirror_wall.png"),
            south_wall: assets.load("tiles/ai_south_wall.png"),
            thunder_wall: assets.load("tiles/ai_thunder_wall.png"),
            abyss_wall: assets.load("tiles/ai_abyss_wall.png"),
            dream_wall: assets.load("tiles/ai_dream_wall.png"),
        }
    }
}

#[derive(Clone, Copy, Debug, ShaderType)]
struct TerrainMaterialParams {
    floor_tint: Vec4,
    grass_tint: Vec4,
    wall_tint: Vec4,
    water_tint: Vec4,
    /// x/y = map dimensions, z = tile size, w = edge blend half-width.
    map: Vec4,
    /// x = source size, y = crop inset, z = ping-pong span, w = source step.
    sample: Vec4,
    /// x/y = map-specific source phase, z = continuous UV warp amplitude.
    phase: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct TerrainMaterial {
    #[texture(0)]
    tile_ids: Handle<Image>,
    #[texture(1)]
    #[sampler(2)]
    floor: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    grass: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    wall: Handle<Image>,
    #[texture(7)]
    #[sampler(8)]
    water: Handle<Image>,
    #[uniform(9)]
    params: TerrainMaterialParams,
}

impl Material2d for TerrainMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/terrain_material.wgsl".into()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Path,
    Grass,
    Wall,
    /// Architectural collision footprint; ground continues beneath its prop.
    Structure,
    /// Traversable bridge deck whose background is the river beneath it.
    Bridge,
    Water,
    Npc,
    Portal,
}

impl Tile {
    pub fn walkable(self) -> bool {
        matches!(self, Tile::Path | Tile::Grass | Tile::Portal | Tile::Bridge)
    }
}

pub struct MapData {
    kind: MapKind,
    pub tiles: Vec<Vec<Tile>>,
}

impl MapData {
    pub fn build(kind: MapKind) -> Self {
        let mut tiles = Vec::with_capacity(MAP_H as usize);
        for row in map_rows(kind) {
            assert_eq!(
                row.chars().count(),
                MAP_W as usize,
                "map row width mismatch"
            );
            let mut line = Vec::with_capacity(MAP_W as usize);
            for c in row.chars() {
                line.push(match c {
                    '#' => Tile::Wall,
                    '~' => Tile::Water,
                    ',' => Tile::Grass,
                    'N' => Tile::Npc,
                    '>' => Tile::Portal,
                    _ => Tile::Path,
                });
            }
            tiles.push(line);
        }
        Self { kind, tiles }
    }

    /// Build from procedurally generated tiles (roguelike stages).
    pub fn generated(kind: MapKind, tiles: Vec<Vec<Tile>>) -> Self {
        Self { kind, tiles }
    }

    pub fn at(&self, col: i32, row: i32) -> Tile {
        if col < 0 || row < 0 || col >= MAP_W || row >= MAP_H {
            return Tile::Wall;
        }
        self.tiles[row as usize][col as usize]
    }

    pub fn spawn(&self) -> (i32, i32) {
        let rows = map_rows(self.kind);
        for (r, row) in rows.iter().enumerate() {
            if let Some(c) = row.chars().position(|ch| ch == 'P') {
                return (c as i32, r as i32);
            }
        }
        (1, 1)
    }
}

const TERRAIN_SOURCE_SIZE: f32 = 512.0;
// A prime-sized sample de-correlates common AI-art divisions (64/128/256px)
// from the 40-unit gameplay grid. The centered crop also discards vignette
// edges that do not belong in a repeating terrain field.
const TERRAIN_SAMPLE_SIZE: f32 = 61.0;
const TERRAIN_SAMPLES_PER_AXIS: i32 = 7;
const TERRAIN_SOURCE_INSET: f32 =
    (TERRAIN_SOURCE_SIZE - TERRAIN_SAMPLE_SIZE * TERRAIN_SAMPLES_PER_AXIS as f32) * 0.5;

/// Texture and tint of one kind of ground on one map.
fn surface(tile: Tile, kind: MapKind, assets: &GridAssets) -> (Handle<Image>, Color) {
    match tile {
        Tile::Wall => match kind {
            MapKind::Village => (assets.ground_rock.clone(), Color::srgb(0.32, 0.46, 0.34)),
            MapKind::Bamboo => (assets.ground_rock.clone(), Color::srgb(0.28, 0.48, 0.32)),
            MapKind::Cave => (assets.moon_cave_wall.clone(), Color::srgb(0.43, 0.40, 0.58)),
            MapKind::MoonEchoCorridor => {
                (assets.moon_cave_wall.clone(), Color::srgb(0.30, 0.38, 0.62))
            }
            MapKind::RiverTown => (assets.capital_wall.clone(), Color::srgb(0.72, 0.74, 0.68)),
            MapKind::RiverReedBed => (assets.reed_wall.clone(), Color::srgb(0.88, 0.95, 0.90)),
            MapKind::PlagueVillage => (assets.plague_wall.clone(), Color::srgb(0.92, 0.88, 0.92)),
            MapKind::PlagueShrinePath => {
                (assets.plague_wall.clone(), Color::srgb(0.78, 0.76, 0.84))
            }
            MapKind::Capital => (assets.capital_wall.clone(), Color::srgb(0.94, 0.92, 0.94)),
            MapKind::CapitalMansion => (assets.mansion_wall.clone(), Color::srgb(0.92, 0.90, 0.92)),
            MapKind::MansionMirrorGallery => {
                (assets.mirror_wall.clone(), Color::srgb(0.90, 0.94, 1.0))
            }
            MapKind::SouthernRoad => (assets.south_wall.clone(), Color::srgb(0.90, 0.96, 0.90)),
            MapKind::ThunderDrumPath => (assets.thunder_wall.clone(), Color::srgb(0.90, 0.94, 1.0)),
            MapKind::FinalSanctum => (assets.abyss_wall.clone(), Color::srgb(0.94, 0.90, 1.0)),
            MapKind::DreamWaterway => (assets.dream_wall.clone(), Color::srgb(0.88, 0.96, 1.0)),
        },
        Tile::Water | Tile::Bridge => (
            assets.water.clone(),
            match kind {
                MapKind::Cave | MapKind::MoonEchoCorridor => Color::srgb(0.44, 0.60, 0.90),
                MapKind::PlagueVillage | MapKind::PlagueShrinePath => Color::srgb(0.46, 0.64, 0.50),
                MapKind::FinalSanctum | MapKind::DreamWaterway => Color::srgb(0.46, 0.56, 0.84),
                _ => Color::srgb(0.58, 0.82, 0.86),
            },
        ),
        Tile::Grass => match kind {
            MapKind::Village => (assets.ground_grass.clone(), Color::srgb(0.56, 0.78, 0.50)),
            MapKind::Cave | MapKind::MoonEchoCorridor => {
                (assets.ground_rock.clone(), Color::srgb(0.30, 0.54, 0.66))
            }
            MapKind::RiverTown => (assets.ground_grass.clone(), Color::srgb(0.66, 0.82, 0.58)),
            MapKind::RiverReedBed => (assets.ground_grass.clone(), Color::srgb(0.70, 0.84, 0.48)),
            MapKind::PlagueVillage => (assets.ground_grass.clone(), Color::srgb(0.54, 0.66, 0.42)),
            MapKind::PlagueShrinePath => {
                (assets.ground_grass.clone(), Color::srgb(0.42, 0.60, 0.36))
            }
            MapKind::Capital => (assets.ground_grass.clone(), Color::srgb(0.64, 0.62, 0.76)),
            MapKind::CapitalMansion => (assets.ground_grass.clone(), Color::srgb(0.56, 0.58, 0.82)),
            MapKind::MansionMirrorGallery => {
                (assets.ground_grass.clone(), Color::srgb(0.48, 0.58, 0.88))
            }
            MapKind::SouthernRoad => (assets.ground_grass.clone(), Color::srgb(0.66, 0.88, 0.50)),
            MapKind::ThunderDrumPath => {
                (assets.ground_grass.clone(), Color::srgb(0.56, 0.76, 0.58))
            }
            MapKind::FinalSanctum => (assets.ground_grass.clone(), Color::srgb(0.54, 0.62, 0.86)),
            MapKind::DreamWaterway => (assets.ground_grass.clone(), Color::srgb(0.50, 0.62, 0.86)),
            _ => (assets.ground_grass.clone(), Color::srgb(0.72, 0.88, 0.82)),
        },
        Tile::Structure | Tile::Npc | Tile::Path | Tile::Portal => match kind {
            MapKind::Village => (assets.ground_stone.clone(), Color::srgb(0.80, 0.78, 0.72)),
            MapKind::Bamboo => (assets.ground_earth.clone(), Color::srgb(0.94, 0.84, 0.62)),
            MapKind::Cave => (assets.ground_rock.clone(), Color::srgb(0.68, 0.74, 0.82)),
            MapKind::MoonEchoCorridor => {
                (assets.ground_rock.clone(), Color::srgb(0.62, 0.74, 0.94))
            }
            MapKind::RiverTown => (assets.ground_stone.clone(), Color::srgb(0.78, 0.76, 0.66)),
            MapKind::RiverReedBed => (assets.ground_earth.clone(), Color::srgb(0.96, 0.94, 0.88)),
            MapKind::PlagueVillage => (assets.ground_earth.clone(), Color::srgb(0.95, 0.92, 0.88)),
            MapKind::PlagueShrinePath => {
                (assets.ground_earth.clone(), Color::srgb(0.86, 0.84, 0.90))
            }
            MapKind::Capital => (assets.ground_stone.clone(), Color::srgb(0.96, 0.96, 0.98)),
            MapKind::CapitalMansion => (assets.ground_stone.clone(), Color::srgb(0.96, 0.92, 0.90)),
            MapKind::MansionMirrorGallery => {
                (assets.ground_stone.clone(), Color::srgb(0.94, 0.97, 1.0))
            }
            MapKind::SouthernRoad => (assets.ground_earth.clone(), Color::srgb(0.98, 0.94, 0.90)),
            MapKind::ThunderDrumPath => (assets.ground_earth.clone(), Color::srgb(0.92, 0.94, 1.0)),
            MapKind::FinalSanctum => (assets.ground_rock.clone(), Color::srgb(0.94, 0.92, 1.0)),
            MapKind::DreamWaterway => (assets.ground_rock.clone(), Color::srgb(0.94, 0.98, 1.0)),
        },
    }
}

fn terrain_id(tile: Tile) -> u8 {
    match tile {
        Tile::Grass => 1,
        Tile::Wall => 2,
        Tile::Water => 3,
        Tile::Structure => 4,
        Tile::Bridge => 5,
        Tile::Npc | Tile::Path | Tile::Portal => 0,
    }
}

fn terrain_tint(color: Color, scale: f32) -> Vec4 {
    let color = color.to_linear();
    Vec4::new(
        color.red * scale,
        color.green * scale,
        color.blue * scale,
        color.alpha,
    )
}

/// Half-width, in cells, of the cross-fade between neighbouring surfaces.
const TERRAIN_BLEND_HALF_WIDTH: f32 = 0.23;

fn terrain_id_image(map: &MapData) -> Image {
    let mut data = Vec::with_capacity((MAP_W * MAP_H * 4) as usize);
    for row in 0..MAP_H {
        for col in 0..MAP_W {
            data.extend_from_slice(&[terrain_id(map.at(col, row)), 0, 0, 255]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: MAP_W as u32,
            height: MAP_H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// Renders the entire logical map as one continuous material. Terrain IDs stay
/// tile-based for gameplay, while the shader samples textures in world space
/// with a single material at each point and narrow bank/contact shading.
/// Collision boundaries stay readable without superimposing neighboring paintings.
pub(super) fn spawn_terrain_map(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<TerrainMaterial>,
    images: &mut Assets<Image>,
    assets: &GridAssets,
    map: &MapData,
    wall_dim: f32,
    state: AppState,
) {
    let (floor, floor_color) = surface(Tile::Path, map.kind, assets);
    let (grass, grass_color) = surface(Tile::Grass, map.kind, assets);
    let (wall, wall_color) = surface(Tile::Wall, map.kind, assets);
    let (water, water_color) = surface(Tile::Water, map.kind, assets);

    let backdrop = wall_color.to_srgba();
    commands.spawn((
        Sprite {
            image: wall.clone(),
            color: Color::srgba(
                backdrop.red * wall_dim * 0.72,
                backdrop.green * wall_dim * 0.72,
                backdrop.blue * wall_dim * 0.72,
                0.96,
            ),
            custom_size: Some(Vec2::new(
                (MAP_W as f32 + 14.0) * TILE,
                (MAP_H as f32 + 14.0) * TILE,
            )),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -1.0),
        DespawnOnExit(state),
    ));

    let kind_seed = map.kind as u32;
    let phase_x = ((kind_seed * 5 + 2) % 14) as f32 + 0.37;
    let phase_y = ((kind_seed * 9 + 4) % 14) as f32 + 0.61;
    let tile_ids = images.add(terrain_id_image(map));
    let material = materials.add(TerrainMaterial {
        tile_ids,
        floor,
        grass,
        wall,
        water,
        params: TerrainMaterialParams {
            floor_tint: terrain_tint(floor_color, 1.0),
            grass_tint: terrain_tint(grass_color, 1.0),
            wall_tint: terrain_tint(wall_color, wall_dim),
            water_tint: terrain_tint(water_color, 1.0),
            map: Vec4::new(MAP_W as f32, MAP_H as f32, TILE, TERRAIN_BLEND_HALF_WIDTH),
            sample: Vec4::new(
                TERRAIN_SOURCE_SIZE,
                TERRAIN_SOURCE_INSET,
                TERRAIN_SAMPLE_SIZE * TERRAIN_SAMPLES_PER_AXIS as f32,
                TERRAIN_SAMPLE_SIZE,
            ),
            phase: Vec4::new(phase_x, phase_y, 0.075, 0.0),
        },
    });
    let mesh = meshes.add(Rectangle::new(MAP_W as f32 * TILE, MAP_H as f32 * TILE));
    commands.spawn((
        Mesh2d(mesh),
        MeshMaterial2d(material),
        Transform::from_xyz(0.0, 0.0, 0.0),
        DespawnOnExit(state),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_material_ids_match_visual_layers() {
        assert_eq!(terrain_id(Tile::Path), 0);
        assert_eq!(terrain_id(Tile::Npc), 0);
        assert_eq!(terrain_id(Tile::Portal), 0);
        assert_eq!(terrain_id(Tile::Grass), 1);
        assert_eq!(terrain_id(Tile::Wall), 2);
        assert_eq!(terrain_id(Tile::Water), 3);
        assert_eq!(terrain_id(Tile::Structure), 4);
        assert!(!Tile::Structure.walkable());
        assert_eq!(terrain_id(Tile::Bridge), 5);
        assert!(Tile::Bridge.walkable());
    }

    #[test]
    fn terrain_id_texture_preserves_every_gameplay_wall_and_water_cell() {
        let mut tiles = vec![vec![Tile::Path; MAP_W as usize]; MAP_H as usize];
        for row in 0..MAP_H as usize {
            for col in 0..MAP_W as usize {
                tiles[row][col] = match (row * 7 + col) % 6 {
                    0 => Tile::Path,
                    1 => Tile::Grass,
                    2 => Tile::Wall,
                    3 => Tile::Water,
                    4 => Tile::Structure,
                    _ => Tile::Bridge,
                };
            }
        }
        let map = MapData::generated(MapKind::RiverTown, tiles);
        let image = terrain_id_image(&map);
        let data = image
            .data
            .as_ref()
            .expect("terrain IDs must be CPU-uploaded");
        assert_eq!(data.len(), MAP_W as usize * MAP_H as usize * 4);
        for row in 0..MAP_H {
            for col in 0..MAP_W {
                let offset = (row * MAP_W + col) as usize * 4;
                let id = data[offset];
                assert_eq!(matches!(id, 2 | 3 | 4), !map.at(col, row).walkable());
                assert_eq!(id == 5, matches!(map.at(col, row), Tile::Bridge));
                assert_eq!(id == 3, matches!(map.at(col, row), Tile::Water));
                assert_eq!(data[offset + 3], 255);
            }
        }
    }

    const ALL_MAPS: [MapKind; 15] = [
        MapKind::Village,
        MapKind::Bamboo,
        MapKind::Cave,
        MapKind::MoonEchoCorridor,
        MapKind::RiverTown,
        MapKind::RiverReedBed,
        MapKind::PlagueVillage,
        MapKind::PlagueShrinePath,
        MapKind::Capital,
        MapKind::CapitalMansion,
        MapKind::MansionMirrorGallery,
        MapKind::SouthernRoad,
        MapKind::ThunderDrumPath,
        MapKind::FinalSanctum,
        MapKind::DreamWaterway,
    ];

    #[test]
    fn all_maps_have_valid_rows_and_spawns() {
        for kind in ALL_MAPS {
            let map = MapData::build(kind);
            let (col, row) = map.spawn();
            assert!(map.at(col, row).walkable(), "{kind:?}");
        }
    }

    fn differing_map_rows(a: MapKind, b: MapKind) -> usize {
        let pairs = map_rows(a).iter().zip(map_rows(b));
        pairs.filter(|(left, right)| left != right).count()
    }

    #[test]
    fn authored_maps_keep_distinct_layouts() {
        let maps = ALL_MAPS;
        for (index, left) in maps.iter().copied().enumerate() {
            for right in maps.iter().copied().skip(index + 1) {
                assert!(
                    differing_map_rows(left, right) >= 5,
                    "{:?} and {:?} reuse too many map rows",
                    left,
                    right
                );
            }
        }

        for (left, right) in [
            (MapKind::RiverReedBed, MapKind::MoonEchoCorridor),
            (MapKind::PlagueVillage, MapKind::RiverTown),
            (MapKind::PlagueShrinePath, MapKind::SouthernRoad),
            (MapKind::Capital, MapKind::PlagueVillage),
            (MapKind::Capital, MapKind::CapitalMansion),
            (MapKind::SouthernRoad, MapKind::ThunderDrumPath),
            (MapKind::MansionMirrorGallery, MapKind::FinalSanctum),
            (MapKind::FinalSanctum, MapKind::DreamWaterway),
        ] {
            assert!(
                differing_map_rows(left, right) >= 10,
                "{:?} and {:?} should read as separate chapter spaces",
                left,
                right
            );
        }
    }
}
