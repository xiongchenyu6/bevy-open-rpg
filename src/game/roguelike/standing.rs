//! Who stands where when a stage opens. The stage puts its people there, and a test looks at every place of it.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::super::{
    battle,
    journey::{BossKind, Companion},
    world::{Person, Place, map_of},
};
use super::{
    RunState,
    cast::{companion_model, in_line, way_here},
    graph::NodeKind,
    page::Page,
    scene::{Bystander, RunSceneState, SceneMarker},
    stages::{FOX, adds, event_actor, goes_away, guide_actor, stage_at},
};

/// Metres from the ground to the hair of somebody who sits.
pub(super) const SITTING: f32 = 1.1;

/// Somebody or something that is there when the stage opens.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stand {
    pub who: Person,
    pub at: Vec2,
    pub facing: f32,
    /// `None`: just stands there.
    pub doing: Option<&'static str>,
    /// What they say to somebody who passes by.
    says: Option<&'static str>,
    pub role: Role,
}

impl Stand {
    /// A person who just stands there.
    pub fn of(model: &'static str, at: Vec2, facing: f32) -> Self {
        Self {
            who: Person::human(model),
            at,
            facing,
            doing: None,
            says: None,
            role: Role::Folk,
        }
    }

    pub fn height(&self) -> f32 {
        match self.doing {
            Some("sleep") => 0.3,
            Some("sit" | "kneel" | "tend" | "bind" | "wounded" | "pray" | "trapped") => SITTING,
            _ if self.who.model == FOX => 0.7,
            _ if self.who.model == "chest" => 0.6,
            _ => 1.7,
        }
    }

    /// Metres from their middle that everybody leaves them. Enemies come for the hero instead.
    pub fn room(&self) -> Option<f32> {
        let room = match (self.who.model, self.doing?) {
            ("chest", _) => 0.35,
            (_, "sleep") => 0.45,
            _ => 0.25,
        };
        self.stays().then_some(room)
    }

    /// Notices who comes.
    pub fn is_awake(&self) -> bool {
        self.stays() && self.who.model != "chest" && self.doing != Some("sleep")
    }

