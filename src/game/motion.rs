//! Sparks, arcs, rings and dust of blows, drawn in the flat layer above the location.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{battle::BattleFeel, state::AppState};

#[derive(Component, Clone, Copy)]
pub struct ImpactParticle2d {
    pub age: f32,
    pub duration: f32,
    pub velocity: Vec2,
    pub drag: f32,
    pub gravity: f32,
    pub spin: f32,
    pub start_scale: Vec2,
    pub end_scale: Vec2,
    pub start_color: Color,
    pub end_color: Color,
    pub battle_synced: bool,
    pub align_to_velocity: bool,
}

impl ImpactParticle2d {
    fn spawn(
        self,
        commands: &mut Commands,
        pos: Vec3,
        size: Vec2,
        rotation: f32,
        exit_state: AppState,
    ) {
        commands.spawn((
            Sprite::from_color(self.start_color, size),
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_z(rotation))
                .with_scale(self.start_scale.extend(1.0)),
            self,
            DespawnOnExit(exit_state),
        ));
    }
}

/// Spawns directional 2D razor hit-sparks bursting along `direction`.
#[allow(clippy::too_many_arguments)]
pub fn spawn_hit_sparks(
    commands: &mut Commands,
    origin: Vec3,
    direction: Vec2,
    count: usize,
    accent: Color,
    is_crit: bool,
    exit_state: AppState,
) {
    let dir = direction.normalize_or_zero();
    let base_angle = if dir == Vec2::ZERO {
        0.0
    } else {
        dir.y.atan2(dir.x)
    };
    let spread = if is_crit { 1.35 } else { 0.98 };
    let core = Color::srgba(1.0, 0.99, 0.90, 0.98);
    let n = count.max(1);
    for i in 0..n {
        let frac = if n == 1 {
            0.0
        } else {
            (i as f32 / (n - 1) as f32) * 2.0 - 1.0
        };
        let jitter = ((i as f32 * 2.399).sin()) * 0.14;
        let angle = base_angle + frac * spread + jitter;
        let speed = (if is_crit { 420.0 } else { 310.0 }) * (0.68 + ((i * 7) % 5) as f32 * 0.12);
        let vel = Vec2::new(angle.cos(), angle.sin()) * speed;
        let len = if is_crit { 34.0 } else { 24.0 } + (i % 3) as f32 * 7.0;
        let thick = if is_crit { 4.2 } else { 3.0 };
        ImpactParticle2d {
            age: 0.0,
            duration: if is_crit { 0.32 } else { 0.24 } + (i % 3) as f32 * 0.03,
            velocity: vel,
            drag: 6.2,
            gravity: -280.0,
            spin: 0.0,
            start_scale: Vec2::new(1.15, 1.0),
            end_scale: Vec2::new(0.22, 0.25),
            start_color: if i % 2 == 0 { core } else { accent },
            end_color: accent.with_alpha(0.0),
            battle_synced: exit_state == AppState::Battle,
            align_to_velocity: true,
        }
        .spawn(
            commands,
            origin + Vec3::new(0.0, 0.0, 3.1),
            Vec2::new(len, thick),
            angle,
            exit_state,
        );
    }
}

/// Spawns a crisp 8-point impact flash star right on contact.
pub fn spawn_impact_flash_star(
    commands: &mut Commands,
    origin: Vec3,
    size: f32,
    color: Color,
    exit_state: AppState,
) {
    let white = Color::srgba(1.0, 0.99, 0.94, 0.96);
    for (idx, angle) in [0.0_f32, PI * 0.5, PI * 0.25, -PI * 0.25]
        .into_iter()
        .enumerate()
    {
        let len = if idx < 2 { size } else { size * 0.72 };
        let thick = if idx < 2 { size * 0.14 } else { size * 0.10 };
        ImpactParticle2d {
            age: 0.0,
            duration: 0.14,
            velocity: Vec2::ZERO,
            drag: 0.0,
            gravity: 0.0,
            spin: if idx < 2 { 1.4 } else { -1.4 },
            start_scale: Vec2::new(0.35, 1.15),
            end_scale: Vec2::new(1.35, 0.08),
            start_color: if idx < 2 { white } else { color },
            end_color: color.with_alpha(0.0),
            battle_synced: false, // flashes crisply even during hit-stop!
            align_to_velocity: false,
        }
        .spawn(
            commands,
            origin + Vec3::new(0.0, 0.0, 3.3),
            Vec2::new(len, thick),
            angle,
            exit_state,
        );
    }
}

