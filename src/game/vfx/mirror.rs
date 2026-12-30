//! Still water in which one sees every step of the way that led here: the robe of the last one of all, and the
//! pool that its water runs into where it stands, on the road as in the fight. A drop falls in, its ring spreads,
//! and behind the ring the next place comes up.

use bevy::{
    asset::AssetEventSystems,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::skinning::SkinnedMesh,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    transform::TransformSystems,
    world_serialization::WorldInstanceReady,
};

use super::super::{
    battle::stature,
    roguelike::{RunState, stages::STAGES},
    world::{
        Person, PersonLook, Place,
        painting::{FrameUniform, Scenery, SceneryPart},
    },
};

const WEARER: &str = "dream_eclipse";

/// Metres that one place takes on the robe of a body of common size.
const ON_ROBE: f32 = 1.75;
/// Metres from the middle of the pool to its edge, and seconds that one place is seen: before and in its true form.
const REACH: (f32, f32) = (2.2, 2.9);
const STAY: (f32, f32) = (2.8, 1.6);
/// Share of a place that moves past in a second.
const DRIFT: f32 = 0.02;
/// The pool lies this much nearer to the viewer than the feet, so that one sees more of it.
const BEFORE_THE_FEET: f32 = 0.5;
/// After so many seconds somewhere else the water follows.
const FOLLOWS: f32 = 1.6;

#[derive(Resource)]
pub struct Mirror {
    robe: Handle<Water>,
    pool: Handle<Water>,
    way: Vec<String>,
    /// The step one sees, and for how long.
    step: usize,
    since: f32,
    next: Option<Handle<Image>>,
    /// How far the step before and this one have moved past.
    drift: Vec2,
    /// In its true form all it wears is water.
    pub open: bool,
    opened: f32,
    /// Where the pool is, how much of it, and for how long its owner has been elsewhere.
    at: Vec3,
    spread: f32,
    left: f32,
}

#[derive(Component)]
struct Wearer;

#[derive(Component)]
struct Pool;

/// The small picture of every stage the hero came through.
fn way_here(run: &RunState) -> Vec<String> {
    let stages = STAGES.iter().enumerate().flat_map(|(chapter, stages)| {
        let numbered = stages.iter().enumerate();
        numbered.map(move |(i, stage)| ((chapter, i), stage))
    });
    stages
        .filter(|(at, _)| *at < (run.chapter, run.stage))
        .map(|(_, at)| format!("places/{}/{}.small.webp", at.place, at.mood.picture))
        .collect()
}

impl Mirror {
    fn new(robe: Handle<Water>, pool: Handle<Water>, way: Vec<String>) -> Self {
        Self {
            robe,
            pool,
            way,
            step: 0,
            since: 0.0,
            next: None,
            drift: Vec2::splat(-DRIFT * STAY.0 * 0.5),
            open: false,
            opened: 0.0,
            at: Vec3::ZERO,
            spread: 0.0,
            left: 0.0,
        }
    }

    /// A blow falls in like a drop.
    pub fn stir(&mut self) {
        self.since = self.since.max(STAY.0);
    }

    fn following(&self) -> usize {
        (self.step + 1) % self.way.len()
    }

    /// Lets the time pass. True when the next step comes up; it waits until its picture is there.
    fn flow(&mut self, dt: f32, there: bool) -> bool {
        let side = |step: usize| {
            if step.is_multiple_of(2) {
                DRIFT
            } else {
                -DRIFT
            }
        };
        let before = (self.step + self.way.len() - 1) % self.way.len();
        self.drift += Vec2::new(side(before), side(self.step)) * dt;
        self.since += dt;
        let goal = f32::from(u8::from(self.open));
        self.opened += (goal - self.opened).clamp(-dt / 0.9, dt / 0.9);
        if self.since < STAY.0.lerp(STAY.1, self.opened) || !there {
            return false;
        }
        self.step = self.following();
        self.since = 0.0;
        self.drift = Vec2::new(self.drift.y, -side(self.step) * STAY.0 * 0.5);
        true
    }

    /// The pool stays while its owner strikes somewhere else, and dries up when they are gone for longer.
    fn settle(&mut self, dt: f32, feet: Option<Vec3>) {
        let here = feet.filter(|feet| feet.distance(self.at) < 0.9);
        if let Some(feet) = here {
            // a step to the side, and it comes along slowly
            self.at = self.at.lerp(feet, 1.0 - (-1.5 * dt).exp());
            self.left = 0.0;
        } else {
            self.left += dt;
        }
        if self.left > FOLLOWS || self.spread == 0.0 {
            self.spread = (self.spread - dt * 1.8).max(0.0);
        } else {
            self.spread = (self.spread + dt * 0.8).min(1.0);
        }
        if self.spread == 0.0
            && let Some(feet) = feet
        {
            (self.at, self.left, self.spread) = (feet, 0.0, f32::MIN_POSITIVE);
        }
    }

