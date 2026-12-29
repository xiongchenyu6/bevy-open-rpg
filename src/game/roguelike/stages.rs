//! The 41 stages: where each one happens, in what light, and who is there.

use crate::game::{battle::EncounterZone, core::Rng, journey::MapKind, world::painting::Mood};
use bevy::prelude::LinearRgba;

use super::{CHAPTER_COUNT, content};

/// Someone who belongs to a stage without being an objective: spot, model, what they do.
pub type Folk = (&'static str, &'static str, &'static str);

pub struct Stage {
    /// Directory in `assets/places`.
    pub place: &'static str,
    pub mood: Mood,
    /// Who tells the story, when it is not one of the party.
    pub teller: Option<&'static str>,
    /// Events that fit the location; one the player has not seen yet comes first.
    pub events: &'static [usize],
    /// The location's three-part mechanism has to be solved here.
    pub puzzle: bool,
    pub folk: &'static [Folk],
}

const fn rgb(r: f32, g: f32, b: f32) -> LinearRgba {
    LinearRgba::rgb(r, g, b)
}

const RAIN: Mood = Mood {
    rain: 0.6,
    wind: 1.0,
    key_strength: 0.3,
    ..Mood::NIGHT
};
const DRIZZLE: Mood = Mood {
    rain: 0.35,
    ..Mood::NIGHT
};
const FOG: Mood = Mood {
    key: rgb(0.75, 0.85, 0.95),
    key_strength: 0.3,
    mist: rgb(0.24, 0.32, 0.36),
    mist_density: 0.16,
    mist_top: 1.1,
    wind: 0.4,
    ..Mood::NIGHT
};
const DAWN: Mood = Mood {
    key: rgb(1.0, 0.82, 0.56),
    key_strength: 0.6,
    shade: rgb(0.42, 0.46, 0.60),
    lamp_strength: 0.9,
    mist: rgb(0.42, 0.46, 0.44),
    mist_density: 0.08,
    wind: 0.6,
    ..Mood::NIGHT
};
const CAVE: Mood = Mood {
    wind: 0.0,
    key_strength: 0.35,
    flicker: 0.35,
    ..Mood::NIGHT
};
const FIRE: Mood = Mood {
    key: rgb(1.0, 0.62, 0.34),
    key_strength: 0.35,
    flicker: 0.8,
    lamp_strength: 1.8,
    ..Mood::NIGHT
};
const STORM: Mood = Mood {
    rain: 0.8,
    wind: 1.7,
    key: rgb(0.66, 0.74, 1.0),
    key_strength: 0.5,
    ..Mood::NIGHT
};

const fn lit(picture: &'static str, base: Mood) -> Mood {
    Mood { picture, ..base }
}

const fn stage(place: &'static str, mood: Mood) -> Stage {
    Stage {
        place,
        mood,
        teller: None,
        events: &[],
        puzzle: false,
        folk: &[],
    }
}

impl Stage {
    const fn told_by(self, who: &'static str) -> Self {
        Self {
            teller: Some(who),
            ..self
        }
    }
    const fn events(self, events: &'static [usize]) -> Self {
        Self { events, ..self }
    }
    const fn puzzle(self) -> Self {
        Self {
            puzzle: true,
            ..self
        }
    }
    const fn folk(self, folk: &'static [Folk]) -> Self {
        Self { folk, ..self }
    }
}

pub const STAGES: [&[Stage]; CHAPTER_COUNT] = [
    &[
        stage("yuhang_inn", lit("night", DRIZZLE))
            .told_by("linger")
            .folk(&[
                ("spawn", "aunt", "idle_easy"),
                ("story", "villager_m", "sit"),
            ]),
        stage("bamboo_slope", lit("rain", RAIN)).events(&[21, 16]),
        stage("moon_shoal", lit("moon", Mood::NIGHT))
            .events(&[5])
            .puzzle(),
        stage("moon_cave", lit("vow", CAVE)),
        stage("ruined_temple", lit("ember", FIRE)),
    ],
    &[
        stage("herb_garden", lit("dawn", DAWN)).folk(&[("rest", "villager_f", "tend")]),
        stage(
            "harbour",
            lit(
                "windlamp",
                Mood {
                    wind: 1.5,
                    ..Mood::NIGHT
                },
            ),
        )
        .events(&[12, 2])
        .folk(&[("exit", "boatman", "idle_easy")]),
        stage("moon_stair", lit("stair", CAVE)),
        stage("moon_cave", lit("tide", CAVE)).events(&[8]),
        stage("moon_stair", lit("wraith", CAVE)),
    ],
    &[
        stage("ferry", lit("fog", FOG))
            .told_by("boatman")
            .events(&[2, 12]),
        stage("reed_ferry", lit("souls", FOG))
            .events(&[13, 5])
            .puzzle(),
        stage("reed_ferry", lit("lanterns", Mood::NIGHT)).told_by("lantern_girl"),
        stage("river_islet", lit("tide", FOG)).events(&[10]),
        stage("whirlpool", lit("maw", STORM)),
    ],
    &[
        stage("plague_village", lit("rain", RAIN))
            .told_by("old_doctor")
            .folk(&[("story", "villager_f", "pray")]),
        stage("buddha_steps", lit("twofires", FIRE)).events(&[7]),
        stage("drowned_town", lit("blackwater", RAIN)).folk(&[("rest", "villager_m", "sit")]),
        stage("plague_village", lit("well", DAWN))
            .told_by("plague_elder")
            .puzzle(),
        stage("miasma_pool", lit("miasma", FIRE)),
    ],
    &[
        stage("night_market", lit("fair", FIRE))
            .told_by("villager_m")
            .events(&[20, 4])
            .folk(&[
                ("guide", "city_lady", "idle_easy"),
                ("market", "city_man", "talk"),
                ("chest", "guard", "idle"),
            ]),
        stage("mansion_gate", lit("twomoons", Mood::NIGHT)).events(&[17]),
        stage("mirror_gallery", lit("reflections", CAVE))
            .events(&[3])
            .puzzle(),
        stage("plank_road", lit("chase", DAWN)).events(&[9]),
        stage("mirror_court", lit("minister", CAVE)),
    ],
    &[
        stage("miao_outpost", lit("highland", DAWN)).folk(&[("rest", "tribal_woman", "idle_easy")]),
        stage("drum_path", lit("marsh", FOG)),
        stage("miao_stockade", lit("bonfire", FIRE))
            .told_by("tribal_woman")
            .folk(&[("guide", "villager_m", "clap")]),
        stage("drum_altar", lit("altar", STORM)).puzzle(),
        stage("storm_slope", lit("thunder", STORM)),
    ],
    &[
        stage("ruined_wall", lit("bleached", FOG)),
        stage("water_palace", lit("black", CAVE)).events(&[5]),
        stage("dream_waterway", lit("memory", FOG)).events(&[8]),
        stage("nuwa_altar", lit("mirror", CAVE)).puzzle(),
        stage("old_palace", lit("lamps", FIRE)).events(&[1]),
        stage("dream_waterway", lit("scales", FOG)),
        stage("yuhang_inn", lit("dream", DAWN))
            .told_by("aunt")
            .events(&[19]),
        stage("nuwa_altar", lit("lifeline", CAVE)),
        stage("old_palace", lit("hearts", FIRE)).events(&[15]),
        stage("final_steps", lit("ascent", FOG)),
        stage("final_pool", lit("fate", CAVE)),
    ],
];

pub fn stage_at(chapter: usize, stage: usize) -> &'static Stage {
    let stages = STAGES[chapter.min(CHAPTER_COUNT - 1)];
    &stages[stage.min(stages.len() - 1)]
}

