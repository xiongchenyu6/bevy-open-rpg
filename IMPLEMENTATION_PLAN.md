# Painted world rebuild

The overworld becomes painted isometric locations. Each location is one Blender scene
(`tools/world/places/*.py`); its geometry gives the painter the layout and gives the game
its walkable ground, heights, depth and lights, so the picture and the rules cannot disagree.
Characters are 3D models on one shared skeleton, drawn with ink outlines on top of the painting
and in battle.

## Stage 1: Remove the retired free-roam mode
**Goal**: `explore.rs`, `quest.rs`, their presets, tests and unused assets are gone; run mode still plays.
**Success Criteria**: build without new warnings, `cargo test --lib` green, `rogue-audit` passes.
**Status**: In Progress

## Stage 2: One finished location
**Goal**: the inn courtyard at final quality: painted map, water, rain, lights, occlusion, free movement, party, NPCs.
**Success Criteria**: every walkable cell lies on painted ground, none on water; no flicker or foot sliding in captured video.
**Tests**: walk grid against painted water mask; path between all anchors; frame-by-frame capture.
**Status**: In Progress

## Stage 3: Production
**Goal**: all locations, cast, enemies, bosses and battle backdrops in the same style.
**Success Criteria**: every stage's objective text names things that are really in the picture.
**Status**: Not Started

## Stage 4: Rules on the new map
**Goal**: objectives are people, objects and visible enemies at named anchors; fights complete only on victory; saves, minimap and audit follow.
**Tests**: anchor coverage for all 41 stages, flee keeps the objective, save round trip, full-run audit.
**Status**: Not Started

## Stage 5: Battle
**Goal**: 3D actors with real attack, cast, guard, hit and defeat animation and contact; choices decide fights; sound.
**Tests**: attack-only loses to elites and bosses in the simulator, reading intents wins.
**Status**: Not Started

## Stage 6: Interface and portraits
**Goal**: one portrait style, one icon family, title, reward and ending screens in the painted style.
**Status**: Not Started

## Stage 7: Review
**Goal**: full playthrough in the real build, frame-by-frame checks, review by an independent critic, second pass.
**Status**: Not Started
