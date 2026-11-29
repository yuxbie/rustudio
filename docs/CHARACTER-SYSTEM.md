# Character system plan

Principle: the engine core ships no mandatory character, camera or controls. Like Unity or Godot, an empty
place runs with nothing in it. Characters are content: Starter Kits that the author picks (or replaces).
The Studio-compatible API stays (Players, Humanoid, LoadCharacter, StarterPlayer, CameraType), so Luau written
for Roblox Studio keeps working.

## What exists today
- Engine already supports `Players.CharacterAutoLoads = false` and `Player:LoadCharacter()` (`player/play.rs`).
- Native Humanoid movement and physics: `physics/physics_humanoid.rs`, `player/play_humanoid.rs`.
- Camera domain: `engine/domains/world_camera.rs`; rig helpers: `domains/avatar_rig.rs`.
- Default PlayerScripts (camera, controls, Animate, health) are read from the downloaded Roblox Studio folder
  `ExtraContent/scripts/PlayerScripts` (`core/default_scripts.rs`): Roblox-owned, must go.

## Layers
1. Engine primitives (Rust, no content): Humanoid controller (walk, jump, floor, states), physics, camera API,
   input service, `LoadCharacter` spawning whatever model sits in `StarterPlayer`/`StarterCharacter`.
2. Starter Kit (content in repo, `assets/starterkits/<kit>/`): a character model built from Parts (no downloaded
   mesh), Luau scripts (controls, camera, Animate, health/respawn), optional GUI. Embedded in the binary and
   copied into the new place (`StarterPlayerScripts`, `StarterCharacterScripts`, `StarterGui`).
3. Game: the author edits or deletes the kit. A game never depends on a kit being present.

## Kits (in build order)
- **Empty**: no character, free-fly editor-style camera in Play. Nothing spawns. Default for experts.
- **Capsule Test** (the "pill" other engines use): one capsule Part + simple walk/jump controller + follow camera.
  Fastest way to test a map. Also the Play fallback when a place has no character and no camera script
  (debug only, flagged in Output, easy to turn off).
- **Blocky Third-Person** (main kit): Part-based blocky rig (head, torso, 2 arms, 2 legs, Motor6D joints),
  Humanoid, own procedural animations in Luau (idle, walk, run, jump, fall, climb, swim), own camera
  (orbit, zoom, collision), keyboard+mouse, gamepad, touch.
- **First-Person**, **Top-Down**, **Platformer (side-scroll)**: same pieces, different camera/controls scripts.
- Later: vehicle, flying, tank. Community kits are just folders in the same format.

## Content rules
- Rig is built from Parts and joints at spawn time (Luau or Rust builder), so no mesh/texture asset is required
  for the first version. Own meshes/textures later, own or CC0, listed in `CREDITS.md`.
- Animations are procedural (Luau sets Motor6D.Transform per frame), no animation assets, no Roblox keyframes.
- No `rbxasset://`, `rbxassetid://` or Roblox ids anywhere in a kit (grep gate in Phase 11).

## Milestones (small, verifiable)
- C1 Embed a minimal kit in the repo and switch `default_scripts.rs` from Studio files to embedded sources;
  Capsule Test works with the existing Humanoid path. Done when Play runs with zero downloaded content.
- C2 Blocky rig builder + procedural Animate (Luau), replaces `avatar_rig`/`avatar_*` Roblox appearance code.
- C3 Own camera script (orbit, zoom, collision) + controls (keyboard, gamepad, touch).
- C4 New Place picker lists Empty / Capsule Test / Blocky Third-Person; kit files copied into the place.
- C5 First-Person, Top-Down, Platformer kits.
- C6 Save/load of player data via the local DataProvider, then Windows export of the sample game.
First real run of the engine happens at C1; crashes and missing-content paths found there are fixed first.
