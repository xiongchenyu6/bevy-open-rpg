//! Visible architecture and its matching ground footprint.
use super::*;

pub(super) struct Landmark {
    pub asset: &'static str,
    pub col: i32,
    pub row: i32,
    pub width: i32,
    pub depth: i32,
    pub blocking: bool,
}

impl Landmark {
    pub(super) fn blocks_column(&self, col: i32) -> bool {
        self.blocking && (self.asset != "celestial-arch" || (col - self.col).abs() >= 2)
    }
    pub(super) fn visual_size(&self) -> f32 {
        let extra = match self.asset {
            "inn" | "manor" | "capital-gate" | "celestial-arch" => 2.2,
            "market" | "medicine-hut" | "bamboo-pavilion" | "shrine" | "south-hut"
            | "moon-altar" | "mirror-dais" | "thunder-drum" => 1.5,
            _ => 0.6,
        };
        TILE * (self.width as f32 + extra)
    }
    pub(super) fn overhang_contains(&self, col: i32, row: i32) -> bool {
        let roof_rows = ((self.visual_size() / TILE).round() as i32 - 1).max(self.width);
        self.blocking
            && col >= self.col - self.width / 2 - 1
            && col <= self.col + self.width / 2 + 1
            && row >= self.row - roof_rows
            && row <= self.row
    }
}

fn landmark(asset: &'static str, col: i32, row: i32, width: i32, depth: i32) -> Landmark {
    Landmark {
        asset,
        col,
        row,
        width,
        depth,
        blocking: true,
    }
}

pub(super) fn landmarks(map: MapKind, variant: usize) -> Vec<Landmark> {
    let phase = (variant % 16) as i32;
    let shift = phase % 3;
    let mut items = match map {
        MapKind::Village => vec![
            landmark("inn", 7, 7, 5, 3),
            landmark("pier", 23, 10, 4, 2),
            if variant >= 16 {
                landmark("medicine-hut", 16, 5, 4, 3)
            } else {
                landmark("market", 16, 4, 3, 2)
            },
        ],
        MapKind::Bamboo => vec![landmark("bamboo-pavilion", 10 + shift, 5, 4, 3)],
        MapKind::Cave => vec![landmark("crystals", 13 + shift, 6, 3, 2)],
        MapKind::MoonEchoCorridor => vec![
            landmark("moon-altar", 16, 5, 4, 3),
            landmark("crystals", 7, 11, 3, 2),
        ],
        MapKind::RiverTown => vec![
            landmark("market", 9, 4, 4, 2),
            landmark("bridge", 15 + shift, 8, 6, 2),
            landmark("pier", 23, 11, 4, 2),
        ],
        MapKind::RiverReedBed => vec![
            landmark("pier", 9, 6, 4, 2),
            landmark("bridge", 19, 10, 6, 2),
        ],
        MapKind::PlagueVillage => vec![
            landmark("medicine-hut", 6, 5, 4, 3),
            landmark("shrine", 21, 10, 4, 3),
        ],
        MapKind::PlagueShrinePath => vec![
            landmark("shrine", 15, 5, 5, 3),
            landmark("medicine-hut", 24, 11, 3, 2),
        ],
        MapKind::Capital => vec![
            landmark("capital-gate", 7, 7, 5, 3),
            landmark("market", 21, 10, 4, 2),
        ],
        MapKind::CapitalMansion => vec![
            landmark("manor", 15, 5, 6, 3),
            landmark("mirror-dais", 23, 11, 3, 2),
        ],
        MapKind::MansionMirrorGallery => vec![
            landmark("mirror-dais", 8, 5, 4, 3),
            landmark("mirror-dais", 21, 10, 4, 3),
        ],
        MapKind::SouthernRoad => vec![
            landmark("south-hut", 6, 5, 4, 3),
            landmark("thunder-drum", 21, 10, 4, 3),
        ],
        MapKind::ThunderDrumPath => vec![
            landmark("thunder-drum", 18, 8, 5, 3),
            landmark("south-hut", 6, 4, 3, 2),
        ],
        MapKind::DreamWaterway => vec![
            landmark("dream-bridge", 15 + shift, 6 + (phase / 3) % 3, 6, 2),
            landmark("moon-altar", 24, 5, 4, 3),
        ],
        MapKind::FinalSanctum => vec![
            landmark(
                if phase >= 8 {
                    "celestial-arch"
                } else if phase >= 4 {
                    "mirror-dais"
                } else {
                    "moon-altar"
                },
                15,
                5,
                5,
                3,
            ),
            landmark("crystals", 6 + shift, 11, 3, 2),
        ],
    };
    for item in &mut items {
        if matches!(item.asset, "bridge" | "dream-bridge") {
            item.blocking = false;
        }
    }
    items
}

