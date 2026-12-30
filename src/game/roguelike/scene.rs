//! A stage on foot: what is where, walking, meeting enemies, using things, leaving.
//!
//! Everything here is rules only. [`super::cast`] puts the people on screen and [`super::hud`] the
//! labels; both read [`RunSceneState`].

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::super::{
    battle::{self, Opening, PendingEncounter},
    core::{Intent, PlayerStats, Rng},
    journey::MapKind,
    state::AppState,
    web_runtime,
    world::{
        Place,
        ground::Ground,
        painting::{self, Pointed, Scenery},
    },
};
use super::{
    CHAPTER_COUNT, FightRank, RunState, battle_mods_for,
    book::InventoryOpen,
    commission, content, encounter_kind_for,
    event::RunDialogue,
    graph::NodeKind,
    narrative,
    page::{self, Page},
    puzzle, reward,
    stages::{Stage, guide_actor, map_zone, pick_event, stage_at},
    staging::Camp,
};

/// Room the hero needs, in metres.
pub const BODY: f32 = 0.28;
/// How high the hero reaches.
const TALL: f32 = 1.7;
/// Room he takes while he walks: less than ways are planned with, so that nobody hangs in a narrow passage.
const SLIM: f32 = BODY - 0.08;
/// Metres a second: a few steps are walked, a longer way is run.
const WALK: f32 = 1.5;
const RUN: f32 = 4.2;
/// Metres up to which a way is a few steps.
const NEAR: f32 = 3.4;
/// How much faster the hero can get in a second: setting off takes him a step, and so does standing still.
const SURGE: f32 = 12.0;
/// How far he turns in a second, in radians.
const TURNS: f32 = 14.0;
/// Metres at which an enemy sees the hero in front of it.
const SIGHT: f32 = 4.6;
const CHASE: f32 = 3.5;
const PATROL: f32 = 0.9;
/// An enemy goes home this far from its post.
const LEASH: f32 = 8.0;

/// Metres from which a part of the mechanism can be touched.
const PART_REACH: f32 = 1.5;

/// Metres of the picture beside some ground that still mean that ground, however long the way to it is.
const BESIDE: f32 = 0.5;
/// Metres of the picture by which ground that is seen may be further from a press than ground that is hidden.
const HIDDEN: f32 = 2.5;
/// Metres of walking up to which a hand that leads the hero looks for ground.
const LED: f32 = 14.0;

/// An objective or find of the stage.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneMarker {
    pub kind: NodeKind,
    /// The location's named spot it belongs to.
    pub spot: String,
    pub cleared: bool,
    /// Which story, event or enemy it is.
    pub content: usize,
    /// Where it is now; known once the location is loaded.
    pub at: Vec2,
    pub facing: f32,
    /// Where whoever belongs to it sits and which way they look, when that is not the spot itself.
    pub seat: Option<(Vec2, f32)>,
    pub home: Vec2,
    pub reach: f32,
    pub watch: Watch,
}

/// An enemy's attention.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Watch {
    /// 0 unaware, 1 certain.
    pub alert: f32,
    pub chasing: bool,
    /// Metres a second it is moving at.
    pub pace: f32,
    /// Seconds in which it does not look for the hero.
    calm: f32,
    clock: f32,
}

impl Watch {
    /// The hero has run from it, or has just come back to the game: he gets some seconds to see where he is.
    pub fn calm() -> Self {
        Self {
            calm: 5.0,
            ..default()
        }
    }
}

impl SceneMarker {
    pub fn new(kind: NodeKind, spot: &str, content: usize) -> Self {
        Self {
            kind,
            spot: spot.into(),
            cleared: false,
            content,
            at: Vec2::ZERO,
            facing: 0.0,
            seat: None,
            home: Vec2::ZERO,
            reach: 1.6,
            watch: Watch::default(),
        }
    }

    /// Visited guides and stalls stop attracting attention but remain.
    pub fn is_visitable(&self) -> bool {
        matches!(self.kind, NodeKind::Guide | NodeKind::Market) || !self.cleared
    }

    pub fn is_foe(&self) -> bool {
        matches!(self.kind, NodeKind::Fight | NodeKind::Elite)
    }
}

/// The current stage. Survives battles; replaced by [`advance_stage`].
#[derive(Resource, Default, Debug)]
pub struct RunSceneState {
    pub map: MapKind,
    /// Where the hero is. `None`: at the entrance, once the location is loaded.
    pub at: Option<Vec2>,
    pub facing: f32,
    pub markers: Vec<SceneMarker>,
    /// The finds that the hero has come across.
    pub found: Vec<usize>,
    /// Parts of the mechanism that are lit.
    pub touched: Vec<usize>,
    /// Parts that turned out not to be the one, where a single one is asked for. Never saved.
    pub refused: Vec<usize>,
    /// Never saved.
    mistakes: usize,
    /// One-shot authored intro of this stage.
    pub intro_shown: bool,
    /// The marker whose battle is under way. Never saved.
    pub battle_marker: Option<usize>,
    /// Whom or what the hero used last. Never saved.
    pub used: Option<Target>,
    /// The stage's chest has shown itself to be a mimic and is still alive.
    pub mimic_awake: bool,
    /// Metres a second, from here on nothing is saved.
    pub velocity: Vec2,
    /// Corners still to walk to after a click.
    pub route: Vec<Vec2>,
    /// The way is long enough to run.
    hurries: bool,
    /// Who stands around, and how much room each takes.
    pub crowd: Vec<(Vec2, f32)>,
    /// Those who sit, lie or are small: where, and how high they reach.
    pub low: Vec<(Vec2, f32)>,
    /// The place to which the hero steps aside while he talks to one of those, and where they are.
    aside: Option<(Vec2, Vec2)>,
    /// The location's ground without the room they take.
    ground: Option<Ground>,
    /// Marker to use on arrival.
    pub errand: Option<Target>,
    pub exit: Option<(Vec2, f32)>,
    pub parts: Vec<Vec2>,
    /// Those by the way who are nobody's errand, as they have been placed.
    pub bystanders: Vec<Bystander>,
    /// The location's spots are known.
    pub placed: bool,
    /// Was at the closed exit on the last step.
    at_exit: bool,
}

/// Somebody who has a word for whoever stops by.
#[derive(Clone, Debug)]
pub struct Bystander {
    pub at: Vec2,
    pub reach: f32,
    pub says: Page,
    /// The marker that comes first: until it is settled they are busy with it, or asleep.
    pub after: Option<usize>,
}

/// Something the hero can use from here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Marker(usize),
    /// Part of the mechanism of a marker.
    Part(usize, usize),
    Bystander(usize),
}

impl RunSceneState {
    pub fn new(map: MapKind, markers: Vec<SceneMarker>) -> Self {
        Self {
            map,
            markers,
            ..default()
        }
    }

