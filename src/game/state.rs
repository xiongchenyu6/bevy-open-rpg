use bevy::prelude::*;

/// Top-level runtime states.
///
/// One run: `Title` → `NodeMap` (builds the next stage) → `RunScene` ⇄ `Battle` /
/// `Reward` → `NodeMap` → … → `Ending` → `Title`.
///
/// Dialogue/event text is handled as an overlay resource inside its owning
/// state, not a separate state, so the scene stays visible behind the box.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum AppState {
    #[default]
    Title,
    /// Prepares the next stage; the web build waits here for its art.
    NodeMap,
    /// The walkable stage.
    RunScene,
    Battle,
    Reward,
    Ending,
}
