//! Ink, paper and lettering: what every screen is made of.
//!
//! A painted piece is one node with a [`Paint`]: a mask made with a real brush (`assets/ui/ink`), a
//! colour, and sometimes a picture that shows inside it. [`Drawn`] lets it appear the way a brush
//! would draw it, [`Level`] makes it a gauge, [`Tone`] eases it to another colour, [`Drying`] takes it away.

use bevy::{
    asset::AssetEventSystems,
    ecs::system::SystemParam,
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use crate::game::core::GameFont;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brush {
    /// A long stroke with a dry end: rows, buttons, gauges.
    Stroke,
    /// A short wet touch: tags and keys.
    Dab,
    /// A thin line: dividers and underlines.
    Line,
    /// Fills its node from below, with a ragged upper edge.
    Band,
    /// A patch with rough sides: the ground of a picture.
    Blot,
    /// A ring in one stroke.
    Enso,
    /// Thrown drops.
    Splash,
    /// Nothing at the top, everything at the bottom: paper over a text that goes on below it.
    Fade,
}

impl Brush {
    const ALL: [Self; 8] = [
        Self::Stroke,
        Self::Dab,
        Self::Line,
        Self::Band,
        Self::Blot,
        Self::Enso,
        Self::Splash,
        Self::Fade,
    ];

    /// Mask, its width in heights, and how the shader lays it.
    fn form(self) -> (&'static str, f32, f32) {
        match self {
            Self::Stroke => ("ui/ink/stroke.webp", 6.0, 1.0),
            Self::Dab => ("ui/ink/dab.webp", 3.0, 1.0),
            Self::Line => ("ui/ink/line.webp", 30.0, 1.0),
            Self::Band => ("ui/ink/band.webp", 1.0, 0.0),
            Self::Blot => ("ui/ink/blot.webp", 1.0, 0.0),
            Self::Enso => ("ui/ink/enso.webp", 1.0, 5.0),
            Self::Splash => ("ui/ink/splash.webp", 1.0, 0.0),
            Self::Fade => ("ui/ink/fade.webp", 1.0, 0.0),
        }
    }
}

#[derive(ShaderType, Clone, Debug)]
pub struct Pigment {
    colour: LinearRgba,
    empty: LinearRgba,
    lost: LinearRgba,
    form: Vec4,
    way: Vec4,
    part: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Paint {
    #[uniform(0)]
    pigment: Pigment,
    #[texture(1)]
    #[sampler(2)]
    mask: Option<Handle<Image>>,
    #[texture(3)]
    #[sampler(4)]
    pub picture: Option<Handle<Image>>,
}

impl UiMaterial for Paint {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint.wgsl".into()
    }
}

impl Paint {
    /// How far a flood has spread or a cover has opened, from nothing at 0 to everything at 1.
    pub fn spread(&mut self, to: f32) {
        self.pigment.form.x = to;
    }
}

/// Appears as if it were being painted. A text darkens instead.
#[derive(Component, Clone, Copy, Debug)]
pub struct Drawn {
    wait: f32,
    secs: f32,
    done: f32,
    away: bool,
}

impl Drawn {
    pub fn after(wait: f32, secs: f32) -> Self {
        Self {
            wait,
            secs,
            done: 0.0,
            away: false,
        }
    }

    /// Dries away. A piece that was still being painted goes on from there.
    fn away(before: Option<&Self>, secs: f32) -> Self {
        Self {
            wait: 0.0,
            secs,
            done: before.map_or(0.0, |drawn| 1.0 - drawn.shown()),
            away: true,
        }
    }

    /// How much of the piece there is.
    fn shown(&self) -> f32 {
        if self.away {
            1.0 - self.done
        } else {
            self.done
        }
    }

    /// How much of the piece there is `secs` later. The brush waits for what it is to paint, which takes
    /// a while on a slow connection.
    fn next(&mut self, secs: f32, ready: bool) -> f32 {
        if self.wait > 0.0 {
            self.wait -= secs;
        } else if ready || self.away {
            self.done = (self.done + secs / self.secs.max(0.001)).min(1.0);
        }
        self.shown()
    }
}

/// How full a gauge should be; the paint follows, and what is lost stays visible for a moment.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Level(pub f32);

/// What a gauge is about to lose, at least and at most. That part of it breathes.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Foreseen {
    pub least: f32,
    pub most: f32,
}

/// The colour that a painted piece, a text or an icon eases to.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Tone(pub Color);

/// Holds the [`Tone`] of the same piece back for so many seconds.
#[derive(Component, Clone, Copy, Debug)]
pub struct After(pub f32);