    /// Settles the marker the battle was fought for: a win completes it, a flight leaves it standing.
    pub fn finish_battle(&mut self, won: bool) {
        let Some(index) = self.battle_marker.take() else {
            return;
        };
        let marker = &mut self.markers[index];
        if won {
            self.mimic_awake &= marker.kind != NodeKind::Chest;
            marker.cleared = true;
        } else {
            marker.watch = Watch::calm();
        }
    }

    /// Finds the location's spots. Every marker ends up on ground the hero can reach.
    pub fn place(&mut self, place: &Place) {
        for marker in &mut self.markers {
            let Some(anchor) = place.anchor(&marker.spot, 0.3) else {
                warn!("the location has no spot called {}", marker.spot);
                continue;
            };
            marker.at = anchor.at;
            marker.home = anchor.at;
            marker.facing = anchor.facing;
            marker.reach = anchor.reach.max(1.5);
            // nobody walks onto a seat, so it is taken as it is
            let seat = place.anchors.get(&format!("{}_seat", marker.spot));
            marker.seat = seat.map(|seat| (seat.at, seat.facing));
        }
        self.parts = puzzle::PARTS
            .iter()
            .take(puzzle::riddle(self.map).parts.len())
            .filter_map(|p| Some(place.anchor(p, BODY)?.at))
            .collect();
        self.exit = place.anchor("exit", BODY).map(|a| (a.at, a.reach.max(1.2)));
        let start = place
            .anchor("spawn", BODY)
            .map_or((Vec2::ZERO, 0.0), |a| (a.at, a.facing));
        if self.at.is_none() {
            (self.at, self.facing) = (Some(start.0), start.1);
        }
        self.at = self
            .at
            .and_then(|at| place.ground.nearest_open(at, BODY))
            .or(Some(start.0));
        self.placed = true;
    }

    /// What still keeps the way on closed, each kind once.
    pub fn missing(&self) -> Vec<NodeKind> {
        let mut left = Vec::new();
        for marker in &self.markers {
            if marker.kind.needed() && !marker.cleared && !left.contains(&marker.kind) {
                left.push(marker.kind);
            }
        }
        left
    }

    /// The same in words.
    pub fn left_to_do(&self) -> String {
        let left: Vec<_> = self.missing().iter().map(|kind| kind.label()).collect();
        format!("还差：{}", left.join("、"))
    }

    pub fn gate_open(&self) -> bool {
        self.missing().is_empty()
    }

    /// Whether the party knows of a marker: of all that has to be done, and of the finds it has come across.
    pub fn knows(&self, marker: usize) -> bool {
        !self.markers[marker].kind.optional() || self.found.contains(&marker)
    }

    /// A find that the hero comes near is known from then on.
    fn look_around(&mut self) {
        const NEAR: f32 = 8.0;
        let Some(hero) = self.at else { return };
        for (index, marker) in self.markers.iter().enumerate() {
            let near = marker.kind.optional() && marker.at.distance(hero) < NEAR;
            if near && !self.found.contains(&index) {
                self.found.push(index);
            }
        }
    }

    /// The hero stands at the way on and it is closed.
    pub fn is_held_up(&self) -> bool {
        self.at_exit && !self.gate_open()
    }

    /// Whether a part of the mechanism can still be tried.
    pub fn untried(&self, part: usize) -> bool {
        !self.touched.contains(&part) && !self.refused.contains(&part)
    }

    /// What is left to do about a marker: of a mechanism, every part that can still be tried.
    pub fn left_of(&self, marker: usize) -> Vec<Target> {
        let SceneMarker { kind, cleared, .. } = self.markers[marker];
        match kind {
            _ if cleared => Vec::new(),
            NodeKind::Puzzle => (0..self.parts.len())
                .filter(|part| self.untried(*part))
                .map(|part| Target::Part(marker, part))
                .collect(),
            _ => vec![Target::Marker(marker)],
        }
    }

