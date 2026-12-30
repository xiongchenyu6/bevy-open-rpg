//! What everyone takes of the picture when they stand ready, measured on their models. The formation relies on
//! the table in [`super::formation::body_of`]; whoever changes a body or a stance has to change the table.

use std::collections::HashMap;

use bevy::prelude::*;
use serde_json::Value;

use super::{
    ENEMIES, arena, boss_def, creature,
    formation::{self, Body, Shape, body_of},
    moves, stature,
};
use crate::game::{
    journey::BossKind,
    ui::Canvas,
    world::{
        Person, map_of,
        people::{GRIP, turned},
        place::Frame,
    },
};

/// A file of `assets/people`.
struct Glb {
    json: Value,
    bytes: Vec<u8>,
}

impl Glb {
    fn open(name: &str) -> Self {
        let path = format!("{}/assets/people/{name}.glb", env!("CARGO_MANIFEST_DIR"));
        let file = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let length = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        Self {
            json: serde_json::from_slice(&file[20..20 + length]).unwrap(),
            bytes: file[28 + length..].to_vec(),
        }
    }

    /// The numbers of an accessor, so many to a row.
    fn rows(&self, accessor: &Value) -> Vec<Vec<f32>> {
        let accessor = &self.json["accessors"][accessor.as_u64().unwrap() as usize];
        let view = &self.json["bufferViews"][accessor["bufferView"].as_u64().unwrap() as usize];
        let start = |v: &Value| v["byteOffset"].as_u64().unwrap_or(0) as usize;
        let wide = match accessor["type"].as_str().unwrap() {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            _ => 16,
        };
        let count = accessor["count"].as_u64().unwrap() as usize * wide;
        let from = &self.bytes[start(view) + start(accessor)..];
        let numbers: Vec<f32> = match accessor["componentType"].as_u64().unwrap() {
            5126 => from[..count * 4]
                .as_chunks()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect(),
            5121 => from[..count].iter().map(|b| *b as f32).collect(),
            other => panic!("numbers of kind {other}"),
        };
        numbers.chunks(wide).map(<[f32]>::to_vec).collect()
    }
}

fn vec3(row: &[f32]) -> Vec3 {
    Vec3::from_slice(row)
}

struct Corner {
    at: Vec3,
    joints: Vec<f32>,
    weights: Vec<f32>,
}

/// A body on its bones, as large as it is in the game, and what it holds.
struct Figure {
    size: f32,
    names: Vec<String>,
    rest: Vec<Transform>,
    parents: Vec<Option<usize>>,
    joints: Vec<usize>,
    inverse: Vec<Mat4>,
    skin: Vec<Corner>,
    held: Vec<Vec3>,
}

impl Figure {
    fn of(model: &str) -> Self {
        let glb = Glb::open(model);
        let nodes = glb.json["nodes"].as_array().unwrap();
        let numbers = |v: &Value| -> Option<Vec<f32>> {
            let row = v.as_array()?.iter();
            Some(row.map(|n| n.as_f64().unwrap() as f32).collect())
        };
        let mut parents = vec![None; nodes.len()];
        for (i, node) in nodes.iter().enumerate() {
            for child in node["children"].as_array().into_iter().flatten() {
                parents[child.as_u64().unwrap() as usize] = Some(i);
            }
        }
        let skin = &glb.json["skins"][0];
        let mesh = &glb.json["meshes"][0]["primitives"][0]["attributes"];
        let (at, joints, weights) = (
            glb.rows(&mesh["POSITION"]),
            glb.rows(&mesh["JOINTS_0"]),
            glb.rows(&mesh["WEIGHTS_0"]),
        );
        let held = moves::held_by(model).map_or(Vec::new(), |weapon| {
            let glb = Glb::open(weapon);
            let mesh = &glb.json["meshes"][0]["primitives"][0]["attributes"];
            let corners = glb.rows(&mesh["POSITION"]);
            corners.iter().map(|p| vec3(p) + GRIP).collect()
        });
        Self {
            size: stature(model),
            names: nodes
                .iter()
                .map(|n| n["name"].as_str().unwrap_or_default().to_string())
                .collect(),
            rest: nodes
                .iter()
                .map(|n| Transform {
                    translation: numbers(&n["translation"]).map_or(Vec3::ZERO, |v| vec3(&v)),
                    rotation: numbers(&n["rotation"])
                        .map_or(Quat::IDENTITY, |v| Quat::from_slice(&v)),
                    scale: numbers(&n["scale"]).map_or(Vec3::ONE, |v| vec3(&v)),
                })
                .collect(),
            parents,
            joints: skin["joints"]
                .as_array()
                .unwrap()
                .iter()
                .map(|j| j.as_u64().unwrap() as usize)
                .collect(),
            inverse: glb
                .rows(&skin["inverseBindMatrices"])
                .iter()
                .map(|m| Mat4::from_cols_slice(m))
                .collect(),
            skin: at
                .iter()
                .zip(joints)
                .zip(weights)
                .map(|((at, joints), weights)| Corner {
                    at: vec3(at),
                    joints,
                    weights,
                })
                .collect(),
            held,
        }
    }