/// Dries away with everything in it and is gone. Nothing in it can be pressed any more.
#[derive(Component, Clone, Copy, Debug)]
pub struct Drying {
    secs: f32,
    age: f32,
}

impl Drying {
    pub fn within(secs: f32) -> Self {
        Self { secs, age: 0.0 }
    }
}

/// The way the brush goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Facing {
    #[default]
    Right,
    Left,
}

/// Everything needed to put pieces of a screen together.
#[derive(SystemParam)]
pub struct Kit<'w> {
    pub assets: Res<'w, AssetServer>,
    pub font: Res<'w, GameFont>,
    paints: ResMut<'w, Assets<Paint>>,
}

impl Kit<'_> {
    fn lay(
        &mut self,
        brush: Brush,
        colour: Color,
        picture: Option<Handle<Image>>,
        facing: Facing,
    ) -> MaterialNode<Paint> {
        let (mask, own, way) = brush.form();
        MaterialNode(self.paints.add(Paint {
            pigment: Pigment {
                colour: colour.into(),
                empty: LinearRgba::NONE,
                lost: LinearRgba::NONE,
                form: Vec4::new(1.0, 1.0, 1.0, own),
                way: Vec4::new(way, facing as u8 as f32, 1.0, 1.0),
                part: Vec4::new(0.0, 0.0, 1.0, 1.0),
            },
            mask: Some(self.assets.load(mask)),
            picture,
        }))
    }

    pub fn paint(&mut self, brush: Brush, colour: Color) -> MaterialNode<Paint> {
        self.paint_facing(Facing::Right, brush, colour)
    }

    pub fn paint_facing(
        &mut self,
        facing: Facing,
        brush: Brush,
        colour: Color,
    ) -> MaterialNode<Paint> {
        self.lay(brush, colour, None, facing)
    }

    /// A picture on a brushed ground, which it fills whatever its proportions are.
    pub fn picture(&mut self, brush: Brush, picture: Handle<Image>) -> MaterialNode<Paint> {
        self.lay(brush, Color::WHITE, Some(picture), Facing::Right)
    }

    /// A part of a picture on a brushed ground: its corner and its size in fractions of the whole.
    pub fn part(
        &mut self,
        brush: Brush,
        picture: Handle<Image>,
        (corner, size): (Vec2, Vec2),
    ) -> MaterialNode<Paint> {
        let node = self.picture(brush, picture);
        if let Some(mut paint) = self.paints.get_mut(&node.0) {
            paint.pigment.part = Vec4::new(corner.x, corner.y, size.x, size.y);
        }
        node
    }

    /// A stroke that empties from right to left.
    pub fn gauge(&mut self, colour: Color, level: f32) -> impl Bundle + use<> {
        self.gauge_facing(Facing::Right, colour, level)
    }

    /// A stroke that empties towards the side where it began.
    pub fn gauge_facing(
        &mut self,
        facing: Facing,
        colour: Color,
        level: f32,
    ) -> impl Bundle + use<> {
        let node = self.lay(Brush::Stroke, colour, None, facing);
        if let Some(mut paint) = self.paints.get_mut(&node.0) {
            paint.pigment.empty = super::INK.with_alpha(0.72).into();
            paint.pigment.lost = super::PAPER.into();
            paint.pigment.form = Vec4::new(1.0, level, level, paint.pigment.form.w);
        }
        (node, Level(level))
    }

    /// A patch that fills from below.
    pub fn well(&mut self, colour: Color, level: f32) -> impl Bundle + use<> {
        let node = self.lay(Brush::Blot, colour, None, Facing::Right);
        if let Some(mut paint) = self.paints.get_mut(&node.0) {
            paint.pigment.empty = super::INK.with_alpha(0.90).into();
            paint.pigment.lost = paint.pigment.empty;
            paint.pigment.form = Vec4::new(1.0, level, level, paint.pigment.form.w);
            paint.pigment.way.x = 6.0;
        }
        (node, Level(level))
    }

    /// Ink over the whole screen that spreads from the middle.
    pub fn flood(&mut self, colour: Color, drawn: f32) -> MaterialNode<Paint> {
        let node = self.lay(Brush::Blot, colour, None, Facing::Right);
        if let Some(mut paint) = self.paints.get_mut(&node.0) {
            paint.pigment.way.x = 2.0;
            paint.pigment.form.x = drawn;
        }
        node
    }

    /// Ink over the whole screen that opens from a point.
    pub fn cover(&mut self, colour: Color, from: Vec2, screen: Vec2) -> impl Bundle + use<> {
        let material = self.flood(colour, 0.0);
        if let Some(mut paint) = self.paints.get_mut(&material.0) {
            paint.pigment.way.x = 4.0;
        }
        let half = from.max(screen - from);
        let node = Node {
            position_type: PositionType::Absolute,
            left: Val::Px(from.x - half.x),
            top: Val::Px(from.y - half.y),
            width: Val::Px(half.x * 2.0),
            height: Val::Px(half.y * 2.0),
            ..default()
        };
        (material, node)
    }

    /// A picture painted on the paper of a scroll. What it leaves white is the paper.
    pub fn washed(&mut self, picture: Handle<Image>) -> MaterialNode<Paint> {
        self.lay(
            Brush::Blot,
            super::SCROLL_PAPER,
            Some(picture),
            Facing::Right,
        )
    }

    /// Letters of `assets/ui/ink` that know in which order they were written.
    pub fn written(&mut self, letters: &str, colour: Color) -> MaterialNode<Paint> {
        let node = self.lay(Brush::Blot, colour, None, Facing::Right);
        if let Some(mut paint) = self.paints.get_mut(&node.0) {
            paint.pigment.way.x = 3.0;
            paint.mask = Some(self.assets.load(format!("ui/ink/{letters}.webp")));
        }
        node
    }

    /// An icon of `assets/ui/icons`, painted in one colour.
    pub fn icon(&self, name: &str, size: f32, colour: Color) -> impl Bundle + use<> {
        (
            ImageNode::new(self.assets.load(format!("ui/icons/{name}.webp"))).with_color(colour),
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_shrink: 0.0,
                ..default()
            },
        )
    }

    /// Text to read.
    pub fn words<T: Into<String>>(
        &self,
        text: T,
        size: f32,
        colour: Color,
    ) -> impl Bundle + use<T> {
        (
            Text::new(text),
            self.font.text_font(size),
            TextColor(colour),
        )
    }

    /// Names and headings, written with the brush.
    pub fn title<T: Into<String>>(
        &self,
        text: T,
        size: f32,
        colour: Color,
    ) -> impl Bundle + use<T> {
        (Text::new(text), self.font.brush(size), TextColor(colour))
    }
}