    /// The nearest thing of this kind that is left to do.
    pub fn nearest(&self, kind: NodeKind) -> Option<Target> {
        let at = self.at?;
        let markers = 0..self.markers.len();
        let things = markers.filter(|i| self.markers[*i].kind == kind);
        let far = |thing: &Target| self.position_of(*thing).distance_squared(at);
        things
            .flat_map(|i| self.left_of(i))
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// How far away something is, if the hero can use it from here.
    pub fn reaches(&self, target: Target) -> Option<f32> {
        let (open, reach) = match target {
            Target::Part(i, part) => (!self.markers[i].cleared && self.untried(part), PART_REACH),
            Target::Marker(i) => {
                let marker = &self.markers[i];
                let reach = if marker.is_foe() { 2.2 } else { marker.reach };
                (marker.is_visitable(), reach)
            }
            Target::Bystander(i) => {
                let who = &self.bystanders[i];
                let free = who.after.is_none_or(|first| self.markers[first].cleared);
                (free, who.reach)
            }
        };
        let distance = self.at?.distance(self.position_of(target));
        (open && distance <= reach).then_some(distance)
    }

    /// What the hero can use right now: the nearest thing, or else the nearest of those who only stand there.
    pub fn target(&self) -> Option<Target> {
        let markers = self.markers.iter().enumerate();
        let things = markers.flat_map(|(i, marker)| match marker.kind {
            NodeKind::Puzzle => (0..self.parts.len()).map(|n| Target::Part(i, n)).collect(),
            _ => vec![Target::Marker(i)],
        });
        let bystanders = (0..self.bystanders.len()).map(Target::Bystander);
        let nearest = |things: &mut dyn Iterator<Item = Target>| {
            things
                .filter_map(|thing| Some((self.reaches(thing)?, thing)))
                .min_by(|(a, _), (b, _)| a.total_cmp(b))
                .map(|(_, thing)| thing)
        };
        nearest(&mut { things }).or_else(|| nearest(&mut { bystanders }))
    }

    /// Who the hero is talking to, or the thing in question, if they are still beside each other.
    pub fn partner(&self) -> Option<Vec2> {
        let at = self.position_of(self.used?);
        (self.at?.distance(at) < 3.0).then_some(at)
    }

    /// Where the hero stands, or will stand once he has stepped aside.
    pub fn stands(&self) -> Option<Vec2> {
        self.aside.map(|(spot, _)| spot).or(self.at)
    }

    /// Where to talk from when the hero would hide somebody small from the audience, and where they are.
    pub(super) fn clear_view(
        &self,
        place: &Place,
        is_seen: impl Fn(Vec2) -> bool,
    ) -> Option<(Vec2, Vec2)> {
        let (at, partner) = (self.at?, self.partner()?);
        let low = self.low.iter();
        let (who, tall) = *low
            .filter(|(spot, _)| spot.distance(partner) < 0.6)
            .min_by(|(a, _), (b, _)| a.distance(partner).total_cmp(&b.distance(partner)))?;
        if hides(place, at, who, tall) < 0.3 {
            return None;
        }
        let turns = (1..=15).flat_map(|i| [i, -i]).map(|i| i as f32 * 0.2);
        let mut around = turns.map(|turn| who + Vec2::from_angle(turn).rotate(at - who));
        let good = |spot: &Vec2| {
            self.ground(place).fits(*spot, BODY)
                && hides(place, *spot, who, tall) < 0.05
                && is_seen(*spot)
        };
        Some((around.find(good)?, who))
    }

    pub fn position_of(&self, target: Target) -> Vec2 {
        match target {
            Target::Marker(i) => self.markers[i].at,
            Target::Part(_, part) => self.parts[part],
            Target::Bystander(i) => self.bystanders[i].at,
        }
    }

    /// The nearest thing left to do, or the way out.
    pub fn next_goal(&self) -> Option<(Vec2, Option<Target>)> {
        let at = self.at?;
        let answer = puzzle::riddle(self.map).answer;
        self.markers
            .iter()
            .enumerate()
            .filter(|(_, m)| !m.cleared && !m.kind.optional())
            .filter_map(|(i, m)| match m.kind {
                NodeKind::Puzzle => Some(Target::Part(i, *answer.get(self.touched.len())?)),
                _ => Some(Target::Marker(i)),
            })
            .map(|target| (self.position_of(target), Some(target)))
            .min_by(|(a, _), (b, _)| at.distance_squared(*a).total_cmp(&at.distance_squared(*b)))
            .or(self
                .exit
                .map(|(at, _)| (at, None))
                .filter(|_| self.gate_open()))
    }

    /// The ground between the people who stand on it.
    pub fn ground<'a>(&'a self, place: &'a Place) -> &'a Ground {
        self.ground.as_ref().unwrap_or(&place.ground)
    }

    /// From now on everybody walks around these people.
    pub fn make_room(&mut self, place: &Place, crowd: Vec<(Vec2, f32)>) {
        let mut ground = place.ground.clone();
        for (at, room) in &crowd {
            ground.keep_off(*at, *room);
        }
        (self.crowd, self.ground) = (crowd, Some(ground));
    }

    /// Sets off for a point, to use something there.
    pub fn go(&mut self, place: &Place, to: Vec2, errand: Option<Target>) -> bool {
        let Some(at) = self.at else { return false };
        let Some(mut route) = self.ground(place).path(at, to, BODY) else {
            return false;
        };
        if let Some((errand, from)) = errand.and_then(|e| Some((e, self.talks_from(e)?))) {
            stop_short(at, &mut route, self.position_of(errand), from);
        }
        let long = length_of(at, &route);
        // a finger that leads him along does not make him change his gait with every step
        let runs = self.velocity.length() > WALK * 1.2;
        self.hurries = long > if runs { NEAR * 0.6 } else { NEAR };
        (self.route, self.errand) = (route, errand);
        true
    }

    /// The ground that a press on the picture means: what is seen there. On water, a wall or a roof it means the
    /// nearest to it, as the picture shows it, that no long way round leads to. A hand that `leads` the hero along
    /// never sends him a long way round.
    fn meant(
        &self,
        place: &Place,
        plane: Vec2,
        leads: bool,
        shows: impl Fn(Vec2) -> bool,
    ) -> Option<Vec2> {
        let at = self.at?;
        let ground = self.ground(place);
        let round = |spot: Vec2, walked: f32| walked > at.distance(spot) * 1.5 + 2.5;
        let near = |spot: &Vec2| {
            let way = ground.path(at, *spot, BODY);
            way.is_some_and(|way| !round(*spot, length_of(at, &way)))
        };
        let seen = place.ground_at(plane).filter(|spot| shows(*spot));
        if let Some(spot) = seen.filter(|spot| !leads || near(spot)) {
            return Some(spot);
        }
        let mut best = (f32::MAX, None);
        for (spot, walked) in ground.around(at, if leads { LED } else { f32::MAX }, BODY) {
            let mut away = place.frame.plane(place.stand(spot)).distance(plane);
            if away >= best.0 || round(spot, walked) && (leads || away > BESIDE) {
                continue;
            }
            if !shows(spot) {
                away += HIDDEN;
            }
            if away < best.0 {
                best = (away, Some(spot));
            }
        }
        best.1
    }

    /// Metres between the hero and what he uses. He runs into enemies, and goes right up to a fire.
    fn talks_from(&self, target: Target) -> Option<f32> {
        match target {
            Target::Marker(i) if self.markers[i].is_foe() => None,
            Target::Marker(i) if self.markers[i].kind == NodeKind::Rest => Some(0.2),
            Target::Marker(i) => Some(self.markers[i].reach - 0.2),
            Target::Part(..) => Some(PART_REACH - 0.2),
            Target::Bystander(i) => Some(self.bystanders[i].reach - 0.2),
        }
    }
}

/// Shown over someone or something for a moment.
#[derive(Message, Clone, Debug)]
pub struct Notice {
    pub text: String,
    pub at: Vec2,
    pub colour: Color,
}

impl Notice {
    fn new(text: impl Into<String>, at: Vec2, colour: Color) -> Self {
        Self {
            text: text.into(),
            at,
            colour,
        }
    }
}

/// Something happened that is worth seeing or hearing.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub enum Happening {
    Touched(usize),
    /// The part that was the wrong one.
    Broke(usize),
    Solved,
    Spotted(usize),
    Opened(usize),
    Drank(usize),
    /// The last gate sets off by itself, gives a little to those who push, and is shut a moment later.
    GateComes,
    GateGives,
    GateShuts,
}

/// Rolls what the next stage holds.
pub fn stage_markers(run: &mut RunState, stage: &Stage, rng: &mut Rng) -> Vec<SceneMarker> {
    if run.is_boss_stage() {
        return vec![SceneMarker::new(NodeKind::Boss, "boss", 0)];
    }
    let zone = map_zone(run.journey_map());
    let mut markers = Vec::new();
    let mut foes = stage.foes.iter().copied();
    let mut fights = 0;
    for kind in run.journey_marker_plan().iter().copied() {
        let (spot, content) = match kind {
            NodeKind::Fight | NodeKind::Elite => {
                let foe = foes
                    .next()
                    .unwrap_or_else(|| battle::roll_foe(zone, run.last_foe, rng));
                run.last_foe = Some(foe);
                fights += usize::from(kind == NodeKind::Fight);
                (
                    if kind == NodeKind::Elite {
                        "elite"
                    } else {
                        ["fight1", "fight2"][(fights - 1).min(1)]
                    },
                    foe,
                )
            }
            NodeKind::Event => {
                let fitting = || pick_event(stage.events, &run.seen_events, rng);
                let Some(event) = run.side_story().or_else(fitting) else {
                    continue;
                };
                (stage.event_spot, event)
            }
            NodeKind::Story => (stage.story_spot, run.draw_story()),
            NodeKind::Rest => ("rest", 0),
            NodeKind::Market => ("market", 0),
            _ => continue,
        };
        markers.push(SceneMarker::new(kind, spot, content));
    }
    if stage.puzzle {
        markers.push(SceneMarker::new(NodeKind::Puzzle, puzzle::PARTS[0], 0));
    }
    markers.push(SceneMarker::new(NodeKind::Guide, "guide", 0));
    markers.push(SceneMarker::new(NodeKind::Spring, "spring", 0));
    if rng.chance(0.55) {
        markers.push(SceneMarker::new(NodeKind::Chest, "chest", 0));
    }
    markers
}

