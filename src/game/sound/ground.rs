//! What feet meet in each place. `tools/sound/surfaces.py` writes `ground.txt` and explains its format.

use std::{collections::HashMap, sync::LazyLock};

use bevy::math::Vec2;

const CELL: f32 = 0.5;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Surface {
    Stone,
    Wood,
    Grass,
    Water,
}

impl Surface {
    pub fn step(self) -> &'static str {
        match self {
            Self::Stone => "step_stone",
            Self::Wood => "step_wood",
            Self::Grass => "step_grass",
            Self::Water => "step_water",
        }
    }
}

struct Floor {
    width: usize,
    corner: Vec2,
    cells: Vec<Surface>,
}

impl Floor {
    fn read(line: &str) -> Option<(&str, Self)> {
        let mut words = line.split(' ');
        let name = words.next()?;
        let width = words.next()?.parse().ok()?;
        let corner = Vec2::new(words.next()?.parse().ok()?, words.next()?.parse().ok()?);
        let mut runs = words.next()?;
        let mut cells = Vec::new();
        while let Some(kind) = runs.chars().next() {
            let surface = match kind {
                's' => Surface::Stone,
                'w' => Surface::Wood,
                'g' => Surface::Grass,
                'p' => Surface::Water,
                _ => return None,
            };
            runs = &runs[1..];
            let digits = runs
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(runs.len());
            cells.extend(std::iter::repeat_n(surface, runs[..digits].parse().ok()?));
            runs = &runs[digits..];
        }
        let floor = Self {
            width,
            corner,
            cells,
        };
        Some((name, floor))
    }

    fn at(&self, spot: Vec2) -> Option<Surface> {
        let cell = ((spot - self.corner) / CELL).floor();
        let inside = cell.x >= 0.0 && cell.y >= 0.0 && cell.x < self.width as f32;
        let index = cell.y as usize * self.width + cell.x as usize;
        self.cells.get(index).copied().filter(|_| inside)
    }
}

/// The ground of `place` at a point of its map, stone where nothing else is known.
pub fn surface(place: &str, spot: Vec2) -> Surface {
    static FLOORS: LazyLock<HashMap<&str, Floor>> = LazyLock::new(|| {
        include_str!("ground.txt")
            .lines()
            .filter_map(Floor::read)
            .collect()
    });
    FLOORS
        .get(place)
        .and_then(|floor| floor.at(spot))
        .unwrap_or(Surface::Stone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::roguelike::stages::STAGES;

    #[test]
    fn every_stage_has_a_floor() {
        let floors: HashMap<_, _> = include_str!("ground.txt")
            .lines()
            .map(|line| Floor::read(line).expect("a floor"))
            .collect();
        for stage in STAGES.iter().copied().flatten() {
            let floor = floors.get(stage.place).expect(stage.place);
            assert_eq!(floor.cells.len() % floor.width, 0, "{}", stage.place);
        }
    }

    #[test]
    fn runs_fill_rows_from_the_corner() {
        let (name, floor) = Floor::read("pier 3 -1 2 s2w3g1").unwrap();
        assert_eq!(name, "pier");
        assert_eq!(floor.at(Vec2::new(-0.9, 2.1)), Some(Surface::Stone));
        assert_eq!(floor.at(Vec2::new(0.1, 2.4)), Some(Surface::Wood));
        assert_eq!(floor.at(Vec2::new(0.4, 2.9)), Some(Surface::Grass));
        assert_eq!(floor.at(Vec2::new(-1.1, 2.1)), None);
        assert_eq!(floor.at(Vec2::new(0.6, 2.1)), None);
        assert_eq!(floor.at(Vec2::new(0.0, 3.1)), None);
    }
}
