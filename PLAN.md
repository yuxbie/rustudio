# Roblox-free rustudio: master plan

Goal: a standalone game engine and editor. UI, workflow and scripting API match Roblox Studio 1:1.
No Roblox services, content, assets, protocol or branding. People build their own games with it and
ship them anywhere (Steam, itch, web, own servers).

Legend: [x] done, [ ] todo, (S/M/L) rough size. "Done when" is the acceptance test of a phase.

## Principles
- Keep the Studio-like API (Instance, Part, Workspace, Players, Humanoid, ...) and the Luau VM.
- Keep `rbx_dom_weak` / `rbx_reflection` as the internal DOM until Phase 6.
- Nothing talks to a remote service by default. Every online feature is opt-in and provider-based.
- Local first: a single-player game works with zero setup, saves to the player's machine.
- CI is the compiler: push, read `check.log` from branch `ci-log`, fix, repeat (about 3 minutes per loop).

## Status snapshot
- CI: `cargo check --workspace` green, cached (Swatinem/rust-cache), log published to `ci-log`.
- Removed: Toolbox, Plugin Store, Asset Manager, account/cloud/join UI, MCP tools, Team Create, character builder,
  `rustudio-account` and `rustudio-net` crates, Roblox Start Page and Experience Settings, Document.cloud.
- Left: `rbxasset://` 219, `rbxassetid://` 111, `rbxtemp://` 58, `rbxthumb://` 8, `roblox.com` 70 strings,
  170 files mentioning "roblox", studio content download, Roblox-owned default content, `core/assets.rs` download path (now a stub).
- Code health (see docs/CODEBASE-AUDIT.md): 337k lines, 55 files over 1500 lines, 1320 numeric literals that look
  like asset/place ids, 312 `RUSTUDIO_*` env switches, about 2500 `.unwrap()`, flat `src/` with 56 top-level files.

## Phase 0: tooling [done]
- [x] `cargo audit` job (non-blocking) in extra.yml; extra jobs publish logs to branches `ci-audit`, `ci-quality`, `ci-windows`
- [x] Patched advisories in Cargo.lock (cookie, url, zstd, zstd-safe, heapless 0.9.4 via parry3d rstar 0.14) via the `update-lock` workflow
- [ ] (S) Audit leftovers: unmaintained crates (chrono, paste, zbus_names, zvariant) and any remaining advisories; re-run audit
- [x] (S) Read `ci-windows` and `ci-quality` logs: Windows check is clean, quality test errors fixed; Linux and Windows release artifacts build (run 46265093519)
- [ ] (S) Drop the non-blocking flag on the Windows check once it stays green for a few pushes
- [x] Fork imported, licenses kept (MIT/Apache); upstream history dropped
- [x] GitHub Actions: cached `cargo check`, release job on demand, system deps (libudev etc.)
- [x] `ci-log` branch with `check.log`; fast error loop without a local toolchain
- [x] (S) Add `cargo test --workspace --no-run` job so tests keep compiling (several test files still name removed items)
- [x] (S) Add clippy and rustfmt jobs (non-blocking at first)
- [x] (S) Windows `cargo check` job (non-blocking); macOS still open