/// Builds the next stage into [`RunSceneState`] and enters it.
pub fn advance_stage(
    mut commands: Commands,
    run: Option<ResMut<RunState>>,
    mut stats: ResMut<PlayerStats>,
    mut rng: ResMut<Rng>,
    mut next: ResMut<NextState<AppState>>,
) {
    let Some(mut run) = run else {
        next.set(AppState::Title);
        return;
    };
    if web_runtime::fetch_stage((run.chapter, run.stage), true) != web_runtime::Files::Here {
        return;
    }
    // 贪泉纹的代价：每程入图先失血。
    let toll = run.hex_stage_hp_loss();
    if toll > 0 {
        stats.hp = (stats.hp - toll).max(1);
    }
    run.accept_journey_task();
    let map = run.roll_map();
    let stage = stage_at(run.chapter, run.stage);
    let markers = stage_markers(&mut run, stage, &mut rng);
    commands.insert_resource(RunSceneState::new(map, markers));
    next.set(AppState::RunScene);
}

/// What is told on arrival: how the chapter begins, and what the hero sees here.
pub fn open_journey_intro(
    run: Option<ResMut<RunState>>,
    scene: Option<ResMut<RunSceneState>>,
    mut dialogue: ResMut<RunDialogue>,
) {
    let (Some(mut run), Some(mut scene)) = (run, scene) else {
        return;
    };
    if dialogue.active || scene.intro_shown || !scene.placed {
        return;
    }
    if run.stage == 0 && !run.card_shown {
        run.card_shown = true;
        let card = page::pages(content::CHAPTER_CARDS[run.chapter]);
        dialogue.open(run.chapter_def().title, card);
        return;
    }
    scene.intro_shown = true;
    let beat = run.journey_beat();
    let intro = run.journey_intro();
    let told = [intro.scene_line, intro.party_line].map(Page::new);
    dialogue.open(beat.title, told.into());
}

/// The altar at dusk: whoever kept the party from the red cord has fallen, and it is taken along.
pub fn take_cord(
    run: Option<ResMut<RunState>>,
    scene: Option<Res<RunSceneState>>,
    mut dialogue: ResMut<RunDialogue>,
) {
    let (Some(mut run), Some(scene)) = (run, scene) else {
        return;
    };
    let fallen = |m: &SceneMarker| m.kind == NodeKind::Elite && m.cleared;
    if run.cord_taken
        || (run.chapter, run.stage) != content::CORD_STAGE
        || dialogue.active
        || !scene.placed
        || !scene.markers.iter().any(fallen)
    {
        return;
    }
    run.cord_taken = true;
    dialogue.tell(
        run.journey_beat().title,
        page::pages(content::RED_CORD),
        None,
    );
}

/// The boss has fallen: what became of it is told, then its reward follows. A journey that was left in between
/// goes on here.
pub fn end_chapter(
    run: Option<ResMut<RunState>>,
    scene: Option<Res<RunSceneState>>,
    mut dialogue: ResMut<RunDialogue>,
    mut next: ResMut<NextState<AppState>>,
) {
    let (Some(mut run), Some(scene)) = (run, scene) else {
        return;
    };
    let fallen = |m: &SceneMarker| m.kind == NodeKind::Boss && m.cleared;
    if dialogue.active || !scene.placed || !scene.markers.iter().any(fallen) {
        return;
    }
    let last = run.chapter + 1 == CHAPTER_COUNT;
    if std::mem::take(&mut dialogue.reward_after) {
        if last {
            reward::end_journey(&mut run);
            next.set(AppState::Ending);
        } else {
            run.current_fight = Some(FightRank::Boss);
            next.set(AppState::Reward);
        }
        return;
    }
    let clear = run.chapter_clear_reward();
    let mut after = page::pages(clear.after);
    if last {
        // no reward follows that would say it
        after.push(Page::new(clear.line));
    }
    dialogue.tell(run.journey_beat().title, after, None);
    dialogue.reward_after = true;
}

/// The location under the hero's feet.
#[derive(SystemParam)]
pub struct Footing<'w> {
    scenery: Option<Res<'w, Scenery>>,
    places: Res<'w, Assets<Place>>,
    images: Option<Res<'w, Assets<Image>>>,
}

impl Footing<'_> {
    pub fn place(&self) -> Option<&Place> {
        self.places.get(&self.scenery.as_ref()?.place)
    }

    /// Whether the audience sees somebody this tall there.
    pub fn is_seen(&self, at: Vec2, tall: f32) -> bool {
        let picture = |scenery: &Scenery| self.images.as_ref()?.get(&scenery.height);
        let picture = self.scenery.as_deref().and_then(picture);
        let (Some(picture), Some(place)) = (picture, self.place()) else {
            return true;
        };
        painting::is_seen(painting::hidden(picture, place, at, tall, 0.4))
    }

    /// Whether the picture shows the ground there, and not something firm in front of it.
    fn shows(&self, at: Vec2) -> bool {
        let picture = |scenery: &Scenery| self.images.as_ref()?.get(&scenery.height);
        let picture = self.scenery.as_deref().and_then(picture);
        let (Some(picture), Some(place)) = (picture, self.place()) else {
            return true;
        };
        painting::shows(picture, &place.frame, place.stand(at))
    }
}

/// Everything a used marker can change.
#[derive(SystemParam)]
pub struct Journey<'w, 's> {
    commands: Commands<'w, 's>,
    run: Option<ResMut<'w, RunState>>,
    stats: ResMut<'w, PlayerStats>,
    rng: ResMut<'w, Rng>,
    dialogue: ResMut<'w, RunDialogue>,
    next: ResMut<'w, NextState<AppState>>,
    notices: MessageWriter<'w, Notice>,
    happenings: MessageWriter<'w, Happening>,
}

impl Journey<'_, '_> {
    fn fight(
        &mut self,
        scene: &mut RunSceneState,
        index: usize,
        kind: NodeKind,
        foe: usize,
        opening: Opening,
    ) {
        let Some(run) = &mut self.run else { return };
        let rank = match kind {
            NodeKind::Boss => FightRank::Boss,
            NodeKind::Fight => FightRank::Normal,
            _ => FightRank::Elite,
        };
        scene.battle_marker = Some(index);
        scene.velocity = Vec2::ZERO;
        scene.route.clear();
        run.current_fight = Some(rank);
        self.commands.insert_resource(PendingEncounter {
            zone: map_zone(scene.map),
            kind: encounter_kind_for(run, kind),
            foe,
            opening,
        });
        self.commands.insert_resource(battle_mods_for(run, rank));
        self.next.set(AppState::Battle);
    }
}

/// Finds the stage's spots as soon as the location's file is in.
pub fn place_stage(scene: Option<ResMut<RunSceneState>>, footing: Footing) {
    if let (Some(mut scene), Some(place)) = (scene, footing.place())
        && !scene.placed
    {
        scene.place(place);
    }
}