    /// Where the drop fell that brought this step, -1..1 to both sides of the middle.
    fn drop(&self) -> Vec2 {
        let n = self.step as f32;
        Vec2::new((n * 2.4).sin(), (n * 1.7).cos())
    }
}

#[derive(Clone, Copy, Debug, Default, ShaderType)]
struct WaterUniform {
    frame: FrameUniform,
    middle: Vec4,
    key: Vec4,
    drop: Vec4,
    look: Vec4,
    kind: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Water {
    #[uniform(0)]
    uniform: WaterUniform,
    #[texture(1)]
    #[sampler(2)]
    now: Handle<Image>,
    #[texture(3)]
    before: Handle<Image>,
    #[texture(4)]
    height: Handle<Image>,
}

impl Material for Water {
    fn vertex_shader() -> ShaderRef {
        "shaders/mirror.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/mirror.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Before the effects, which may be in front of it.
    fn depth_bias(&self) -> f32 {
        -100.0
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<Water>::default())
        .add_observer(put_on)
        .add_systems(
            PostUpdate,
            reflect
                .after(TransformSystems::Propagate)
                .before(AssetEventSystems)
                .run_if(resource_exists::<Scenery>.and_then(resource_exists::<Mirror>)),
        );
}

/// The water lies on the body like a second skin.
#[allow(clippy::too_many_arguments)]
fn put_on(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    run: Option<Res<RunState>>,
    scenery: Option<Res<Scenery>>,
    mirror: Option<Res<Mirror>>,
    pools: Query<(), With<Pool>>,
    people: Query<&Person>,
    children: Query<&Children>,
    bodies: Query<(&Mesh3d, &SkinnedMesh)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut waters: ResMut<Assets<Water>>,
) {
    let wears = people.get(ready.entity).is_ok_and(|p| p.model == WEARER);
    let way = run.filter(|_| wears).map_or(Vec::new(), |r| way_here(&r));
    let mut parts = children.iter_descendants(ready.entity);
    let body = parts.find_map(|part| bodies.get(part).ok());
    let (Some((mesh, joints)), Some(first), Some(scenery)) = (body, way.first(), scenery) else {
        return;
    };
    let (robe, pool) = match mirror {
        // the fight goes on with what one saw on the road
        Some(mirror) if mirror.way == way => (mirror.robe.clone(), mirror.pool.clone()),
        _ => {
            let first = assets.load(first);
            let water = Water {
                uniform: default(),
                now: first.clone(),
                before: first,
                height: scenery.height.clone(),
            };
            let (robe, pool) = (waters.add(water.clone()), waters.add(water));
            commands.insert_resource(Mirror::new(robe.clone(), pool.clone(), way));
            (robe, pool)
        }
    };
    if pools.is_empty() {
        let size = Vec2::splat(REACH.1 * 2.5);
        commands.spawn((
            Pool,
            SceneryPart,
            Mesh3d(meshes.add(Plane3d::default().mesh().size(size.x, size.y))),
            MeshMaterial3d(pool),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
        ));
    }
    commands.entity(ready.entity).insert(Wearer).with_child((
        mesh.clone(),
        joints.clone(),
        MeshMaterial3d(robe),
        NoFrustumCulling,
        NotShadowCaster,
    ));
}

#[allow(clippy::too_many_arguments)]
fn reflect(
    time: Res<Time>,
    assets: Res<AssetServer>,
    scenery: Res<Scenery>,
    places: Res<Assets<Place>>,
    mut mirror: ResMut<Mirror>,
    mut waters: ResMut<Assets<Water>>,
    wearers: Query<(&PersonLook, &GlobalTransform), (With<Wearer>, Without<Pool>)>,
    mut pools: Query<(&mut GlobalTransform, &mut Visibility), With<Pool>>,
) {
    let Some(place) = places.get(&scenery.place) else {
        return;
    };
    let dt = time.delta_secs();
    let mirror = &mut *mirror;
    let next = mirror.following();
    let next = mirror
        .next
        .get_or_insert_with(|| assets.load(&mirror.way[next]));
    let there = assets.is_loaded(next);
    let next = mirror.flow(dt, there).then(|| mirror.next.take()).flatten();

    // whoever has gone up in ink stands nowhere
    let wearer = wearers.iter().next();
    let stands = wearer.filter(|(look, _)| look.dissolve < 0.5);
    mirror.settle(dt, stands.map(|(_, at)| at.translation()));
    let nearer = place.frame.ground_direction(Vec2::NEG_Y) * BEFORE_THE_FEET;
    let middle = mirror.at + Vec3::new(nearer.x, 0.015, -nearer.y);
    for (mut at, mut visibility) in &mut pools {
        *at = GlobalTransform::from_translation(middle);
        visibility.set_if_neq(if mirror.spread > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }

    let wide = REACH.0.lerp(REACH.1, mirror.opened);
    let spread = 1.0 - (1.0 - mirror.spread).powi(3);
    let pool = WaterUniform {
        frame: (&place.frame).into(),
        middle: middle.extend(wide * spread.max(0.01)),
        key: Vec4::W * scenery.fade,
        drop: (mirror.drop() * Vec2::new(1.1, 0.8))
            .extend(mirror.since)
            .extend(wide * 2.1),
        look: mirror
            .drift
            .extend((spread * 2.0).min(1.0) * 0.94)
            .extend(1.0.lerp(1.25, mirror.opened)),
        kind: Vec4::X,
    };
    let (feet, shows) = wearer.map_or((Vec3::ZERO, 0.0), |(look, at)| {
        // the light of a blow and the ink they go up in are stronger
        let shows = (1.0 - look.flash_amount) * (1.0 - look.dissolve * 4.0).max(0.0);
        (at.translation(), shows)
    });
    let robe = WaterUniform {
        middle: feet.extend(stature(WEARER)),
        key: place.key(scenery.mood.picture).extend(scenery.fade),
        drop: (mirror.drop() * Vec2::new(0.18, 0.30))
            .extend(mirror.since)
            .extend(ON_ROBE),
        look: mirror
            .drift
            .extend(shows * 0.92)
            .extend(0.75.lerp(1.4, mirror.opened)),
        kind: Vec4::Y * 1.0.lerp(1.44, mirror.opened),
        ..pool
    };
    for (handle, uniform) in [(&mirror.robe, robe), (&mirror.pool, pool)] {
        let Some(mut water) = waters.get_mut(handle) else {
            continue;
        };
        if let Some(next) = &next {
            water.before = std::mem::replace(&mut water.now, next.clone());
        }
        if water.height != scenery.height {
            water.height = scenery.height.clone();
        }
        water.uniform = uniform;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::core::Rng;

    const FRAME: f32 = 1.0 / 30.0;

    fn at_the_end() -> Mirror {
        let mut run = RunState::new(&mut Rng::default());
        (run.chapter, run.stage) = (6, STAGES[6].len() - 1);
        Mirror::new(Handle::default(), Handle::default(), way_here(&run))
    }

    #[test]
    fn the_water_shows_every_stage_the_hero_came_through() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let mut mirror = at_the_end();
        let stages: usize = STAGES.iter().map(|stages| stages.len()).sum();
        assert_eq!(mirror.way.len(), stages - 1);
        let mut seen = vec![mirror.step];
        for _ in 0..(stages as f32 * STAY.0 / FRAME) as usize {
            if mirror.flow(FRAME, true) {
                seen.push(mirror.step);
            }
        }
        assert!(seen.iter().take(stages - 1).copied().eq(0..stages - 1));
        for picture in &mirror.way {
            assert!(assets.join(picture).is_file(), "{picture} is missing");
        }
    }

    #[test]
    fn a_step_waits_for_its_picture_and_a_blow_brings_it_at_once() {
        let mut mirror = at_the_end();
        assert!(!(0..300).any(|_| mirror.flow(FRAME, false)));
        assert!(mirror.flow(FRAME, true));
        assert!(!mirror.flow(FRAME, true));
        mirror.stir();
        assert!(mirror.flow(FRAME, true));
    }

    #[test]
    fn the_pool_waits_out_a_blow_and_follows_who_stays_away() {
        let mut mirror = at_the_end();
        let mut stand = |seconds: f32, at: Option<Vec3>| {
            for _ in 0..(seconds / FRAME) as usize {
                mirror.settle(FRAME, at);
            }
            (mirror.at, mirror.spread)
        };
        let (home, there) = (Vec3::X, Vec3::X * 4.0);
        assert_eq!(stand(2.0, Some(home)), (home, 1.0));
        assert_eq!(stand(1.2, Some(there)), (home, 1.0));
        assert_eq!(stand(0.2, Some(home)), (home, 1.0));
        let step = home + Vec3::Z * 0.6;
        assert!(stand(4.0, Some(step)).0.distance(step) < 0.01);
        assert_eq!(stand(4.0, Some(there)), (there, 1.0));
        assert_eq!(stand(4.0, None).1, 0.0);
    }
}