    /// Where every bone is in this pose.
    fn bones(&self, pose: &HashMap<String, Transform>) -> Vec<Mat4> {
        let local = |i: usize| {
            pose.get(&self.names[i])
                .unwrap_or(&self.rest[i])
                .to_matrix()
        };
        (0..self.names.len())
            .map(|i| {
                let (mut whole, mut above) = (local(i), self.parents[i]);
                while let Some(parent) = above {
                    whole = local(parent) * whole;
                    above = self.parents[parent];
                }
                whole
            })
            .collect()
    }

    /// Every corner of the body in this pose with the bone it hangs on most, then those of what it holds.
    fn corners(&self, pose: &HashMap<String, Transform>) -> Vec<(Vec3, &str)> {
        let bones = self.bones(pose);
        let skinned = self.skin.iter().map(|corner| {
            let mut at = Vec3::ZERO;
            let mut most = (0.0, 0);
            for (joint, weight) in corner.joints.iter().zip(&corner.weights) {
                let joint = *joint as usize;
                let bone = self.joints[joint];
                let moved = bones[bone] * self.inverse[joint];
                at += moved.transform_point3(corner.at) * *weight;
                if *weight > most.0 {
                    most = (*weight, bone);
                }
            }
            (at, self.names[most.1].as_str())
        });
        let hand = self.names.iter().position(|n| n == "hand_r");
        let held = self.held.iter().map(|p| {
            let hand = bones[hand.expect("a hand that holds it")];
            (hand.transform_point3(*p), "held")
        });
        let sized = |(at, bone): (Vec3, _)| (at * self.size, bone);
        skinned.chain(held).map(sized).collect()
    }
}

/// Seconds of a clip.
fn length(library: &Glb, clip: &str) -> f32 {
    let clips = library.json["animations"].as_array().unwrap();
    let clip = clips.iter().find(|c| c["name"] == clip).unwrap();
    let samplers = clip["samplers"].as_array().unwrap().iter();
    samplers
        .map(|s| library.rows(&s["input"]).last().unwrap()[0])
        .fold(0.0, f32::max)
}

/// How the bones of a clip stand at `part` of its length.
fn pose(library: &Glb, clip: &str, part: f32) -> HashMap<String, Transform> {
    let clips = library.json["animations"].as_array().unwrap();
    let clip = clips
        .iter()
        .find(|c| c["name"] == clip)
        .unwrap_or_else(|| panic!("no clip {clip}"));
    let samplers = clip["samplers"].as_array().unwrap();
    let now = length(library, clip["name"].as_str().unwrap()) * part;
    let mut pose = HashMap::<String, Transform>::new();
    for channel in clip["channels"].as_array().unwrap() {
        let target = &channel["target"];
        let node = target["node"].as_u64().unwrap() as usize;
        let name = library.json["nodes"][node]["name"].as_str().unwrap();
        let sampler = &samplers[channel["sampler"].as_u64().unwrap() as usize];
        let (times, values) = (
            library.rows(&sampler["input"]),
            library.rows(&sampler["output"]),
        );
        let next = times.iter().position(|t| t[0] > now).unwrap_or(times.len());
        let (a, b) = (next.saturating_sub(1), next.min(times.len() - 1));
        let long = times[b][0] - times[a][0];
        let k = if sampler["interpolation"] == "STEP" || long <= 0.0 {
            0.0
        } else {
            (now - times[a][0]) / long
        };
        let bone = pose.entry(name.to_string()).or_default();
        let (a, b) = (&values[a], &values[b]);
        match target["path"].as_str().unwrap() {
            "translation" => bone.translation = vec3(a).lerp(vec3(b), k),
            "rotation" => bone.rotation = Quat::from_slice(a).slerp(Quat::from_slice(b), k),
            _ => bone.scale = vec3(a).lerp(vec3(b), k),
        }
    }
    pose
}