## Phase 1: editor UI and services layer (src/)
- [x] Toolbox, Plugin Store, account UI, cloud UI, join UI, Asset Manager, MCP server and Roblox upload tools removed
- [x] Team Create live modules, Save/Publish to Roblox, Collaborate and Team Create ribbon buttons removed
- [x] CLI flags `--team-create`, `--open-roblox`, `--roblox-picker`, `--local-copy` removed
- [x] Start Page rewritten local-only (New, Open File, Open Folder, Recent)
- [x] Game Settings reduced to a local skeleton (Basic Info, World, Security) with the local secrets store
- [x] `Document.cloud` / `CloudOrigin` removed from core; cross-place teleport download removed
- [x] Character builder (Roblox outfits/friends/search) removed
- [x] (S) Delete `src/cloud_ui.rs` and every `Editor.cloud` use (studio_actions, studio_ribbon, ui_shots, studio_hooks, file_sync)
- [x] (S) Remove dead menu entries (Toolbox, Asset Manager, Manage Plugins, Publish, Team Create) in `studio_ui.rs` menus and `action_state`
- [x] (M) File Sync: drop live (Team Create) paths: `live_watch`, commits, drafts, `LiveActivity`
- [x] (S) Delete `PendingAction::OpenCloud`, `restart` cloud branch, `live_*` shims in cloud_ui
- [x] (S) `update.rs` self-update removed (it pointed at the upstream feed); add our own updater with the release job in Phase 12
- [ ] (M) Real Game Settings pages for our engine (World physics, Players, Rendering, Network, Data, Publishing)
Done when: no `cloud`, `toolbox`, `plugin_store`, `team_create` identifiers remain in `src/`.
- [x] Toolbox and Assets ribbon buttons and their action states removed
- [ ] (M) Roblox built-in plugin suite: Toolbox and Asset Manager fully removed (suite entries, `BuiltinTool::Toolbox`, settings row, lazy manifests, panel rows; `Toolbox`/`AssetManager` rbxm stems are blocked). Still to remove: the remaining Roblox `.rbxm` plugin loading (`builtin_*.rbxm`, `BuiltinTool` Roblox/native choice) once the native tools are the only path

## Phase 2: engine domains (crates/rustudio-engine)
- [x] `web_social*` (Marketplace, Social, Teleport, Group, Moderation, Ads) replaced by a no-op stub
- [x] DataStore / MessagingService / AssetService / Players web / avatar web answer "not available" (messaging is local-only)
- [x] (S) Delete the `web_social` stub and unregister it (`domains/mod.rs`, `runtime.rs`, `play_teleport.rs`, `security.rs`)
- [ ] (M) Delete `assets_cloud_web` and the `avatar_web` / `players_chat_web` stubs (both now inert, no Roblox hosts); keep `data_messaging` only if it gets a local backend
- [ ] (M) DataStore: provider interface and local backend (Phase 8)
- [ ] (M) Players: no Roblox identity (user ids, thumbnails, friends, groups, badges, GamePasses); local profile and optional auth provider
- [ ] (S) HttpService: keep generic HTTP; drop Roblox allow-lists, headers and the Roblox user agent leftovers
- [ ] (M) MarketplaceService / TeleportService / BadgeService / SocialService: keep the class names only as inert API stubs or remove
Done when: `rustudio-engine` has no `roblox`, `rbx*://` or `core::offline` references.

## Phase 3: network and account crates
- [x] `rustudio-account` and `rustudio-net` deleted, workspace and Cargo deps cleaned
- [x] Inert stand-ins in `core/offline.rs` so the asset loader and domains compile
- [x] Removed offline users: thumbnails (ui_ribbon, emote_wheel), game_avatar, DataStore session and place-context binding, CSM messaging transport (messaging is local-only), assets_cloud_web online reads, avatar fetch/accessory delivery
- [x] (M) Deleted `core/offline.rs`: session client, download scheduler, rbxthumb/product-info fetchers removed; `AvatarInfo`/`parse_avatar` moved to `core/avatar_info.rs` (goes with the Phase 3b character)
- [x] Deleted `player/account.rs` and `game.account` (ribbon account button, avatar/emote look sync, session restore, Player identity lookups); Player is local (UserId 1)
Done when: `grep -r "offline::" crates src` returns nothing.

## Phase 3b: vertical slice (new)
- [ ] (M) Empty place with an own blocky character (Part-based rig), walking, jumping and a basic camera, no downloaded content
- [ ] (S) Save and load the place locally, Play and Stop work offline
- [ ] (M) Export one Windows build that runs without the editor
Done when: one tiny sample game goes from the editor to a standalone build before any multiplayer work starts.