pub fn walk(
    time: Res<Time>,
    mut intent: ResMut<Intent>,
    scene: Option<ResMut<RunSceneState>>,
    footing: Footing,
    inventory: Res<InventoryOpen>,
    atlas: Res<super::atlas::Atlas>,
    mut journey: Journey,
) {
    let (Some(mut scene), Some(place)) = (scene, footing.place()) else {
        return;
    };
    let scene = &mut *scene;
    if !scene.placed || journey.run.is_none() {
        return;
    }
    if journey.dialogue.active || inventory.0 || atlas.is_open() {
        let run = journey.run.as_deref();
        let camp = run.and_then(|run| Camp::of(run, scene, &journey.dialogue, place));
        let seat = camp.map(|camp| (camp.spots[0].beside, camp.fire));
        if let Some((spot, before)) = seat.or(scene.aside) {
            take_place(scene, place, spot, before, time.delta_secs());
        } else {
            scene.route.clear();
            step(scene, place, Vec2::ZERO, time.delta_secs());
        }
        return;
    }
    scene.aside = None;
    // the face-off is over: the boss fight begins
    if std::mem::take(&mut journey.dialogue.boss_battle_after) {
        let index = scene
            .markers
            .iter()
            .position(|m| m.kind == NodeKind::Boss)
            .unwrap_or(0);
        journey.fight(scene, index, NodeKind::Boss, 0, Opening::Even);
        return;
    }
    let mut used = intent.confirm.then(|| scene.target()).flatten();
    if let Some(dir) = intent.move_dir {
        scene.route.clear();
        scene.errand = None;
        let screen = Vec2::new(dir.x as f32, -dir.y as f32);
        step(
            scene,
            place,
            screen_direction(place, screen) * RUN,
            time.delta_secs(),
        );
    } else if !scene.route.is_empty() {
        used = follow(scene, place, time.delta_secs()).or(used);
    } else {
        step(scene, place, Vec2::ZERO, time.delta_secs());
    }
    intent.clear();
    scene.look_around();
    if let Some(target) = used {
        use_target(scene, target, &mut journey);
        if journey.dialogue.active {
            scene.aside = scene.clear_view(place, |at| footing.is_seen(at, TALL));
        }
        return;
    }
    leave(scene, &mut journey);
}

/// Share of somebody that the hero hides from the audience.
fn hides(place: &Place, hero: Vec2, who: Vec2, tall: f32) -> f32 {
    let body = |at: Vec2, tall: f32| {
        let feet = place.stand(at);
        let (low, high) = (
            place.frame.plane(feet),
            place.frame.plane(feet + Vec3::Y * tall),
        );
        Rect::from_corners(low - Vec2::X * 0.3, high + Vec2::X * 0.3)
    };
    let (hero, who) = (body(hero, TALL), body(who, tall));
    if hero.min.y > who.min.y {
        // he is behind them
        return 0.0;
    }
    hero.intersect(who).size().element_product() / who.size().element_product()
}

/// The hero goes to his place in a talk or at a fire, and turns to what is there.
fn take_place(scene: &mut RunSceneState, place: &Place, spot: Vec2, before: Vec2, dt: f32) {
    let at = scene.at.unwrap_or(spot);
    if scene.route.is_empty() && at.distance(spot) > 0.35 {
        scene.go(place, spot, None);
    }
    if scene.route.is_empty() {
        step(scene, place, Vec2::ZERO, dt);
        scene.facing = turn(scene.facing, (before - at).to_angle(), 5.0, dt);
    } else {
        follow(scene, place, dt);
    }
}

/// One step along the route. Names what the hero set off for as soon as it is within reach.
fn follow(scene: &mut RunSceneState, place: &Place, dt: f32) -> Option<Target> {
    let at = scene.at.unwrap_or_default();
    let (first, end) = (*scene.route.first()?, *scene.route.last()?);
    // whoever turns at a run is carried on, and then a corner may lie behind a wall
    if !scene.ground(place).clear_line(at, first, SLIM)
        && let Some(route) = scene.ground(place).path(at, end, BODY)
    {
        scene.route = route;
    }
    let corner = *scene.route.first()?;
    let way = corner - at;
    let last = scene.route.len() == 1;
    let gait = if scene.hurries { RUN } else { WALK };
    // the last step brings him to a stand
    let left = length_of(at, &scene.route);
    let speed = gait.min((SURGE * left).sqrt() + 0.25);
    // at a run he turns in a bow: he slows down for a corner beside him, or he would circle around it
    let (runs, to) = (scene.velocity.normalize_or_zero(), way.normalize_or_zero());
    let aside = if runs.dot(to) < 0.0 {
        1.0
    } else {
        runs.perp_dot(to).abs().max(0.01)
    };
    let speed = speed.min(TURNS * 0.5 * way.length() / aside);
    let before = scene.at;
    step(scene, place, to * speed, dt);
    let left = corner - scene.at.unwrap_or_default();
    let stuck = before == scene.at;
    if left.length() < 0.12 || left.dot(way) <= 0.0 || stuck {
        scene.route.remove(0);
    }
    let there = scene
        .errand
        .filter(|errand| scene.reaches(*errand).is_some());
    let runs_into = |errand: &Target| scene.talks_from(*errand).is_none();
    if scene.route.is_empty() || last && there.as_ref().is_some_and(runs_into) {
        scene.route.clear();
        scene.errand = None;
        return there;
    }
    None
}

fn screen_direction(place: &Place, screen: Vec2) -> Vec2 {
    place.frame.ground_direction(screen)
}

/// Lets the last leg of a way end `far` from somebody instead of in them.
fn stop_short(from: Vec2, route: &mut [Vec2], of: Vec2, far: f32) {
    let last = route.len().checked_sub(2).map_or(from, |i| route[i]);
    if let Some(end) = route.last_mut() {
        let mut spots = (0..=40).map(|i| last.lerp(*end, i as f32 / 40.0));
        *end = spots.find(|spot| spot.distance(of) <= far).unwrap_or(*end);
    }
}

/// Metres from a point along the corners of a way to its end.
fn length_of(from: Vec2, route: &[Vec2]) -> f32 {
    let starts = std::iter::once(&from).chain(route);
    starts.zip(route).map(|(a, b)| a.distance(*b)).sum()
}

/// One step of the hero. He turns at once, but gets going and stops within a stride.
fn step(scene: &mut RunSceneState, place: &Place, wanted: Vec2, dt: f32) {
    let Some(at) = scene.at else { return };
    let speed = scene.velocity.length();
    let speed = (wanted.length()).clamp(speed - SURGE * dt, speed + SURGE * dt);
    let before = scene.velocity.normalize_or_zero();
    let ahead = wanted.normalize_or(before);
    let gain = 1.0 - (-TURNS * dt).exp();
    scene.velocity = before.lerp(ahead, gain).normalize_or(ahead) * speed;
    if speed < 0.1 && wanted == Vec2::ZERO {
        scene.velocity = Vec2::ZERO;
        return;
    }
    let to = scene.ground(place).slide(at, scene.velocity * dt, SLIM);
    if wanted != Vec2::ZERO {
        scene.facing = turn(scene.facing, wanted.to_angle(), 13.0, dt);
    }
    // running against a wall is standing
    if dt > 0.0 && (to - at).length() < scene.velocity.length() * dt * 0.15 {
        scene.velocity *= 0.5;
    }
    scene.at = Some(to);
}