/// Wings may reach higher than the head, and a tail may leave the screen or lie behind something.
fn is_wing(bone: &str) -> bool {
    ["digit", "sail", "quill", "tip", "thumb"]
        .iter()
        .any(|part| bone.starts_with(part))
}

fn is_tail(bone: &str) -> bool {
    ["tail", "fan", "whisk"]
        .iter()
        .any(|part| bone.starts_with(part))
}

/// What somebody takes of the picture while they wait, in picture units from their feet.
fn measured(person: &Person, facing: f32) -> Body {
    let frame = frame();
    let (figure, library) = (Figure::of(person.model), Glb::open(person.moves));
    let moves = moves::moves_of(person);
    let ways = std::iter::once(moves.ready).chain(moves.true_form);
    let mut body = Body {
        left: 0.0,
        right: 0.0,
        up: 0.0,
        down: 0.0,
    };
    for (clip, step) in ways.flat_map(|clip| (0..6).map(move |step| (clip, step))) {
        for (at, bone) in figure.corners(&pose(&library, clip, step as f32 / 6.0)) {
            let at = turned(facing) * at * arena::PX;
            let (x, y) = (at.dot(frame.right), at.dot(frame.up));
            if is_tail(bone) {
                continue;
            }
            body.left = body.left.max(-x);
            body.right = body.right.max(x);
            body.down = body.down.max(-y);
            if !is_wing(bone) {
                body.up = body.up.max(y);
            }
        }
    }
    body
}

/// What one sees of somebody who stands ready, without what they hold and without a tail, in metres from their
/// feet: of every spot of the picture the point nearest to the viewer.
pub(super) fn seen_of(person: &Person, facing: f32) -> Vec<Vec3> {
    const SPOT: f32 = 0.06;
    let frame = frame();
    let (figure, library) = (Figure::of(person.model), Glb::open(person.moves));
    let ready = pose(&library, moves::moves_of(person).ready, 0.0);
    let mut nearest = HashMap::<IVec2, Vec3>::new();
    for (at, bone) in figure.corners(&ready) {
        if bone == "held" || is_tail(bone) {
            continue;
        }
        let at = turned(facing) * at;
        let spot = Vec2::new(at.dot(frame.right), at.dot(frame.up)) / SPOT;
        let there = nearest.entry(spot.round().as_ivec2()).or_insert(at);
        if at.dot(frame.view) < there.dot(frame.view) {
            *there = at;
        }
    }
    nearest.into_values().collect()
}

/// Every location is painted from this angle.
fn frame() -> Frame {
    Frame::new(Vec2::new(48.0, 30.0), Vec3::ZERO, 36f32.to_radians())
}

fn everyone() -> Vec<Person> {
    let bosses = [
        BossKind::MountainFiend,
        BossKind::MoonWraith,
        BossKind::RiverDemon,
        BossKind::MiasmaRoot,
        BossKind::MirrorMinister,
        BossKind::ThunderQilin,
        BossKind::DreamEclipse,
    ];
    let foes = ENEMIES.iter().chain(bosses.map(boss_def)).map(creature);
    ["hero", "yueheng", "linger", "nanyao"]
        .map(Person::human)
        .into_iter()
        .chain(foes)
        .collect()
}