## Phase 4: content and character system
- [ ] (S) Remove `core/studio_content.rs` download (setup.rbxcdn.com), `--install-studio-content`, `RUSTUDIO_STUDIO_DIR`
- [ ] (L) Own default content: fonts, textures, sounds, terrain colours, sky, `studs` texture, particles (own or CC0, credited)
- [ ] (L) Own character system (detail and milestones C1-C6 in `docs/CHARACTER-SYSTEM.md`): blocky rig, own meshes, own animations (idle, walk, run, jump, fall, climb, swim)
- [ ] (M) Own default scripts: Animate, controls, camera, health, respawn (rewritten, Humanoid API kept); controls+camera landed as `kits/third_person/RustudioControls.lua` (added at Play when no Studio content and no own PlayerModule); Animate, health, respawn still open
- [ ] (M) Starter Kits (Third-Person and Empty done: chosen on the Start Page, scripts saved with the place; First-Person, Top-Down, Platformer open): replaceable templates (Third-Person, First-Person, Top-Down, Platformer, No-Character) with own character, controls and camera scripts, chosen in New Place and copied into `StarterPlayerScripts`; `CharacterAutoLoads` off gives a game with no character
- [ ] (S) Procedural animations in Luau (idle, walk, jump, fall) so no animation asset is needed
- [ ] (M) Own in-game GUI set (optional, replaceable): chat, player list, health bar, backpack, emote menu, top bar; `StarterGui:SetCoreGuiEnabled` kept
- [ ] (S) Remove Roblox avatar/catalog loading (`GetCharacterAppearanceAsync`, HumanoidDescription from web); description stays local
- [ ] (S) Delete `assets/legacy-content.tsv`, Roblox `ReflectionMetadata.xml` dependence, `CREDITS.md` Roblox entries
Done when: a fresh checkout runs with no downloaded content and no Roblox-owned file.

## Phase 5: asset URI scheme and asset pipeline
- [ ] (S) Decide the scheme: `asset://relative/path` (project files) and `assetid://N` (manifest id), drop `rbx*://`
- [ ] (M) Replace `rbxasset://` (219), `rbxassetid://` (111), `rbxtemp://` (58), `rbxthumb://` (8), `rbxlocaltheme://`
- [ ] (M) Asset manifest: ids map to project files; import pipeline for images, meshes (FBX/OBJ/GLB), audio, fonts
- [ ] (M) Asset Manager panel again, local only (import, rename, usage, unused list)
- [ ] (S) Keep a one-way converter from `rbx*` strings in imported `.rbxl/.rbxm` files (optional, off by default)
Done when: `grep -rE "rbx(asset|assetid|temp|thumb)://" crates src` is empty.

## Phase 6: formats, DOM, class catalog
- [ ] (M) Own project/scene format (`.scene` + folder project), versioned, diff-friendly text option
- [ ] (M) Decide: keep `.rbxl/.rbxm` import only, or drop. Keep Rojo-style `*.project.json` only if we adopt it for ourselves
- [ ] (L) Replace `api-dump.json` with our own class/property catalog generated from the engine; later replace `rbx_dom_weak` if needed
- [ ] (S) Move Roblox-measured numbers in `mechanics.json` to our own tunables file
Done when: the engine builds and runs with our own catalog and format; Roblox formats are optional import.

## Phase 7: branding and naming
- [ ] (S) New product name; rename crates/binary only if wanted (`rustudio` is fine as a codename)
- [ ] (S) Remove "Roblox", "Studio", `rbx` from user-facing strings, window titles, paths, installers (`install.sh`, `tools/`)
- [ ] (S) Own logo and icons; remove Roblox screenshots from `docs/`
- [ ] (M) Rewrite README and docs: `UI-PARITY.md`, `STUDIO-PANELS.md`, `AUTH.md`, `TEAMCREATE.md`, `BUILTIN_PLUGINS.md`; delete the obsolete ones
Done when: a legal read-through finds no Roblox name, asset or protocol.

## Phase 8: data and storage (new, see docs/DATA-AND-SERVERS.md)
- [ ] (M) `DataProvider` trait: Get, Set, Update (atomic, retried), Remove, List, with budgets/errors like DataStoreService
- [ ] (M) Local provider (default): per-game folder in the OS user-data dir, atomic writes, schema version, backups
- [ ] (S) SQLite provider (optional, for larger data)
- [ ] (M) HTTP provider: our REST contract so any backend can implement it (own server, Supabase Edge Function, Cloud Run)
- [ ] (M) Ready-made adapters: Supabase (PostgREST + RLS), Firebase (Firestore REST), PlayFab/Nakama later
- [ ] (S) Keep the Roblox-like Lua API (`DataStoreService:GetDataStore`, `GetAsync`, `SetAsync`, `UpdateAsync`, `IncrementAsync`) on top of providers
- [ ] (S) Provider choice in Game Settings and per build profile (editor, local test, release)
- [ ] (S) Secrets rules: no service keys in the client; docs and lint that warns on embedded keys
- [ ] (S) Steam Cloud friendly: saves in one folder, no absolute paths
Done when: a single-player game saves and loads with no setup, and the same code runs against an HTTP provider.