pub fn turn(from: f32, to: f32, rate: f32, dt: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let d = (to - from + PI).rem_euclid(TAU) - PI;
    (from + d * (1.0 - (-rate * dt).exp()) + PI).rem_euclid(TAU) - PI
}

fn leave(scene: &mut RunSceneState, journey: &mut Journey) {
    let (Some(at), Some((exit, reach)), Some(run)) = (scene.at, scene.exit, &mut journey.run)
    else {
        return;
    };
    let here = at.distance(exit) <= reach;
    let arrived = here && !scene.at_exit;
    scene.at_exit = here;
    let Some(way) = run.journey_beat().way.as_ref().filter(|_| here) else {
        return;
    };
    if scene.gate_open() {
        run.complete_journey_task();
        run.stage += 1;
        journey.next.set(AppState::NodeMap);
    } else if arrived {
        let text = format!("{}\n{}", way.shut, scene.left_to_do());
        journey
            .notices
            .write(Notice::new(text, at, crate::game::ui::GOLD_BRIGHT));
    }
}

fn use_target(scene: &mut RunSceneState, target: Target, journey: &mut Journey) {
    scene.used = Some(target);
    scene.route.clear();
    let index = match target {
        Target::Marker(index) => index,
        Target::Part(marker, part) => return touch_part(scene, marker, part, journey),
        Target::Bystander(who) => return chat(scene, who, journey),
    };
    let at = scene.at.unwrap_or_default();
    scene.velocity = scene.velocity.clamp_length_max(WALK);
    let marker = scene.markers[index].clone();
    let there = marker.seat.map_or(marker.at, |(seat, _)| seat);
    if there.distance(at) > 0.2 {
        scene.facing = (there - at).to_angle();
    }
    let kind = marker.kind;
    match kind {
        NodeKind::Fight | NodeKind::Elite => {
            let opening = if marker.watch.alert < 1.0 {
                Opening::Ambush
            } else {
                Opening::Even
            };
            journey.fight(scene, index, kind, marker.content, opening);
            return;
        }
        NodeKind::Boss => {
            let Some(run) = &journey.run else { return };
            if run.lost_here > 0 {
                // he has heard it
                journey.fight(scene, index, kind, 0, Opening::Even);
                return;
            }
            let (title, lines) = content::boss_taunt(run.boss, run.heart_leads());
            journey.dialogue.tell(title, page::pages(lines), None);
            journey.dialogue.boss_battle_after = true;
            return;
        }
        NodeKind::Chest => {
            // one chest in five bites, and one that has bitten stays a mimic until it is beaten
            let known = scene.mimic_awake;
            let roll = if known { 0.0 } else { journey.rng.unit() };
            if roll < 0.20 {
                scene.mimic_awake = true;
                let foe = battle::roll_foe(map_zone(scene.map), None, &mut journey.rng);
                let wary = journey
                    .run
                    .as_ref()
                    .is_some_and(|run| run.hex_never_caught());
                let opening = Opening::Chest {
                    bites: !known && !wary,
                };
                journey.fight(scene, index, NodeKind::Chest, foe, opening);
                return;
            }
            journey.happenings.write(Happening::Opened(index));
            open_chest(roll, journey);
        }
        _ => {}
    }
    scene.markers[index].cleared = true;
    let Some(run) = &mut journey.run else { return };
    let dialogue = &mut journey.dialogue;
    match kind {
        NodeKind::Event => {
            run.see_event(marker.content);
            dialogue.open_event(marker.content, run);
        }
        NodeKind::Story => dialogue.open_story(run.chapter, marker.content),
        NodeKind::Rest => dialogue.open_rest(run),
        NodeKind::Market => dialogue.open_market(run),
        NodeKind::Guide => talk_to_guide(scene, run, dialogue),
        NodeKind::Spring => {
            let part = if run.hex_spring_halved() { 10 } else { 20 };
            let stats = &mut journey.stats;
            let heal = (stats.max_hp * part / 100)
                .min(stats.max_hp - stats.hp)
                .max(0);
            stats.hp += heal;
            // it stays for somebody who needs it
            scene.markers[index].cleared = heal > 0;
            let said = if heal > 0 {
                journey.happenings.write(Happening::Drank(index));
                format!("清水入喉，气血 +{heal}")
            } else {
                "水很清，眼下还用不着喝。".into()
            };
            let notice = Notice::new(said, at, crate::game::ui::JADE);
            journey.notices.write(notice);
        }
        _ => {}
    }
    if matches!(
        kind,
        NodeKind::Event | NodeKind::Story | NodeKind::Rest | NodeKind::Market
    ) {
        dialogue.heed_known_arts(run);
        dialogue.pending_commission = Some((scene.map, kind));
    }
}

fn open_chest(roll: f32, journey: &mut Journey) {
    let Some(run) = &mut journey.run else { return };
    let (line, effect) = if roll < 0.35 {
        ("箱盖一开，灵光扑面而来。", content::Effect::RandomRelic)
    } else if roll < 0.60 {
        ("箱中静静躺着一瓶灵药。", content::Effect::GainPotions(1))
    } else {
        let gold = journey.rng.range(30, 80) as u32;
        ("箱底散着一把铜钱。", content::Effect::GainGold(gold))
    };
    let gains = narrative::apply_effect(effect, &mut journey.stats, run, &mut journey.rng);
    journey.dialogue.tell(
        "宝箱",
        vec![Page::new(line).with(gains)],
        Some("events/chest.webp".into()),
    );
}

fn chat(scene: &mut RunSceneState, who: usize, journey: &mut Journey) {
    let who = &scene.bystanders[who];
    if let Some(at) = scene.at.filter(|at| at.distance(who.at) > 0.2) {
        scene.facing = (who.at - at).to_angle();
    }
    scene.velocity = scene.velocity.clamp_length_max(WALK);
    let Some((_, name)) = &who.says.who else {
        return;
    };
    journey.dialogue.tell(name, vec![who.says.clone()], None);
}

fn talk_to_guide(scene: &RunSceneState, run: &RunState, dialogue: &mut RunDialogue) {
    let free = run.errand_taken().is_none() && !run.is_route_commission_completed();
    match commission::route_commission_target(scene).filter(|_| free) {
        Some(target) => dialogue.open_errand(scene.map, target, run),
        None => dialogue.tell(
            page::name_of(guide_actor(scene.map)),
            commission::small_talk(run, scene.map),
            None,
        ),
    }
}