pub(super) fn anchor_tile_for_marker(
    kind: NodeKind,
    map: MapKind,
    variant: usize,
    tiles: &[Vec<Tile>],
    from_spawn: &[Vec<u16>],
    portal: (i32, i32),
    existing: &[SceneMarker],
) -> Option<(i32, i32)> {
    let target_assets: &[&str] = match kind {
        NodeKind::Market => &["market"],
        NodeKind::Rest => &["medicine-hut", "bamboo-pavilion", "south-hut", "inn"],
        _ => return None,
    };
    let items = landmarks(map, variant);
    for wanted in target_assets {
        for item in items.iter().filter(|item| item.asset == *wanted) {
            let candidates = [
                (item.col, item.row + 1),
                (item.col - 1, item.row + 1),
                (item.col + 1, item.row + 1),
                (item.col - item.width / 2 - 1, item.row),
                (item.col + item.width / 2 + 1, item.row),
            ];
            for (col, row) in candidates {
                if col <= 0 || col >= MAP_W - 1 || row <= 0 || row >= MAP_H - 1 {
                    continue;
                }
                if !tiles[row as usize][col as usize].walkable() {
                    continue;
                }
                let dist = from_spawn[row as usize][col as usize];
                if dist == u16::MAX || dist < 4 {
                    continue;
                }
                if (col, row) == portal || (col - portal.0).abs() + (row - portal.1).abs() < 3 {
                    continue;
                }
                if existing
                    .iter()
                    .any(|m| (m.col - col).abs() + (m.row - row).abs() < 4)
                {
                    continue;
                }
                return Some((col, row));
            }
        }
    }
    None
}

pub(super) fn is_landmark_front_anchor(map: MapKind, variant: usize, col: i32, row: i32) -> bool {
    landmarks(map, variant)
        .into_iter()
        .any(|item| item.blocking && row == item.row + 1 && (col - item.col).abs() <= 1)
}

/// Reserve the architectural footprint after terrain decoration. Collision and
/// visible buildings cannot drift independently on random revisits.
pub(super) fn reserve(tiles: &mut [Vec<Tile>], map: MapKind, variant: usize) {
    for item in landmarks(map, variant) {
        let left = item.col - item.width / 2;
        let right = left + item.width - 1;
        let top = item.row - item.depth + 1;
        if !item.blocking {
            for row in (top - 2).max(1)..=(item.row + 2).min(MAP_H - 2) {
                for col in item.col - 1..=item.col + 1 {
                    tiles[row as usize][col as usize] = Tile::Water;
                }
            }
        }
        for row in top - 1..=item.row + 1 {
            for col in left - 1..=right + 1 {
                if col <= 0 || col >= MAP_W - 1 || row <= 0 || row >= MAP_H - 1 {
                    continue;
                }
                let footprint = row >= top && row <= item.row && col >= left && col <= right;
                let outer_corner = item.blocking
                    && (row == top - 1 || row == item.row + 1)
                    && (col == left - 1 || col == right + 1);
                if outer_corner && tiles[row as usize][col as usize] == Tile::Grass {
                    continue;
                }
                if !footprint
                    && (item.asset == "pier" || !item.blocking)
                    && tiles[row as usize][col as usize] == Tile::Water
                {
                    continue;
                }
                tiles[row as usize][col as usize] = if footprint && item.blocks_column(col) {
                    if item.asset == "pier" {
                        Tile::Water
                    } else {
                        Tile::Structure
                    }
                } else if footprint && !item.blocking && (col - item.col).abs() <= 1 {
                    Tile::Bridge
                } else {
                    Tile::Path
                };
            }
        }
        // Connect dry-land landmarks to the central thoroughfare so stalls and
        // shrines never sit on disconnected square dirt/stone islands.
        if item.blocking && item.asset != "pier" {
            let mut r = (item.row + 1).clamp(1, MAP_H - 2);
            let target_r = 8;
            while r != target_r {
                let bend = ((r - item.row).abs() / 2) % 2;
                let base_c = (item.col + bend).clamp(2, MAP_W - 3);
                for dc in [-1, 0] {
                    let c = (base_c + dc).clamp(1, MAP_W - 2);
                    if tiles[r as usize][c as usize] == Tile::Grass {
                        tiles[r as usize][c as usize] = Tile::Path;
                    }
                }
                r += (target_r - r).signum();
            }
        }
    }
}