## Phase 9: multiplayer and servers (new)
- [ ] (M) Single-player/offline mode is the default; networking is off unless the game enables it
- [ ] (L) Own transport (UDP with reliability, QUIC or ENet-like) behind a `Transport` trait; WebSocket for web
- [ ] (L) Replication on top of the existing client/server model (RemoteEvent, RemoteFunction, property replication, ownership)
- [ ] (M) Listen server (host plays and serves) for friends/LAN; Steam relay and P2P adapter
- [ ] (M) Dedicated server: headless build `--server`, same game code, Docker image, health endpoint, config via env
- [ ] (M) Auth hooks: Steam ticket validation, custom JWT, anonymous guest
- [ ] (S) Matchmaking hooks: simple lobby/room API, adapters for Steam lobbies, own backend
- [ ] (M) Lag tools: prediction/interpolation helpers, network simulator, profiler counters
Done when: two clients and a dedicated server play a sample game across machines.

## Phase 10: build, export and publish (new)
- [ ] (M) Export: standalone player for Windows, Linux, macOS (assets packed, scripts bundled, icon, version)
- [ ] (M) Build profiles: dev, release; client, server, single-player
- [ ] (M) Steam: Steamworks bindings (init, achievements, stats, cloud, overlay, rich presence), depot upload docs
- [ ] (S) itch.io and web export notes (web later)
- [ ] (S) Crash reporting hook and log folder per game
Done when: a sample game exports and runs on a clean machine without the editor.

## Phase 11: codebase hygiene (new, see docs/CODEBASE-AUDIT.md)
- [ ] (M) Split giant files (runtime.rs 11k, render.rs 9k, runtime_ext.rs 8.7k, physics.rs 6.8k, play.rs 6.2k, ltypes.rs, api_stubs.rs, gui*.rs, assets.rs)
- [ ] (M) Group the flat `src/` (56 top-level files) into modules: `editor/`, `panels/`, `plugin_host/`, `project/`, `viewport/`, `tools/`
- [ ] (M) One `paths` module for every filesystem location; remove hardcoded `~/.local/share/rustudio`, `/home`, `/tmp` strings
- [ ] (M) One `config` module for constants and the 312 `RUSTUDIO_*` env switches: documented, typed, default-off debug flags
- [ ] (M) Remove magic ids (1320 numeric literals): move template/asset ids to data files or delete with the Roblox content
- [ ] (L) Replace `.unwrap()` in non-test code with errors or `expect` with a reason (about 2500)
- [ ] (S) Delete stale dirs: `checks/toolbox`, `checks/plugins` leftovers, `tools/fidelity` if tied to Roblox captures, `examples/` that need Roblox
- [ ] (S) `AGENTS.md` and `docs/DEVELOPING.md` refreshed for the new layout
Done when: no file over 3000 lines, `src/` has at most 15 top-level files, and clippy passes.

## Phase 12: verification and release
- [ ] (S) CI grep gate: fail on `rbx(asset|assetid|temp|thumb)://`, `roblox`, `rbxcdn`, `ROBLOSECURITY` outside an allow-list
- [ ] (M) Offline test: editor starts, new place, Play, save/load, export with the network disabled
- [ ] (M) Self-test suite pruned to remaining features and green
- [ ] (S) Release job: Linux and Windows artifacts exist (manual dispatch); macOS and tagged releases open
- [ ] (S) Legal pass: no Roblox-owned asset, name, logo or protocol; keep MIT/Apache notices

## Suggested order
1. Phase 1 and 2 leftovers (small, fast CI loops)  2. Phase 3b vertical slice  3. Phase 4 and 5 (content, URIs; the long part)
4. Phase 8 (data) and Phase 11 hygiene in parallel  5. Phase 9 (multiplayer)  6. Phase 10 (export/Steam)  7. Phase 6, 7, 12