fn draw(
    time: Res<Time>,
    mut commands: Commands,
    images: Res<Assets<Image>>,
    mut paints: ResMut<Assets<Paint>>,
    mut pieces: Query<(Entity, &mut Drawn, &MaterialNode<Paint>)>,
    mut texts: Query<(Entity, &mut Drawn, &mut TextColor), Without<MaterialNode<Paint>>>,
) {
    let dt = time.delta_secs();
    let mut show = |entity, drawn: &mut Drawn, ready| {
        let now = drawn.next(dt, ready);
        if drawn.done == 1.0 {
            commands.entity(entity).remove::<Drawn>();
        }
        now
    };
    for (entity, mut drawn, node) in &mut pieces {
        if let Some(mut paint) = paints.get_mut(&node.0) {
            let ready = paint.picture.as_ref().is_none_or(|p| images.contains(p));
            paint.pigment.form.x = show(entity, &mut drawn, ready);
        }
    }
    for (entity, mut drawn, mut text) in &mut texts {
        text.0.set_alpha(show(entity, &mut drawn, true));
    }
}

fn fill(
    time: Res<Time>,
    mut paints: ResMut<Assets<Paint>>,
    gauges: Query<(Ref<Level>, Option<&Foreseen>, &MaterialNode<Paint>)>,
) {
    let dt = time.delta_secs();
    for (level, foreseen, node) in &gauges {
        let loss = foreseen.copied().unwrap_or_default();
        let after = Vec2::splat(level.0) - Vec2::new(loss.least, loss.most);
        let settled = paints.get(&node.0).is_none_or(|p| {
            let Pigment { form, way, .. } = p.pigment;
            form.yz() == Vec2::splat(level.0) && way.zw() == after
        });
        if settled {
            continue;
        }
        let Some(mut paint) = paints.get_mut(&node.0) else {
            continue;
        };
        (paint.pigment.way.z, paint.pigment.way.w) = after.into();
        let form = &mut paint.pigment.form;
        if level.is_added() {
            // it has not lost anything yet
            (form.y, form.z) = (level.0, level.0);
        }
        form.y += (level.0 - form.y) * (1.0 - (-dt * 16.0).exp());
        if (form.y - level.0).abs() < 0.002 {
            form.y = level.0;
        }
        // the loss lingers, a gain shows at once
        form.z = if form.z <= form.y {
            form.y
        } else {
            (form.z - dt * 0.55).max(form.y)
        };
    }
}

