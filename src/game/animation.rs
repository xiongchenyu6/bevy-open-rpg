use bevy::prelude::*;

use super::quest::Companion;
use super::state::AppState;

#[derive(Clone)]
struct AtlasClipAsset {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}

#[derive(Resource, Clone)]
pub struct AnimationAssets {
    hero_idle: AtlasClipAsset,
    hero_walk: AtlasClipAsset,
    hero_attack: AtlasClipAsset,
    linger: AtlasClipAsset,
    yueheng: AtlasClipAsset,
    nanyao: AtlasClipAsset,
    monster: AtlasClipAsset,
    skill_vfx: AtlasClipAsset,
}

impl AnimationAssets {
    /// Dummy visual handles for CPU-only gameplay integration tests.
    #[cfg(test)]
    pub(crate) fn simulation() -> Self {
        let clip = AtlasClipAsset {
            image: Handle::default(),
            layout: Handle::default(),
        };
        Self {
            hero_idle: clip.clone(),
            hero_walk: clip.clone(),
            hero_attack: clip.clone(),
            linger: clip.clone(),
            yueheng: clip.clone(),
            nanyao: clip.clone(),
            monster: clip.clone(),
            skill_vfx: clip,
        }
    }

    pub fn load(assets: &AssetServer, layouts: &mut Assets<TextureAtlasLayout>) -> Self {
        let actor_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(256),
            4,
            6,
            None,
            None,
        ));
        Self {
            hero_idle: AtlasClipAsset {
                image: assets.load("actors/hero-motion.png"),
                layout: actor_layout.clone(),
            },
            hero_walk: AtlasClipAsset {
                image: assets.load("actors/hero-motion.png"),
                layout: actor_layout.clone(),
            },
            hero_attack: AtlasClipAsset {
                image: assets.load("actors/hero-motion.png"),
                layout: actor_layout.clone(),
            },
            linger: AtlasClipAsset {
                image: assets.load("actors/linger-motion.png"),
                layout: actor_layout.clone(),
            },
            yueheng: AtlasClipAsset {
                image: assets.load("actors/yueheng-motion.png"),
                layout: actor_layout.clone(),
            },
            nanyao: AtlasClipAsset {
                image: assets.load("actors/nanyao-motion.png"),
                layout: actor_layout,
            },
            monster: AtlasClipAsset {
                image: assets.load("actors/monster-actions-sheet.png"),
                layout: layouts.add(TextureAtlasLayout::from_grid(
                    UVec2::splat(512),
                    8,
                    4,
                    None,
                    None,
                )),
            },
            skill_vfx: AtlasClipAsset {
                image: assets.load("effects/skill-vfx-sheet.png"),
                layout: layouts.add(TextureAtlasLayout::from_grid(
                    UVec2::splat(512),
                    4,
                    1,
                    None,
                    None,
                )),
            },
        }
    }

    fn companion_asset(&self, companion: Companion) -> &AtlasClipAsset {
        match companion {
            Companion::Linger => &self.linger,
            Companion::SwordSister => &self.yueheng,
            Companion::SpiritWitch => &self.nanyao,
        }
    }

    fn asset(&self, clip: AnimationClip) -> &AtlasClipAsset {
        match clip {
            AnimationClip::HeroIdle => &self.hero_idle,
            AnimationClip::HeroWalk => &self.hero_walk,
            AnimationClip::HeroAttack => &self.hero_attack,
            AnimationClip::CompanionIdle(c)
            | AnimationClip::CompanionWalk(c)
            | AnimationClip::CompanionAction(c) => self.companion_asset(c),
            AnimationClip::MonsterIdle | AnimationClip::MonsterAttack => &self.monster,
            AnimationClip::SkillImpact => &self.skill_vfx,
        }
    }

    pub fn sprite(&self, clip: AnimationClip, size: Vec2) -> Sprite {
        let asset = self.asset(clip);
        Sprite {
            image: asset.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: asset.layout.clone(),
                index: clip.first_frame(),
            }),
            custom_size: Some(size),
            ..default()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationClip {
    HeroIdle,
    HeroWalk,
    HeroAttack,
    CompanionIdle(Companion),
    CompanionWalk(Companion),
    CompanionAction(Companion),
    MonsterIdle,
    MonsterAttack,
    SkillImpact,
}

impl AnimationClip {
    fn first_frame(self) -> usize {
        match self {
            Self::HeroIdle | Self::CompanionIdle(_) | Self::MonsterIdle | Self::SkillImpact => 0,
            Self::HeroWalk | Self::CompanionWalk(_) => 8,
            Self::HeroAttack | Self::CompanionAction(_) | Self::MonsterAttack => 16,
        }
    }