/// Spawns an iconic golden-white critical hit cross-glint.
pub fn spawn_crit_cross_glint(
    commands: &mut Commands,
    origin: Vec3,
    color: Color,
    exit_state: AppState,
) {
    let gold_white = Color::srgba(1.0, 0.96, 0.72, 1.0);
    for (angle, len, thick, dur) in [
        (0.0_f32, 195.0, 9.0, 0.26),
        (PI * 0.5, 155.0, 8.0, 0.26),
        (PI * 0.25, 130.0, 5.5, 0.22),
        (-PI * 0.25, 130.0, 5.5, 0.22),
    ] {
        ImpactParticle2d {
            age: 0.0,
            duration: dur,
            velocity: Vec2::ZERO,
            drag: 0.0,
            gravity: 0.0,
            spin: 0.45,
            start_scale: Vec2::new(0.25, 1.4),
            end_scale: Vec2::new(1.45, 0.05),
            start_color: gold_white,
            end_color: color.with_alpha(0.0),
            battle_synced: false,
            align_to_velocity: false,
        }
        .spawn(
            commands,
            origin + Vec3::new(0.0, 0.0, 3.45),
            Vec2::new(len, thick),
            angle,
            exit_state,
        );
    }
}

/// Spawns a dramatic kill-finisher segmented shockwave ring + radial rays.
pub fn spawn_kill_finisher_ring(
    commands: &mut Commands,
    origin: Vec3,
    color: Color,
    exit_state: AppState,
) {
    let segments = 16;
    let ring_core = Color::srgba(1.0, 0.94, 0.64, 0.95);
    for i in 0..segments {
        let angle = i as f32 * TAU / segments as f32;
        let tangent = angle + PI * 0.5;
        let radial = Vec2::new(angle.cos(), angle.sin());
        ImpactParticle2d {
            age: 0.0,
            duration: 0.42,
            velocity: radial * 360.0,
            drag: 3.4,
            gravity: 0.0,
            spin: 0.0,
            start_scale: Vec2::new(0.75, 1.25),
            end_scale: Vec2::new(2.1, 0.10),
            start_color: ring_core,
            end_color: color.with_alpha(0.0),
            battle_synced: exit_state == AppState::Battle,
            align_to_velocity: false,
        }
        .spawn(
            commands,
            origin + (radial * 22.0).extend(3.25),
            Vec2::new(28.0, 6.5),
            tangent,
            exit_state,
        );
    }
    // 8 finisher burst rays
    for i in 0..8 {
        let angle = i as f32 * TAU / 8.0 + 0.2;
        let radial = Vec2::new(angle.cos(), angle.sin());
        ImpactParticle2d {
            age: 0.0,
            duration: 0.34,
            velocity: radial * 240.0,
            drag: 4.0,
            gravity: 0.0,
            spin: 0.0,
            start_scale: Vec2::new(0.4, 1.1),
            end_scale: Vec2::new(1.8, 0.08),
            start_color: Color::srgba(1.0, 0.98, 0.88, 0.94),
            end_color: color.with_alpha(0.0),
            battle_synced: false,
            align_to_velocity: true,
        }
        .spawn(
            commands,
            origin + Vec3::new(0.0, 0.0, 3.35),
            Vec2::new(72.0, 5.5),
            angle,
            exit_state,
        );
    }
}

