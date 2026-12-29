use bevy::{asset::UntypedAssetId, prelude::*};

// ---------------------------------------------------------------------------
// Shared font handle
// ---------------------------------------------------------------------------

/// The two hands everything is written in.
#[derive(Resource, Clone, Default)]
pub struct GameFont {
    /// For reading.
    pub(super) body: Handle<Font>,
    /// For names and headings.
    pub(super) brush: Handle<Font>,
}

impl GameFont {
    pub fn load(assets: &AssetServer) -> Self {
        Self {
            body: assets.load("fonts/body.ttf"),
            brush: assets.load("fonts/brush.ttf"),
        }
    }

    pub fn files(&self) -> impl Iterator<Item = UntypedAssetId> {
        [&self.body, &self.brush]
            .map(|font| font.id().untyped())
            .into_iter()
    }

    pub fn text_font(&self, size: f32) -> TextFont {
        TextFont {
            font: self.body.clone().into(),
            font_size: size.into(),
            ..default()
        }
    }

    pub fn brush(&self, size: f32) -> TextFont {
        TextFont {
            font: self.brush.clone().into(),
            font_size: size.into(),
            ..default()
        }
    }
}

// ---------------------------------------------------------------------------
// Input intent — decouples game logic from the raw input source so the desktop
// build (keyboard) and the capture build (scripted timeline) can drive the same
// systems deterministically.
// ---------------------------------------------------------------------------

#[derive(Resource, Default)]
pub struct Intent {
    /// Currently-held movement direction (overworld), if any.
    pub move_dir: Option<IVec2>, // right and down are positive
    /// Edge: confirm / talk / advance-dialogue (one frame only).
    pub confirm: bool,
    /// Edge: menu cursor up.
    pub up: bool,
    /// Edge: menu cursor down.
    pub down: bool,
    /// Edge: menu cursor left.
    pub left: bool,
    /// Edge: menu cursor right.
    pub right: bool,
    /// Edge: open/close the inventory (Esc).
    pub cancel: bool,
}

impl Intent {
    pub fn clear(&mut self) {
        self.move_dir = None;
        self.confirm = false;
        self.up = false;
        self.down = false;
        self.left = false;
        self.right = false;
        self.cancel = false;
    }
}

// ---------------------------------------------------------------------------
// Persistent player progression (survives state transitions)
// ---------------------------------------------------------------------------

#[derive(Resource, Clone)]
pub struct PlayerStats {
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub mp: i32,
    pub max_mp: i32,
    pub atk: i32,
    pub def: i32,
    pub potions: u32,
    pub gold: u32,
}

impl Default for PlayerStats {
    fn default() -> Self {
        Self {
            name: "李逍遥".into(),
            hp: 80,
            max_hp: 80,
            mp: 20,
            max_mp: 20,
            atk: 16,
            def: 6,
            potions: 3,
            gold: 80,
        }
    }
}

impl PlayerStats {
    pub const POTION_HEAL: i32 = 40;

    /// Gives back health, never past the full measure. Returns how much.
    pub fn heal(&mut self, amount: i32) -> i32 {
        let healed = amount.min(self.max_hp - self.hp).max(0);
        self.hp += healed;
        healed
    }

    /// Gives back spirit, never past the full measure. Returns how much.
    pub fn restore(&mut self, amount: i32) -> i32 {
        let restored = amount.min(self.max_mp - self.mp).max(0);
        self.mp += restored;
        restored
    }

    pub fn full_restore(&mut self) {
        self.hp = self.max_hp;
        self.mp = self.max_mp;
    }

    pub fn spend_gold(&mut self, amount: u32) -> bool {
        if self.gold < amount {
            return false;
        }

        self.gold -= amount;
        true
    }
}

// ---------------------------------------------------------------------------
// Tiny deterministic RNG (avoids pulling in the `rand` crate)
// ---------------------------------------------------------------------------

#[derive(Resource)]
pub struct Rng(pub u64);

impl Default for Rng {
    fn default() -> Self {
        // Any non-zero seed works for xorshift.
        Self(0x9E3779B97F4A7C15)
    }
}

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Uniform float in [0, 1).
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    /// Inclusive integer range.
    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        lo + (self.next_u64() % ((hi - lo + 1) as u64)) as i32
    }
}

/// Keeps what a measuring test has found: in SWEEP_OUT, or in target/sweeps. Returns where.
#[cfg(test)]
pub fn write_table(name: &str, csv: &str) -> String {
    let dir = std::env::var_os("SWEEP_OUT").unwrap_or_else(|| "target/sweeps".into());
    let path = std::path::Path::new(&dir).join(name);
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&path, csv))
        .expect(name);
    path.display().to_string()
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, fs, path::Path};

    /// The fonts hold what the texts need and no more: run `tools/ui/fonts.py` after writing.
    #[test]
    fn every_character_can_be_drawn() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut wanted = BTreeSet::new();
        let mut open = vec![root.join("src")];
        while let Some(path) = open.pop() {
            if path.is_dir() {
                open.extend(fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
                continue;
            }
            for line in fs::read_to_string(&path).unwrap().lines() {
                let text = line.split("//").next().unwrap_or_default();
                wanted.extend(text.chars().filter(|c| !c.is_ascii()));
            }
        }
        for font in ["body", "brush"] {
            let data = fs::read(root.join(format!("assets/fonts/{font}.ttf"))).unwrap();
            let face = ttf_parser::Face::parse(&data, 0).unwrap();
            let missing: String = wanted
                .iter()
                .filter(|c| face.glyph_index(**c).is_none())
                .collect();
            assert!(missing.is_empty(), "{font}.ttf cannot draw {missing}");
        }
    }
}