    fn frame_count(self) -> usize {
        match self {
            Self::HeroIdle
            | Self::HeroWalk
            | Self::HeroAttack
            | Self::CompanionIdle(_)
            | Self::CompanionWalk(_)
            | Self::CompanionAction(_)
            | Self::MonsterIdle
            | Self::MonsterAttack => 8,
            Self::SkillImpact => 4,
        }
    }

    pub fn frame_duration(self, frame: usize) -> f32 {
        let idx = frame % self.frame_count();
        match self {
            // Non-uniform martial keyframe cadence:
            // quick drop -> tense coil -> shoulder poise -> 42ms whip slash -> 115ms impact hold -> ease-out settle
            Self::HeroAttack | Self::CompanionAction(_) | Self::MonsterAttack => {
                const ACTION_BEATS: [f32; 8] =
                    [0.055, 0.095, 0.075, 0.042, 0.115, 0.085, 0.095, 0.105];
                ACTION_BEATS[idx]
            }
            // Crisp contact/passing frames with natural knee-bend cushion on down/up beats
            Self::HeroWalk | Self::CompanionWalk(_) => {
                const WALK_BEATS: [f32; 8] =
                    [0.078, 0.090, 0.076, 0.089, 0.078, 0.090, 0.076, 0.089];
                WALK_BEATS[idx]
            }
            // Organic breathing holds at inhale/exhale peaks instead of robotic metronome ticks
            Self::HeroIdle | Self::CompanionIdle(_) | Self::MonsterIdle => {
                const IDLE_BEATS: [f32; 8] =
                    [0.185, 0.150, 0.145, 0.185, 0.185, 0.150, 0.145, 0.185];
                IDLE_BEATS[idx]
            }
            Self::SkillImpact => 1.0 / 14.0,
        }
    }

    pub fn duration(self) -> f32 {
        (0..self.frame_count())
            .map(|f| self.frame_duration(f))
            .sum()
    }

    fn is_walk(self) -> bool {
        matches!(self, Self::HeroWalk | Self::CompanionWalk(_))
    }
}

#[derive(Component)]
pub struct SpriteAnimation {
    clip: AnimationClip,
    frame: usize,
    elapsed: f32,
    repeat: bool,
    walk_resume_frame: usize,
}

impl SpriteAnimation {
    pub fn new(clip: AnimationClip) -> Self {
        Self {
            clip,
            frame: 0,
            elapsed: 0.0,
            repeat: true,
            walk_resume_frame: 0,
        }
    }

    pub fn once(clip: AnimationClip) -> Self {
        Self {
            clip,
            frame: 0,
            elapsed: 0.0,
            repeat: false,
            walk_resume_frame: 0,
        }
    }

    /// Holds the first frame for `secs` before the clip starts playing.
    pub fn delayed(mut self, secs: f32) -> Self {
        self.elapsed = -secs;
        self
    }
}

/// Seconds of this frame during which sprite clips stand still. Combat
/// hit-stop writes it so attack and impact frames freeze with the blow.
#[derive(Resource, Default)]
pub struct AnimationHold(pub f32);

/// Sprite clip and bobbing updates; order hold writers before this set.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct AnimationSystems;

#[derive(Component)]
pub struct Bobbing {
    base_y: f32,
    amplitude: f32,
    speed: f32,
    phase: f32,
}

impl Bobbing {
    pub fn new(base_y: f32, amplitude: f32, speed: f32, phase: f32) -> Self {
        Self {
            base_y,
            amplitude,
            speed,
            phase,
        }
    }
}

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AnimationHold>().add_systems(
            Update,
            (tick_sprite_animations, update_bobbing).in_set(AnimationSystems),
        );
    }
}

pub fn spawn_animated_sprite(
    commands: &mut Commands,
    assets: &AnimationAssets,
    clip: AnimationClip,
    pos: Vec3,
    size: Vec2,
    exit_state: AppState,
) -> Entity {
    commands
        .spawn((
            assets.sprite(clip, size),
            SpriteAnimation::new(clip),
            Transform::from_translation(pos),
            DespawnOnExit(exit_state),
        ))
        .id()
}

pub fn set_clip(
    assets: &AnimationAssets,
    sprite: &mut Sprite,
    animation: &mut SpriteAnimation,
    clip: AnimationClip,
) {
    if animation.clip == clip {
        return;
    }

    if animation.clip.is_walk() && !clip.is_walk() {
        animation.walk_resume_frame = (animation.frame + 1) % animation.clip.frame_count();
    }

    let start_frame = if clip.is_walk() {
        animation.walk_resume_frame % clip.frame_count()
    } else {
        0
    };

    let asset = assets.asset(clip);
    animation.clip = clip;
    animation.frame = start_frame;
    animation.elapsed = 0.0;
    animation.repeat = !matches!(
        clip,
        AnimationClip::HeroAttack
            | AnimationClip::CompanionAction(_)
            | AnimationClip::MonsterAttack
    );
    sprite.image = asset.image.clone();
    sprite.texture_atlas = Some(TextureAtlas {
        layout: asset.layout.clone(),
        index: clip.first_frame() + start_frame,
    });
}