/// Spawns a curved fan of tapered slash arc smears across a strike zone.
pub fn spawn_slash_arc_smear(
    commands: &mut Commands,
    origin: Vec3,
    facing: f32,
    radius: f32,
    color: Color,
    heavy: bool,
    exit_state: AppState,
) {
    let f = if facing < 0.0 { -1.0 } else { 1.0 };
    let segments = if heavy { 7 } else { 5 };
    let core = Color::srgba(1.0, 0.98, 0.90, 0.94);
    for i in 0..segments {
        let t = i as f32 / (segments - 1).max(1) as f32;
        // Taper thickness from fine tail -> broad leading blade edge -> fine tip.
        let taper = (t * PI).sin().max(0.28);
        let arc_angle = (-0.95 + t * 1.90) * f;
        let local = Vec2::new(
            arc_angle.cos() * f * radius * 0.52,
            arc_angle.sin() * radius,
        );
        let tangent = (arc_angle + PI * 0.5) * f;
        let seg_len = (radius * 0.44) * (0.75 + taper * 0.5);
        let seg_thick = (if heavy { 14.0 } else { 9.5 }) * taper;
        ImpactParticle2d {
            age: -t * 0.028, // slight sweep progression along the arc
            duration: if heavy { 0.22 } else { 0.17 },
            velocity: Vec2::new(f * 55.0, (t - 0.5) * 40.0),
            drag: 5.0,
            gravity: 0.0,
            spin: -f * 0.8,
            start_scale: Vec2::new(1.15, 1.1),
            end_scale: Vec2::new(1.35, 0.06),
            start_color: if i + 1 == segments { core } else { color },
            end_color: color.with_alpha(0.0),
            battle_synced: exit_state == AppState::Battle,
            align_to_velocity: false,
        }
        .spawn(
            commands,
            origin + local.extend(3.05),
            Vec2::new(seg_len, seg_thick),
            tangent,
            exit_state,
        );
    }
}

/// Spawns soft textured mist/dust puffs at character feet when a soft orb texture is available.
pub fn spawn_soft_dust_puffs(
    commands: &mut Commands,
    orb: &Handle<Image>,
    feet: Vec3,
    direction: Vec2,
    count: usize,
    color: Color,
    exit_state: AppState,
) {
    let dir = direction.normalize_or_zero();
    let base = if dir == Vec2::ZERO { -Vec2::X } else { -dir };
    for i in 0..count.max(1) {
        let spread = (i as f32 - (count as f32 - 1.0) * 0.5) * 0.42;
        let rot = Vec2::from_angle(spread).rotate(base);
        let speed = 32.0 + (i % 3) as f32 * 18.0;
        let vel = Vec2::new(
            rot.x * speed,
            rot.y * speed * 0.35 + 18.0 + (i % 2) as f32 * 10.0,
        );
        let size = 14.0 + (i % 3) as f32 * 5.0;
        let p = ImpactParticle2d {
            age: 0.0,
            duration: 0.32 + (i % 3) as f32 * 0.05,
            velocity: vel,
            drag: 4.8,
            gravity: -18.0,
            spin: 0.0,
            start_scale: Vec2::splat(0.55),
            end_scale: Vec2::splat(1.35),
            start_color: color,
            end_color: color.with_alpha(0.0),
            battle_synced: exit_state == AppState::Battle,
            align_to_velocity: false,
        };
        commands.spawn((
            Sprite {
                image: orb.clone(),
                color: p.start_color,
                custom_size: Some(Vec2::new(size * 1.25, size * 0.80)),
                ..default()
            },
            Transform::from_translation(
                feet + Vec3::new((i as f32 - 1.0) * 4.5, (i % 2) as f32 * 2.0, 0.2),
            )
            .with_scale(p.start_scale.extend(1.0)),
            p,
            DespawnOnExit(exit_state),
        ));
    }
}