/// Picks one of the stage's own events, unseen ones first.
pub fn pick_event(events: &[usize], seen: &[usize], rng: &mut Rng) -> usize {
    let fresh: Vec<usize> = events
        .iter()
        .copied()
        .filter(|e| !seen.contains(e))
        .collect();
    let pool = if fresh.is_empty() { events } else { &fresh };
    pool[rng.range(0, pool.len() as i32 - 1) as usize]
}

/// Who is at the event's spot. Things and places have nobody.
pub fn event_actor(event: usize) -> Option<&'static str> {
    Some(match event {
        0 | 14 => "fox_spirit",
        content::EV_FOX2_WARM
        | content::EV_FOX2_COLD
        | content::EV_FOX3_WARM
        | content::EV_FOX3_COLD => "fox_spirit",
        2 | 12 => "villager_m",
        6 => "final_oracle",
        11 => "monk",
        9 => "escort",
        13 => "scholar",
        20 => "guard",
        19 | 21 => "villager_m",
        content::EV_QIN1 | content::EV_QIN2 => "qin_player",
        _ => return None,
    })
}

/// Model of the local who hands out errands.
pub fn guide_actor(map: MapKind) -> &'static str {
    match map {
        MapKind::Village => "herb_healer",
        MapKind::Bamboo => "bamboo_scout",
        MapKind::Cave | MapKind::MoonEchoCorridor => "cave_priestess",
        MapKind::RiverTown | MapKind::RiverReedBed => "villager_f",
        MapKind::PlagueVillage => "plague_elder",
        MapKind::PlagueShrinePath => "shrine_keeper",
        MapKind::Capital | MapKind::CapitalMansion => "capital_envoy",
        MapKind::MansionMirrorGallery => "mansion_spy",
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => "tribal_chief",
        MapKind::FinalSanctum | MapKind::DreamWaterway => "final_oracle",
    }
}