#[test]
fn the_formation_knows_how_much_room_everyone_takes() {
    let shapes = [
        (Shape::Wide, Canvas(Vec2::new(1280.0, 720.0))),
        (Shape::Tall, Canvas(Vec2::new(480.0, 1040.0))),
    ];
    let one = |person: &Person| {
        let mut wrong = Vec::new();
        let mut row = format!("{:?} => (", person.model);
        for (shape, canvas) in &shapes {
            let friend = matches!(person.model, "hero" | "yueheng" | "linger" | "nanyao");
            let foe = if friend {
                "stone_guardian"
            } else {
                person.model
            };
            let there = formation::formation(canvas, &[], foe).foe;
            let line = there / arena::PX;
            let across = frame().at_height(line, 0.0) - frame().at_height(Vec2::ZERO, 0.0);
            let ahead = map_of(across) * if friend { 1.0 } else { -1.0 };
            let facing = arena::stance(&frame(), ahead, !friend).to_angle();
            let real = measured(person, facing);
            let table = body_of(person.model, *shape);
            let sides = |b: Body| [b.left, b.right, b.up, b.down];
            let (real, table) = (sides(real), sides(table));
            row += &format!("{:?}, ", real.map(|n| n.ceil() as i32));
            // a little air is fine, a hand outside is not
            for (name, (real, table)) in ["left", "right", "up", "down"]
                .iter()
                .zip(real.into_iter().zip(table))
            {
                if !(-3.0..14.0).contains(&(table - real)) {
                    wrong.push(format!(
                        "{} {shape:?} {name}: {real:.0}, the table says {table}",
                        person.model
                    ));
                }
            }
        }
        (row + "),", wrong)
    };
    let everyone = everyone();
    let found: Vec<_> = std::thread::scope(|all| {
        let one = &one;
        let each: Vec<_> = everyone
            .iter()
            .map(|person| all.spawn(move || one(person)))
            .collect();
        each.into_iter().map(|one| one.join().unwrap()).collect()
    });
    let wrong: Vec<_> = found.iter().flat_map(|(_, wrong)| wrong.clone()).collect();
    let table: Vec<_> = found.into_iter().map(|(row, _)| row).collect();
    assert!(
        wrong.is_empty(),
        "{}\nmeasured:\n{}",
        wrong.join("\n"),
        table.join("\n")
    );
}

/// A blow must meet the one it is meant for: at the second it strikes, something of the body or of what is held
/// is as far ahead as [`moves::Blow::reach`] says, and not much further.
#[test]
fn every_blow_reaches_as_far_as_it_is_said_to() {
    let one = |person: &Person| {
        let moves = moves::moves_of(person);
        let (figure, library) = (Figure::of(person.model), Glb::open(person.moves));
        let reach = |blow: moves::Blow| {
            let long = length(&library, blow.clip);
            let corners = figure.corners(&pose(&library, blow.clip, blow.strike / long));
            // the outermost finger does not count
            let mut ahead: Vec<f32> = corners.iter().map(|(at, _)| at.z).collect();
            ahead.sort_by(|a, b| b.total_cmp(a));
            ahead[ahead.len() / 200]
        };
        let blows = moves.strike.into_iter().chain([moves.heavy]);
        blows
            .map(|blow| (person.model, blow, reach(blow)))
            .collect::<Vec<_>>()
    };
    let everyone: Vec<_> = everyone()
        .into_iter()
        .filter(|p| !matches!(p.model, "linger" | "nanyao"))
        .collect();
    let found: Vec<_> = std::thread::scope(|all| {
        let one = &one;
        let each: Vec<_> = everyone
            .iter()
            .map(|person| all.spawn(move || one(person)))
            .collect();
        each.into_iter()
            .flat_map(|one| one.join().unwrap())
            .collect()
    });
    let short: Vec<_> = found
        .iter()
        .filter(|(_, blow, real)| !(-0.08..0.25).contains(&(real - blow.reach)))
        .map(|(who, blow, real)| format!("{who} {blow:?}: {real:.2} m"))
        .collect();
    assert!(short.is_empty(), "{}", short.join("\n"));
}