/// Spawns lightweight footstep or skid-stop dust puffs at character feet.
pub fn spawn_dust_puffs(
    commands: &mut Commands,
    feet: Vec3,
    direction: Vec2,
    count: usize,
    color: Color,
    exit_state: AppState,
) {
    let dir = direction.normalize_or_zero();
    let base = if dir == Vec2::ZERO { -Vec2::X } else { -dir };
    for i in 0..count.max(1) {
        let spread = (i as f32 - (count as f32 - 1.0) * 0.5) * 0.42;
        let rot = Vec2::from_angle(spread).rotate(base);
        let speed = 38.0 + (i % 3) as f32 * 22.0;
        let vel = Vec2::new(
            rot.x * speed,
            rot.y * speed * 0.35 + 24.0 + (i % 2) as f32 * 14.0,
        );
        let size = 10.0 + (i % 3) as f32 * 4.5;
        ImpactParticle2d {
            age: 0.0,
            duration: 0.34 + (i % 3) as f32 * 0.05,
            velocity: vel,
            drag: 4.5,
            gravity: -24.0,
            spin: if i % 2 == 0 { 1.2 } else { -1.2 },
            start_scale: Vec2::splat(0.55),
            end_scale: Vec2::splat(1.45),
            start_color: color,
            end_color: color.with_alpha(0.0),
            battle_synced: exit_state == AppState::Battle,
            align_to_velocity: false,
        }
        .spawn(
            commands,
            feet + Vec3::new((i as f32 - 1.0) * 5.0, (i % 2) as f32 * 2.0, 0.2),
            Vec2::new(size * 1.25, size * 0.85),
            spread,
            exit_state,
        );
    }
}

// ---------------------------------------------------------------------------
// MotionPlugin
// ---------------------------------------------------------------------------

pub struct MotionPlugin;

impl Plugin for MotionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_impact_particles);
    }
}

fn update_impact_particles(
    time: Res<Time>,
    feel: Option<Res<BattleFeel>>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut ImpactParticle2d, &mut Transform, &mut Sprite)>,
) {
    let real_dt = time.delta_secs().max(0.0);
    let battle_dt = feel.map_or(real_dt, |f| f.dt());

    for (entity, mut p, mut transform, mut sprite) in &mut query {
        let dt = if p.battle_synced { battle_dt } else { real_dt };
        p.age += dt;
        if p.age < 0.0 {
            sprite.color.set_alpha(0.0);
            continue;
        }
        if p.age >= p.duration {
            commands.entity(entity).despawn();
            continue;
        }
        let t = (p.age / p.duration).clamp(0.0, 1.0);
        // Integrate damped velocity + gravity.
        let damping = (-p.drag * dt).exp();
        p.velocity *= damping;
        p.velocity.y += p.gravity * dt;
        transform.translation.x += p.velocity.x * dt;
        transform.translation.y += p.velocity.y * dt;

        if p.align_to_velocity && p.velocity.length_squared() > 4.0 {
            let angle = p.velocity.y.atan2(p.velocity.x);
            transform.rotation = Quat::from_rotation_z(angle);
        } else if p.spin != 0.0 {
            transform.rotate_z(p.spin * dt);
        }

        let eased = 1.0 - (1.0 - t).powi(3);
        let scale = p.start_scale.lerp(p.end_scale, eased);
        transform.scale = Vec3::new(scale.x.max(0.01), scale.y.max(0.01), 1.0);

        // Stay crisp then snap-fade in the final 35% of life.
        let fade_t = if t < 0.65 {
            t * 0.4
        } else {
            0.26 + ((t - 0.65) / 0.35) * 0.74
        };
        sprite.color = lerp_srgba(p.start_color, p.end_color, fade_t.clamp(0.0, 1.0));
    }
}

// ---------------------------------------------------------------------------
// Unit Tests
// ---------------------------------------------------------------------------

fn lerp_srgba(a: Color, b: Color, t: f32) -> Color {
    let a = a.to_srgba();
    let b = b.to_srgba();
    Color::srgba(
        a.red + (b.red - a.red) * t,
        a.green + (b.green - a.green) * t,
        a.blue + (b.blue - a.blue) * t,
        a.alpha + (b.alpha - a.alpha) * t,
    )
}