fn landmark_glow(asset: &str) -> Option<(f32, Color, f32)> {
    match asset {
        "inn" => Some((TILE * 4.6, Color::srgba(1.0, 0.68, 0.34, 0.28), 18.0)),
        "market" => Some((TILE * 3.1, Color::srgba(1.0, 0.78, 0.42, 0.22), 10.0)),
        "capital-gate" | "manor" => Some((TILE * 4.4, Color::srgba(1.0, 0.72, 0.38, 0.26), 16.0)),
        "medicine-hut" | "south-hut" | "bamboo-pavilion" | "shrine" => {
            Some((TILE * 3.3, Color::srgba(1.0, 0.76, 0.44, 0.22), 12.0))
        }
        "crystals" | "moon-altar" | "mirror-dais" | "celestial-arch" | "dream-bridge" => {
            Some((TILE * 3.5, Color::srgba(0.56, 0.84, 1.0, 0.24), 14.0))
        }
        "thunder-drum" => Some((TILE * 3.5, Color::srgba(0.68, 0.74, 1.0, 0.24), 14.0)),
        _ => None,
    }
}

fn landmark_has_plinth(asset: &str) -> bool {
    matches!(
        asset,
        "inn"
            | "market"
            | "manor"
            | "capital-gate"
            | "shrine"
            | "medicine-hut"
            | "bamboo-pavilion"
            | "moon-altar"
            | "mirror-dais"
            | "thunder-drum"
    )
}

fn landmark_lantern_offsets(item: &Landmark) -> Vec<Vec2> {
    let half = item.visual_size() * 0.36;
    match item.asset {
        "inn" | "manor" | "capital-gate" => {
            vec![Vec2::new(-half, -12.0), Vec2::new(half, -12.0)]
        }
        "market" | "shrine" | "medicine-hut" | "bamboo-pavilion" => {
            vec![Vec2::new(half * 0.92, -8.0)]
        }
        _ => Vec::new(),
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    assets: &AssetServer,
    lights: &LightingAssets,
    scene: &RunSceneState,
    variant: usize,
) {
    for item in landmarks(scene.map, variant) {
        let point = tile_to_world(item.col, item.row);
        let size = item.visual_size();
        let architecture = SceneArchitecture {
            foot_row: item.row,
            top_row: item.row - item.depth + 1,
            left_col: item.col - item.width / 2,
            right_col: item.col - item.width / 2 + item.width - 1,
            walkover: !item.blocking,
            role: ArchitectureRole::Body,
        };
        if landmark_has_plinth(item.asset) {
            commands.spawn((
                SceneArchitecture {
                    role: ArchitectureRole::Plinth,
                    ..architecture
                },
                Sprite {
                    image: assets.load("effects/courtyard-plinth.png"),
                    custom_size: Some(Vec2::new(size * 0.98, size * 0.58)),
                    ..default()
                },
                Transform::from_xyz(point.x, point.y + 10.0, 0.6),
                DespawnOnExit(AppState::RunScene),
            ));
        }
        let shadow = theme::contact_shadow(
            commands,
            assets,
            Vec3::new(point.x, point.y + 6.0, 1.0),
            size * 0.74,
            AppState::RunScene,
        );
        commands.entity(shadow).insert(SceneArchitecture {
            role: ArchitectureRole::Shadow,
            ..architecture
        });
        if let Some((light_size, light_color, y_off)) = landmark_glow(item.asset) {
            let light = lighting::spawn_light(
                commands,
                lights,
                Vec3::new(point.x, point.y + y_off, 4.0),
                light_size,
                light_color,
                AppState::RunScene,
            );
            commands.entity(light).insert(SceneArchitecture {
                role: ArchitectureRole::Light,
                ..architecture
            });
        }
        for offset in landmark_lantern_offsets(&item) {
            let lp = point + offset;
            let lantern_shadow = theme::contact_shadow(
                commands,
                assets,
                Vec3::new(lp.x, lp.y - 12.0, 1.0),
                22.0,
                AppState::RunScene,
            );
            commands.entity(lantern_shadow).insert(SceneArchitecture {
                role: ArchitectureRole::Shadow,
                ..architecture
            });
            commands.spawn((
                SceneArchitecture {
                    role: ArchitectureRole::Prop,
                    ..architecture
                },
                Sprite {
                    image: assets.load("props/ai_spirit_lantern.png"),
                    color: Color::srgb(0.90, 0.76, 0.60),
                    custom_size: Some(Vec2::splat(25.0)),
                    ..default()
                },
                Transform::from_xyz(lp.x, lp.y + 2.0, 7.2),
                DespawnOnExit(AppState::RunScene),
            ));
        }
        commands.spawn((
            architecture,
            Sprite {
                image: assets.load(format!("props/landmark-{}.png", item.asset)),
                custom_size: Some(Vec2::splat(size)),
                ..default()
            },
            Transform::from_xyz(point.x, point.y + size * 0.5 - TILE * 0.5, 7.0),
            DespawnOnExit(AppState::RunScene),
        ));
    }
}
