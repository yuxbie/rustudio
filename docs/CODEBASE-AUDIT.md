# Codebase audit (after stage 7)

## Layout
- Workspace: root app crate `rustudio` (`src/`, 102k lines) + `rustudio-core` 37k, `-engine` 103k, `-physics` 30k,
  `-render` 34k, `-player` 24k, `-profiler-ui` 5k. Total about 337k lines of Rust, plus `vendor/`.
- Crate split is sensible (core/physics/render/engine/player). The root crate is the weak spot: 56 flat files in `src/`.

## Findings
- Giant files: runtime.rs 11,025; render.rs 9,017; runtime_ext.rs 8,714; physics.rs 6,862; play.rs 6,221;
  ltypes.rs 4,854; api_stubs.rs 4,637; gui_walk.rs 4,333; gui.rs 4,019; gui_input.rs 3,859; game_view.rs 3,825;
  assets.rs 3,774; terrain.rs 3,317; doc.rs 3,219; app.rs 3,042. 55 files exceed 1,500 lines.
- Hardcoded Roblox endpoints: about 40 URL strings (thumbnails, users, friends, create, assetdelivery, apis).
- Magic numbers: about 1,320 literals of 9+ digits (asset/place/universe ids from Roblox templates and tests).
- Config sprawl: 312 distinct `RUSTUDIO_*` env switches, undocumented and scattered.
- Paths: 17 absolute/user path literals and 10 `.local/share/rustudio` or `.config/rustudio` strings outside a paths module.
- Error handling: about 2,500 `.unwrap()` calls.
- Stale material: `checks/toolbox`, `docs/AUTH.md`, `docs/TEAMCREATE.md`, `docs/BUILTIN_PLUGINS.md`, Roblox screenshots in `docs/images`.
- Tests: many selftests and test files reference removed features; `cargo test` is not compiled in CI yet.

## Cleanup order
1. Delete Roblox-specific data and docs together with the code that uses them (fixes most magic ids and URLs).
2. Central `paths` and `config` modules; migrate env switches; document the survivors.
3. Split the biggest files by responsibility (runtime into services/instances/scheduler; render into passes; play into session/net/input).
4. Group `src/` into modules; keep public names stable through re-exports.
5. Unwrap audit by crate, starting with core and engine hot paths.