/// Locks an action clip directly to an explicit choreography keyframe so combat lunges,
/// contact flashes, and recovery hops never desync from `phase_progress`.
pub fn set_phase_frame(
    assets: &AnimationAssets,
    sprite: &mut Sprite,
    animation: &mut SpriteAnimation,
    clip: AnimationClip,
    frame: usize,
) {
    let clamped = frame.min(clip.frame_count().saturating_sub(1));
    let asset = assets.asset(clip);
    if animation.clip != clip {
        if animation.clip.is_walk() {
            animation.walk_resume_frame = (animation.frame + 1) % animation.clip.frame_count();
        }
        sprite.image = asset.image.clone();
    }
    animation.clip = clip;
    animation.frame = clamped;
    animation.elapsed = -1.0;
    animation.repeat = false;
    sprite.texture_atlas = Some(TextureAtlas {
        layout: asset.layout.clone(),
        index: clip.first_frame() + clamped,
    });
}

fn tick_sprite_animations(
    time: Res<Time>,
    hold: Res<AnimationHold>,
    mut query: Query<(&mut SpriteAnimation, &mut Sprite)>,
) {
    let dt = (time.delta_secs() - hold.0).max(0.0);
    for (mut animation, mut sprite) in &mut query {
        animation.elapsed += dt;
        if animation.elapsed < 0.0 {
            continue;
        }

        let frame_count = animation.clip.frame_count();
        let mut advanced = false;
        loop {
            let frame_time = animation.clip.frame_duration(animation.frame);
            if animation.elapsed < frame_time {
                break;
            }
            animation.elapsed -= frame_time;
            advanced = true;
            if animation.frame + 1 < frame_count {
                animation.frame += 1;
            } else if animation.repeat {
                animation.frame = 0;
            } else {
                animation.frame = frame_count - 1;
                animation.elapsed = 0.0;
                break;
            }
        }

        if advanced && let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = animation.clip.first_frame() + animation.frame;
        }
    }
}

fn update_bobbing(time: Res<Time>, mut query: Query<(&Bobbing, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (bobbing, mut transform) in &mut query {
        transform.translation.y =
            bobbing.base_y + (t * bobbing.speed + bobbing.phase).sin() * bobbing.amplitude;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_clips_use_snappy_whip_and_impact_hold_cadence() {
        let whip = AnimationClip::HeroAttack.frame_duration(3);
        let impact_hold = AnimationClip::HeroAttack.frame_duration(4);
        assert!(whip < 0.05, "strike whip frame must snap quickly: {whip}");
        assert!(
            impact_hold > whip * 2.2,
            "impact frame must hold longer than whip frame: {impact_hold} vs {whip}"
        );
        assert!((AnimationClip::HeroAttack.duration() - 0.667).abs() < 0.02);
    }

    #[test]
    fn walk_to_idle_to_walk_preserves_alternating_stride_phase() {
        let assets = AnimationAssets::simulation();
        let mut sprite = assets.sprite(AnimationClip::HeroWalk, Vec2::splat(72.0));
        let mut anim = SpriteAnimation::new(AnimationClip::HeroWalk);
        anim.frame = 3;
        set_clip(&assets, &mut sprite, &mut anim, AnimationClip::HeroIdle);
        set_clip(&assets, &mut sprite, &mut anim, AnimationClip::HeroWalk);
        assert_eq!(anim.frame, 4);
        assert_eq!(sprite.texture_atlas.as_ref().unwrap().index, 8 + 4);
    }

    #[test]
    fn set_phase_frame_locks_exact_action_cell() {
        let assets = AnimationAssets::simulation();
        let mut sprite = assets.sprite(
            AnimationClip::CompanionIdle(Companion::SwordSister),
            Vec2::splat(212.0),
        );
        let mut anim = SpriteAnimation::new(AnimationClip::CompanionIdle(Companion::SwordSister));
        set_phase_frame(
            &assets,
            &mut sprite,
            &mut anim,
            AnimationClip::CompanionAction(Companion::SwordSister),
            4,
        );
        assert_eq!(anim.frame, 4);
        assert_eq!(sprite.texture_atlas.as_ref().unwrap().index, 16 + 4);
    }
}