fn touch_part(scene: &mut RunSceneState, marker: usize, part: usize, journey: &mut Journey) {
    let Some(run) = &mut journey.run else { return };
    let riddle = puzzle::riddle(scene.map);
    // reading the clues comes first
    if scene.markers[marker].content == 0 {
        scene.markers[marker].content = 1;
        journey.dialogue.tell(
            riddle.title,
            riddle.clues.iter().map(Page::new).collect(),
            Some(format!("ui/cards/{}.webp", riddle.picture)),
        );
        return;
    }
    let at = scene.parts[part];
    match puzzle::touch(&riddle, &mut scene.touched, part) {
        puzzle::Step::Held => {
            journey.happenings.write(Happening::Touched(part));
            let (done, all) = (scene.touched.len(), riddle.answer.len());
            journey.notices.write(Notice::new(
                format!("{}亮了，{done}/{all}", riddle.parts[part]),
                at,
                crate::game::ui::JADE,
            ));
        }
        puzzle::Step::Broken => {
            run.puzzle_mistakes += 1;
            if riddle.answer.len() == 1 {
                scene.refused.push(part);
            }
            let hint = riddle.hints[scene.mistakes.min(1)];
            scene.mistakes += 1;
            journey.happenings.write(Happening::Broke(part));
            journey
                .notices
                .write(Notice::new(hint, at, crate::game::ui::CORAL));
        }
        puzzle::Step::Solved => {
            scene.markers[marker].cleared = true;
            journey.happenings.write(Happening::Touched(part));
            journey.happenings.write(Happening::Solved);
            let stats = &mut journey.stats;
            let gains = puzzle::grant_reward(stats, run, &mut journey.rng, scene.map);
            let mut told = vec![Page::new(riddle.solved).with(gains)];
            told.extend(commission::thanks(stats, run, scene.map, NodeKind::Puzzle));
            // the picture of the clues shows how it was before: now one looks at the place itself
            journey.dialogue.tell(riddle.title, told, None);
        }
    }
}

/// Enemies pace around their post, notice the hero, give chase and give up.
pub fn watch(
    time: Res<Time>,
    scene: Option<ResMut<RunSceneState>>,
    footing: Footing,
    inventory: Res<InventoryOpen>,
    atlas: Res<super::atlas::Atlas>,
    state: Res<State<AppState>>,
    mut journey: Journey,
) {
    let (Some(mut scene), Some(place), Some(run)) = (scene, footing.place(), &journey.run) else {
        return;
    };
    let scene = &mut *scene;
    let (Some(hero), true) = (scene.at, scene.placed) else {
        return;
    };
    let busy =
        journey.dialogue.active || inventory.0 || atlas.is_open() || scene.battle_marker.is_some();
    if busy || *state.get() != AppState::RunScene {
        for marker in &mut scene.markers {
            marker.watch.pace = 0.0;
        }
        return;
    }
    let dt = time.delta_secs();
    let sight = SIGHT * run.stealth();
    // the first enemy of a journey waits to be met
    let timid = (run.chapter, run.stage) == (0, 0);
    // whoever has lost to it wakes up in front of it, and is ready
    let steady = run.hex_never_caught() || run.lost_here > 0;
    let mut caught = None;
    for (index, marker) in scene
        .markers
        .iter_mut()
        .enumerate()
        .filter(|(_, m)| m.is_foe() && !m.cleared)
    {
        let to_hero = hero - marker.at;
        let distance = to_hero.length();
        let w = &mut marker.watch;
        w.clock += dt;
        w.calm = (w.calm - dt).max(0.0);
        let ahead = Vec2::from_angle(marker.facing).dot(to_hero.normalize_or_zero());
        let range = if w.chasing {
            LEASH
        } else if ahead > -0.2 {
            sight
        } else {
            sight * 0.5
        };
        let sees =
            w.calm <= 0.0 && distance < range && place.ground.clear_line(marker.at, hero, 0.05);
        let was = w.alert;
        w.alert = (w.alert + if sees { dt / 0.7 } else { -dt / 1.6 }).clamp(0.0, 1.0);
        if w.alert >= 1.0 && was < 1.0 {
            journey.happenings.write(Happening::Spotted(index));
        }
        w.chasing = !timid
            && (w.alert >= 1.0 || (w.chasing && w.alert > 0.0))
            && marker.at.distance(marker.home) < LEASH;
        let (goal, speed) = if w.chasing {
            (Some(hero), CHASE)
        } else if marker.at.distance(marker.home) > 2.4 {
            (Some(marker.home), PATROL * 1.8)
        } else if w.alert > 0.0 || timid {
            (None, 0.0)
        } else {
            // out, look around, back, look around
            let phase = (w.clock / 3.4) as u32 % 4;
            let out = Vec2::from_angle(marker.home.x * 3.1 + (w.clock / 13.6).floor() * 2.2) * 1.7;
            match phase {
                0 => (Some(marker.home + out), PATROL),
                2 => (Some(marker.home), PATROL),
                _ => (None, 0.0),
            }
        };
        let before = marker.at;
        if let Some(goal) = goal.filter(|g| g.distance(marker.at) > 0.15) {
            let way = (goal - marker.at).normalize_or_zero();
            marker.at = place.ground.slide(marker.at, way * speed * dt, 0.4);
            marker.facing = turn(marker.facing, way.to_angle(), 7.0, dt);
        } else if w.alert > 0.0 {
            marker.facing = turn(marker.facing, to_hero.to_angle(), 6.0, dt);
        }
        w.pace = if dt > 0.0 {
            before.distance(marker.at) / dt
        } else {
            0.0
        };
        if w.chasing && distance < 1.0 {
            caught = Some((index, marker.kind, marker.content));
        }
    }
    if let Some((index, kind, foe)) = caught {
        let opening = if steady {
            Opening::Even
        } else {
            Opening::Caught
        };
        journey.fight(scene, index, kind, foe, opening);
    }
}

/// A finger or mouse button that stays down on the ground leads the hero along.
#[derive(Clone, Copy)]
pub struct Lead {
    from: Vec2,
    /// When to look again where it points.
    next: f32,
    /// Where it has sent him, and from which point of the screen.
    sent: Option<(Vec2, Vec2)>,
    /// The point of the picture that it was on at the last look.
    looked: Option<Vec2>,
}

impl Lead {
    /// A tap is over sooner than this.
    const HOLD: f32 = 0.25;
    const AGAIN: f32 = 0.1;
    /// Further than a finger trembles.
    const DRAG: f32 = 24.0;
    /// Up to here it rests.
    const REST: f32 = 12.0;
    /// So many metres further on are worth another way.
    const FURTHER: f32 = 0.3;

    fn new(from: Vec2, now: f32) -> Self {
        Self {
            from,
            next: now + Self::HOLD,
            sent: None,
            looked: None,
        }
    }