fn ease(now: Color, goal: Color, by: f32) -> Option<Color> {
    let (a, b) = (now.to_linear(), goal.to_linear());
    if a == b {
        return None;
    }
    let step = a.mix(&b, by);
    let near = (step.red - b.red).abs() + (step.green - b.green).abs() + (step.blue - b.blue).abs();
    Some(if near + (step.alpha - b.alpha).abs() < 0.004 {
        goal
    } else {
        step.into()
    })
}

fn wait(time: Res<Time>, mut commands: Commands, mut held: Query<(Entity, &mut After)>) {
    for (entity, mut after) in &mut held {
        after.0 -= time.delta_secs();
        if after.0 <= 0.0 {
            commands.entity(entity).remove::<After>();
        }
    }
}

fn tone(
    time: Res<Time>,
    mut paints: ResMut<Assets<Paint>>,
    pieces: Query<(&Tone, &MaterialNode<Paint>), Without<After>>,
    mut texts: Query<(&Tone, &mut TextColor), Without<After>>,
    mut icons: Query<(&Tone, &mut ImageNode), Without<After>>,
) {
    let by = 1.0 - (-time.delta_secs() * 14.0).exp();
    for (tone, node) in &pieces {
        let now = paints.get(&node.0).map(|p| p.pigment.colour.into());
        if let Some(next) = now.and_then(|now| ease(now, tone.0, by))
            && let Some(mut paint) = paints.get_mut(&node.0)
        {
            paint.pigment.colour = next.into();
        }
    }
    for (tone, mut text) in &mut texts {
        if let Some(next) = ease(text.0, tone.0, by) {
            text.0 = next;
        }
    }
    for (tone, mut icon) in &mut icons {
        if let Some(next) = ease(icon.color, tone.0, by) {
            icon.color = next;
        }
    }
}

fn dry(
    time: Res<Time>,
    mut commands: Commands,
    mut groups: Query<(Entity, &mut Drying)>,
    inside: Query<&Children>,
    painted: Query<Option<&Drawn>, With<MaterialNode<Paint>>>,
) {
    for (root, mut drying) in &mut groups {
        if drying.age == 0.0 {
            for piece in std::iter::once(root).chain(inside.iter_descendants(root)) {
                let mut entity = commands.entity(piece);
                entity.remove::<(Interaction, After)>();
                if let Ok(drawn) = painted.get(piece) {
                    entity.insert(Drawn::away(drawn, drying.secs));
                } else {
                    entity.insert(Tone(Color::NONE));
                }
            }
        }
        drying.age += time.delta_secs();
        if drying.age >= drying.secs {
            commands.entity(root).despawn();
        }
    }
}

/// Brushes and paper stay loaded, so that no words ever stand there without their ground.
#[derive(Resource)]
struct Stock(#[allow(dead_code)] Vec<Handle<Image>>);

fn stock_up(mut commands: Commands, assets: Res<AssetServer>) {
    let brushes = Brush::ALL.map(|brush| brush.form().0);
    let paper = [
        "ui/paper/scroll.webp",
        "ui/paper/book.webp",
        "ui/paper/cover.webp",
        "ui/paper/slip.webp",
        "ui/paper/sheet.webp",
        "ui/paper/ribbon.webp",
        "ui/paper/seal.webp",
        "ui/paper/seal_round.webp",
        "ui/ink/dot.webp",
        "ui/ink/bamboo.webp",
        "ui/ink/road.webp",
        "ui/ink/swords.webp",
        "ui/ink/boat.webp",
    ];
    commands.insert_resource(Stock(
        brushes
            .into_iter()
            .chain(paper)
            .map(|path| assets.load(path))
            .collect(),
    ));
}

pub struct InkPlugin;

impl Plugin for InkPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UiMaterialPlugin::<Paint>::default())
            .add_systems(Startup, stock_up)
            .add_systems(
                PostUpdate,
                (dry, wait, (draw, fill, tone))
                    .chain()
                    .before(AssetEventSystems),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_that_dries_while_it_is_being_painted_goes_on_from_there() {
        let mut drawn = Drawn::after(0.0, 1.0);
        drawn.next(0.4, true);
        let mut away = Drawn::away(Some(&drawn), 1.0);
        assert!((away.next(0.1, false) - 0.3).abs() < 1e-5);
    }
}