pub fn map_zone(map: MapKind) -> EncounterZone {
    match map {
        MapKind::Village => EncounterZone::Village,
        MapKind::Bamboo => EncounterZone::Bamboo,
        MapKind::Cave | MapKind::MoonEchoCorridor => EncounterZone::Cave,
        MapKind::RiverTown | MapKind::RiverReedBed => EncounterZone::RiverTown,
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => EncounterZone::PlagueVillage,
        MapKind::Capital | MapKind::CapitalMansion | MapKind::MansionMirrorGallery => {
            EncounterZone::Capital
        }
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => EncounterZone::SouthernRoad,
        MapKind::FinalSanctum | MapKind::DreamWaterway => EncounterZone::FinalSanctum,
    }
}

#[cfg(test)]
mod tests {
    use super::super::{JOURNEY_BEATS, JOURNEY_MARKER_PLANS, graph::NodeKind};
    use super::*;

    #[test]
    fn every_stage_has_a_location_and_what_its_objectives_need() {
        for (chapter, plans) in JOURNEY_MARKER_PLANS.iter().enumerate() {
            assert_eq!(STAGES[chapter].len(), JOURNEY_BEATS[chapter].len());
            for (index, plan) in plans.iter().enumerate() {
                let stage = stage_at(chapter, index);
                let has = |kind| plan.contains(&kind);
                assert_eq!(
                    has(NodeKind::Event),
                    !stage.events.is_empty(),
                    "events of {chapter}.{index}"
                );
                assert!(
                    stage.teller.is_none() || has(NodeKind::Story),
                    "teller of {chapter}.{index}"
                );
                assert!(!(stage.puzzle && has(NodeKind::Boss)));
                assert!(stage.events.iter().all(|e| *e < content::CHAIN_START));
            }
        }
    }

    #[test]
    fn an_event_already_seen_waits_until_the_others_are_used_up() {
        let mut rng = Rng(7);
        for _ in 0..20 {
            assert_eq!(pick_event(&[3, 6], &[3], &mut rng), 6);
        }
        assert!([3, 6].contains(&pick_event(&[3, 6], &[3, 6], &mut rng)));
    }
}