    /// Sends the hero to the ground that is meant by pressing the screen at `cursor`, which is `plane` in the picture;
    /// `fresh` when the press has just begun. Says where he goes, if that is somewhere else than before.
    fn sends(
        &mut self,
        scene: &mut RunSceneState,
        place: &Place,
        (cursor, plane): (Vec2, Vec2),
        fresh: bool,
        shows: impl Fn(Vec2) -> bool,
    ) -> Option<Vec2> {
        let still = self.looked.is_some_and(|last| last.distance(plane) < 0.05);
        self.looked = Some(plane);
        if still && !fresh && scene.route.is_empty() {
            return None;
        }
        let at = scene.at?;
        let goal = scene.meant(place, plane, !fresh, shows)?;
        let before = scene.route.clone();
        if !scene.go(place, goal, None) {
            return None;
        }
        // while it rests he only goes further the way it points and does not turn round, and so he never runs to and
        // fro before water or a wall
        let picture = |spot: Vec2| place.frame.plane(place.stand(spot));
        let way = (plane - picture(at)).normalize_or_zero();
        let further = |last: Vec2| (picture(goal) - picture(last)).dot(way) > Self::FURTHER;
        let back = |first: &Vec2| (*first - at).dot(scene.velocity) < 0.0;
        if let Some((last, from)) = self.sent
            && cursor.distance(from) < Self::REST
            && (!further(last) || scene.route.first().is_some_and(back))
        {
            scene.route = before;
            return None;
        }
        self.sent = Some((goal, cursor));
        Some(goal)
    }

    /// Whether the hero turns to where it points now. On an errand he does so only when it moves away.
    fn turns(&mut self, to: Vec2, now: f32, errand: bool) -> bool {
        let due = now >= self.next && !(errand && to.distance(self.from) < Self::DRAG);
        if due {
            self.next = now + Self::AGAIN;
        }
        due
    }
}

/// Where a finger or the mouse is, in the window's own units.
#[derive(SystemParam)]
pub(super) struct Hand<'w, 's> {
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
    touches: Option<Res<'w, Touches>>,
    windows: Query<'w, 's, &'static Window>,
}

impl Hand<'_, '_> {
    fn tap(&self) -> Option<Vec2> {
        let mut fingers = self.touches.iter().flat_map(|t| t.iter_just_pressed());
        let finger = fingers.next().map(|t| t.position());
        finger.or_else(|| self.mouse(ButtonInput::just_pressed))
    }

    fn down(&self) -> Option<Vec2> {
        let mut fingers = self.touches.iter().flat_map(|t| t.iter());
        let finger = fingers.next().map(|t| t.position());
        finger.or_else(|| self.mouse(ButtonInput::pressed))
    }

    fn mouse(&self, on: fn(&ButtonInput<MouseButton>, MouseButton) -> bool) -> Option<Vec2> {
        let mouse = self.mouse.as_ref()?;
        let window = self.windows.iter().next()?;
        on(mouse, MouseButton::Left)
            .then(|| window.cursor_position())
            .flatten()
    }

    /// Real pixels to one unit.
    fn scale(&self) -> f32 {
        self.windows.iter().next().map_or(1.0, Window::scale_factor)
    }
}

/// Clicking or tapping the ground walks there, holding on leads along; on something usable or its badge, uses it.
pub(super) fn point(
    time: Res<Time>,
    hand: Hand,
    signs: super::hud::Signs,
    buttons: Query<&Interaction>,
    scene: Option<ResMut<RunSceneState>>,
    footing: Footing,
    camera: Query<(&Camera, &Transform), With<super::super::world::PlaceCamera>>,
    dialogue: Res<RunDialogue>,
    inventory: Res<InventoryOpen>,
    atlas: Res<super::atlas::Atlas>,
    prompts: Query<&Interaction, (With<super::hud::Prompt>, Changed<Interaction>)>,
    leads: Query<(&Interaction, &super::hud::Leads), Changed<Interaction>>,
    mut intent: ResMut<Intent>,
    mut pointed: MessageWriter<Pointed>,
    mut lead: Local<Option<Lead>>,
) {
    let (Some(mut scene), Some(place)) = (scene, footing.place()) else {
        return;
    };
    if prompts.iter().any(|i| *i == Interaction::Pressed) {
        intent.confirm = true;
    }
    let asked = leads.iter().find(|(i, _)| **i == Interaction::Pressed);
    if let Some(thing) = asked.and_then(|(_, leads)| scene.nearest(leads.0)) {
        let goal = scene.position_of(thing);
        if scene.go(place, goal, Some(thing)) {
            pointed.write(Pointed(place.stand(goal)));
        }
    }
    let (tap, down) = (hand.tap(), hand.down());
    let busy = dialogue.active
        || inventory.0
        || atlas.is_open()
        || buttons.iter().any(|i| *i != Interaction::None);
    let Some(cursor) = tap.or(down).filter(|_| !busy) else {
        *lead = None;
        return;
    };
    let now = time.elapsed_secs();
    if tap.is_some() {
        *lead = Some(Lead::new(cursor, now));
    } else if !lead
        .as_mut()
        .is_some_and(|lead| lead.turns(cursor, now, scene.errand.is_some()))
    {
        return;
    }
    let Ok((camera, transform)) = camera.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(&GlobalTransform::from(*transform), cursor) else {
        return;
    };
    let plane = place.frame.plane(ray.origin);
    let near = |p: Vec2| {
        // people are taller than wide, so the click may land above their feet
        let foot = place.frame.plane(place.stand(p));
        let d = plane - foot;
        d.x.abs() < 0.7 && (-0.5..2.0).contains(&d.y)
    };
    let mut errand = None;
    for (i, marker) in scene
        .markers
        .iter()
        .enumerate()
        .filter(|(_, m)| tap.is_some() && m.is_visitable())
    {
        if marker.kind == NodeKind::Puzzle {
            errand = (0..scene.parts.len())
                .find(|p| scene.untried(*p) && near(scene.parts[*p]))
                .map(|p| Target::Part(i, p))
                .or(errand);
        } else if near(marker.at) {
            errand = Some(Target::Marker(i));
        }
    }
    let by = |i: &usize| {
        let who = &scene.bystanders[*i];
        near(who.at) && who.after.is_none_or(|first| scene.markers[first].cleared)
    };
    let mut others = (0..scene.bystanders.len()).filter(|_| tap.is_some());
    let sign = tap.and_then(|_| signs.at(cursor * hand.scale()));
    let sign = sign.filter(|thing| match thing {
        Target::Part(_, part) => scene.untried(*part),
        _ => true,
    });
    let errand = sign
        .or(errand)
        .or_else(|| others.find(by).map(Target::Bystander));
    if let Some(errand) = errand {
        let goal = scene.position_of(errand);
        if scene.go(place, goal, Some(errand)) {
            pointed.write(Pointed(place.stand(goal)));
        }
    } else if let Some(lead) = lead.as_mut() {
        let shows = |spot| footing.shows(spot);
        let sent = lead.sends(&mut scene, place, (cursor, plane), tap.is_some(), shows);
        if let Some(goal) = sent.filter(|_| tap.is_some()) {
            let end = scene.route.last().copied().unwrap_or(goal);
            pointed.write(Pointed(place.stand(end)));
        }
    }
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;