    fn stays(&self) -> bool {
        matches!(self.role, Role::Marker(_) | Role::Folk | Role::Found)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Role {
    /// What this marker is about.
    Marker(usize),
    /// Lives here, or has come along.
    Folk,
    /// Comes to light with the answer to the story.
    Found,
    /// A boss that lies there while its end is told.
    Lies,
    /// One that is held no longer.
    ComesFree,
    /// One that dissolves.
    Fades,
}

/// What a beaten boss does while its end is told.
fn fallen(boss: BossKind) -> Role {
    match boss {
        BossKind::MountainFiend => Role::Lies,
        BossKind::ThunderQilin => Role::ComesFree,
        _ => Role::Fades,
    }
}

/// Who comes free with a boss's end and stands there while it is told.
pub(super) fn freed(boss: BossKind) -> Option<&'static str> {
    match boss {
        BossKind::RiverDemon => Some("boatman_young"),
        BossKind::MirrorMinister => Some("taoist"),
        _ => None,
    }
}

fn local_person(model: &'static str) -> Person {
    Person {
        moves: if model == FOX { FOX } else { "human" },
        ..Person::human(model)
    }
}

/// The companions, behind the hero on the way he came.
pub(super) fn party(
    run: &RunState,
    place: &Place,
    at: Vec2,
    facing: f32,
) -> Vec<(Companion, Stand)> {
    let way = way_here(place, at, facing);
    let companions = run.party_companions().iter().enumerate();
    let stand = |i| way[in_line(i) % way.len()];
    companions
        .map(|(i, who)| (*who, Stand::of(companion_model(*who), stand(i), facing)))
        .collect()
}

/// Everybody else, and the chest.
pub(super) fn others(run: &RunState, scene: &RunSceneState, place: &Place) -> Vec<Stand> {
    let stage = stage_at(run.chapter, run.stage);
    let open = |at: Vec2| place.ground.nearest_open(at, 0.3).unwrap_or(at);
    let beside = |at: Vec2, facing: f32| {
        let ahead = Vec2::from_angle(facing);
        let side = ahead.perp() * 1.1 - ahead * 0.4;
        let mut sides = [at + side, at - side].into_iter();
        let free = sides.find(|spot| place.ground.fits(*spot, 0.3));
        open(free.unwrap_or(at + side))
    };
    // who binds a wound is seen from the side on which she works
    let leftwards = map_of(-place.frame.right).to_angle();
    // Linger tells the first story herself, then she is in the party
    let joined = |model: &str| {
        let mut party = run.party_companions().iter();
        party.any(|c| companion_model(*c) == model)
    };
    let mut all = Vec::new();
    for (i, marker) in scene.markers.iter().enumerate() {
        let here = |who: Person, doing: Option<&'static str>| Stand {
            who,
            doing,
            role: Role::Marker(i),
            ..Stand::of(who.model, marker.at, marker.facing)
        };
        let local = match marker.kind {
            NodeKind::Fight | NodeKind::Elite if !marker.cleared => {
                all.push(here(battle::foe_person(marker.content), None));
                continue;
            }
            NodeKind::Boss if !marker.cleared => {
                // as it will stand in the fight, with its face to the viewer
                let ahead = Vec2::from_angle(marker.facing);
                all.push(Stand {
                    facing: battle::stance(&place.frame, ahead, true).to_angle(),
                    ..here(battle::boss_person(run.boss), None)
                });
                continue;
            }
            NodeKind::Boss => {
                let role = fallen(run.boss);
                let doing = (role == Role::Lies).then_some("sleep");
                all.push(Stand {
                    role,
                    ..here(battle::boss_person(run.boss), doing)
                });
                let at = beside(marker.at, marker.facing);
                all.extend(freed(run.boss).map(|who| Stand::of(who, at, marker.facing)));
                continue;
            }
            NodeKind::Chest => {
                let who = Person {
                    model: "chest",
                    moves: "chest",
                    girth: 0.4,
                };
                let doing = if marker.cleared { "opened" } else { "idle" };
                all.push(here(who, Some(doing)));
                continue;
            }
            NodeKind::Story => stage.teller,
            NodeKind::Event => event_actor(marker.content),
            NodeKind::Market => Some(("merchant", "idle")),
            NodeKind::Guide => Some((guide_actor(scene.map), "idle")),
            _ => None,
        };
        let left = marker.cleared && goes_away(run, marker);
        if let Some((model, doing)) = local.filter(|(model, _)| !left && !joined(model)) {
            let (at, facing) = marker.seat.unwrap_or((marker.at, marker.facing));
            let facing = match doing {
                // the snare holds its hind leg from the side of the cage
                "trapped" => facing + FRAC_PI_2,
                "bind" => leftwards,
                _ => facing,
            };
            all.push(Stand {
                at,
                facing,
                says: adds(run, marker),
                ..here(local_person(model), Some(doing))
            });
        }
    }
    for (spot, model, doing, says) in stage.folk {
        let Some(anchor) = place.anchor(spot, 0.3) else {
            continue;
        };
        let bound = *spot == stage.story_spot && stage.teller.is_some_and(|t| t.1 == "bind");
        let (at, facing) = if *doing == "sleep" {
            (open(anchor.at), anchor.facing)
        } else if bound {
            // face to face with her, one leg beside her knees
            let ahead = Vec2::from_angle(leftwards);
            let at = anchor.at + ahead * 0.5 + ahead.perp() * 0.05;
            (open(at), leftwards + PI)
        } else {
            (beside(anchor.at, anchor.facing), anchor.facing)
        };
        all.push(Stand {
            doing: Some(doing),
            says: Some(says),
            ..Stand::of(model, at, facing)
        });
    }
    let story = |marker: &&SceneMarker| marker.kind == NodeKind::Story && marker.cleared;
    if let Some(story) = scene.markers.iter().find(story) {
        for (away, model, doing, says) in stage.found {
            all.push(Stand {
                doing: Some(doing),
                says: Some(says),
                role: Role::Found,
                ..Stand::of(model, open(story.at + *away), (-*away).to_angle())
            });
        }
    }
    all
}

/// Those of them who have something to say to whoever passes by.
pub(super) fn bystanders(all: &[Stand], scene: &RunSceneState) -> Vec<Bystander> {
    let story = scene.markers.iter().position(|m| m.kind == NodeKind::Story);
    let talks = |stand: &Stand| {
        let says = Page::new(stand.says?);
        let (reach, after) = match stand.role {
            Role::Marker(i) => {
                let marker = &scene.markers[i];
                (marker.reach + stand.at.distance(marker.at), Some(i))
            }
            _ => (1.6, story.filter(|_| stand.doing == Some("sleep"))),
        };
        Some(Bystander {
            at: stand.at,
            reach,
            says,
            after,
        })
    };
    all.iter().filter_map(talks).collect()
}

/// Those of them whom somebody in front of them would hide, and how high they reach.
pub(super) fn low(all: &[Stand]) -> Vec<(Vec2, f32)> {
    let high = all.iter().map(|stand| (stand.at, stand.height()));
    high.filter(|(_, tall)| *tall <= SITTING).collect()
}

/// Where people stay for good, and the room each takes.
#[cfg(test)]
pub(super) fn crowd(run: &RunState, scene: &RunSceneState, place: &Place) -> Vec<(Vec2, f32)> {
    let all = others(run, scene, place).into_iter();
    all.filter_map(|stand| Some((stand.at, stand.room()?)))
        .collect()
}

#[cfg(test)]
#[path = "standing_tests.rs"]
mod tests;
