# Findings

Things that were expensive to discover and that the code does not show.

## Build and capture environment

- The capture binary pumps `app.update()` itself, without winit. A surfaceless wgpu needs a Vulkan
  driver named explicitly: `VK_DRIVER_FILES=/run/opengl-driver/share/vulkan/icd.d/nvidia_icd.json`,
  or `lvp_icd.x86_64.json` for software rendering.
- "No segmentation model for ja" during CJK text shaping is a warning, not an error.
- The wasm release uses fat LTO and links silently for minutes. Cargo commands wait for each other on
  the target lock.

## Bevy 0.19

- Sprite and UI rendering are separate features (`bevy_sprite_render`, `bevy_ui_render`). Without
  them components compile but nothing is drawn.
- Use the `bevy_ui` feature, not `bevy_ui_widgets`: the latter panics without picking.
- `DespawnOnExit<AppState>` is not `Copy`; use a closure (`let scope = || DespawnOnExit(...)`).
- The `debug` feature reveals system and parameter names in ECS panics.

## Game rules

- A visited guide counts as `cleared` for navigation while `is_visitable()` keeps it usable. A guide
  that never clears traps the capture driver.
- Event chains advance after a paid, resolved choice, never on draw. `narrative_log` is the ledger
  that prevents double pay.
- Relic and camp damage apply once per cast, not per hit of a flurry, and never to wards or heals.
- Without the shared budget on boss healing, 39 of 96 simulated journeys timed out.
- Skills whose strength was a fixed number were useless after the third chapter: `force` is a share of the attack.

## Web and input

- `web/sw.js`, the manifests, `_resources`, `_releases`, `pkg` and `assets` under `web/` are build
  outputs. Edit `tools/sw-template.js`.
- Installing the PWA does not add WebGPU support; that depends on the browser and device.
- Where the processor draws (SwiftShader), headless Chrome runs a WebGPU game but its pictures stay black. Playwright's
  own flags hide the graphics card from Chrome, so `tools/test_web_game.cjs` starts it with flags of its own and fails
  on a black picture.
- `wlrctl` destroys its virtual device before input arrives. `tools/native_wayland_pointer.sh` keeps
  the pointer alive.
