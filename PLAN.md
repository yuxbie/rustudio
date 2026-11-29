# Roblox-free rustudio: removal plan

Goal: a standalone game engine and editor whose UI, workflow and scripting API match Roblox Studio 1:1,
with no dependency on Roblox services, content, assets or branding. Games made with it are our own.

Decisions
- Keep `rbx_dom_weak`, `rbx_reflection`, `rbx_types` as the internal DOM and class catalog.
- Keep the Studio-style API (Instance, Part, Workspace, Players, ...) and the Luau VM.
- No Roblox login, cloud, marketplace, Team Create or telemetry.
- CI: `.github/workflows/build.yml` runs `cargo check` with a cargo/target cache; release build on demand.

Legend: [x] done, [ ] todo

## Phase 0: tooling
- [x] Fork imported into yuxbie/rustudio, upstream history dropped, licenses kept
- [x] GitHub Actions workflow with `rust-cache` (cache-on-failure), system deps (libudev etc.)
- [x] CI publishes `check.log` to the `ci-log` branch for fast error loops
- [x] `cargo check --workspace` green after stage 5

## Phase 1: UI and services layer (src/)
- [x] Remove Toolbox panel and its tab, drag-drop into Explorer/viewport, CLI
- [x] Remove Plugin Store (Manage Plugins, publish, local save) and its permission prompts
- [x] Remove account UI, cloud (Open/Save to Roblox), join UI, Team Create live modules
- [x] Remove Asset Manager panel and ribbon/menu wiring
- [x] Remove MCP server, bridge and Roblox upload tools (kept only project/tree helpers used by File Sync)
- [x] Remove self-tests for account and cloud
- [x] Remove CLI flags `--team-create`, `--open-roblox`, `--roblox-picker`, `--local-copy`
- [x] Replace cloud layer with an inert shim (`src/cloud_ui.rs`) so the rest compiles
- [x] Rewrite Start Page: local only (New, Open file, Recent), drop Experiences/Groups/Shared lists
- [x] Rewrite Experience Settings as local game settings (own fields, no Roblox web), keep `secrets` helpers
- [ ] Remove `cloud_ui.rs` shim (now only inert Editor methods and fields; its Roblox types go with the account crate) and every `Editor.cloud` use (game_settings_ui, start_page, studio_actions, studio_ribbon, viewport, studio_hooks)
- [x] Remove `Document.cloud` / `CloudOrigin` from core, `PendingAction::OpenCloud`, `restart` cloud branch
- [x] Remove Save/Publish to Roblox actions, Team Create and Collaborate ribbon buttons
- [ ] Remove remaining dead menu items (Toolbox, Asset Manager, Manage Plugins entries in studio_ui menus)
- [ ] Remove File Sync live (Team Create) paths: `live_watch`, commits, drafts, `LiveActivity`
- [ ] Delete `src/update.rs` self-update from Roblox-hosted/upstream releases if it points there; add own update channel or none
- [x] Delete `group_icons.rs` (thumbnail fetch) and `start_page/group_cache.rs`

- [x] Cross-place teleport download removed (play_teleport only reuses the open place)

- [x] Character builder (Roblox outfits/friends/search) removed; plugin model upload (SaveSelectedToRoblox) returns an error
- [ ] Delete `core/offline.rs` once nothing names its types (Client, Session, Downloader, data, assets_cloud, characters, avatar)

## Phase 2: engine domains (crates/rustudio-engine)
- [x] Replace `web_social*` (Marketplace, Social, Teleport, Group, Moderation, Ads, ...) with a no-op stub
- [ ] Delete the `web_social` stub and unregister it from `domains/mod.rs`, `runtime.rs`, `play_teleport.rs`, `security.rs`
- [x] DataStore/MessagingService/AssetService/Players web/avatar web now answer "not available" through `core::offline`
- [ ] DataStoreService / OrderedDataStore / MemoryStore: local on-disk backend only (keep `data_local`, `data_memory`), drop cloud backend and `data_messaging` (MessagingService)
- [ ] `assets_cloud_web`, `avatar_web`, `players_chat_web`: delete; Players avatar/appearance becomes local
- [ ] Remove Roblox identity assumptions: user ids from login, `GetUserThumbnailAsync`, friends, groups, badges, `GamePassService`
- [ ] HttpService: keep generic HTTP (ureq), drop Roblox-specific allow-lists and auth injection
- [x] Replace `rustudio_account` use in `avatar.rs`, `game_avatar.rs` and player crate (`rustudio-player/account.rs`)

## Phase 3: network and account crates
- [x] Delete `crates/rustudio-account` (OAuth, `.ROBLOSECURITY`, Open Cloud, catalog, publish)
- [x] Delete `crates/rustudio-net` (matchmaker, QUIC `RbxTransport`, RUPP, CloudEdit, session crypto)
- [x] Remove their workspace entries and dependencies; drop unused deps (`rustls` vendor patch, `tungstenite` if unused)
- [ ] Design our own multiplayer later (separate project; not Roblox protocol compatible)

## Phase 4: content and assets
- [ ] Remove `core/studio_content.rs` download from `setup.rbxcdn.com` and `--install-studio-content`
- [ ] Remove `RUSTUDIO_STUDIO_DIR` / `default_scripts::studio_dir()` coupling (properties, panels, selftest, player)
- [ ] Replace Roblox-owned content with our own or openly licensed: fonts, meshes, textures, sounds, terrain colors, `studs.dds`, sky/skybox
- [ ] Replace default scripts: PlayerModule/camera/controls, animate, health, chat; rewrite from scratch
- [ ] Replace default characters (R6/R15 `.rbxm`) with our own rigs
- [ ] Remove `assets/legacy-content.tsv` and `ReflectionMetadata.xml` dependence on Roblox Studio files; generate our own metadata
- [ ] Delete `CREDITS.md` entries for Roblox content; add credits for replacements
- [x] Core asset loader network layer cut: remote downloads return "unavailable" through inert `core::offline` stand-ins
- [ ] Core asset loader (`core/assets.rs`): delete the dead download scheduler, rbxthumb/product-info fetchers; local files only (project assets, embedded defaults)

## Phase 5: URI schemes, formats, naming
- [ ] Introduce own asset URI scheme (for example `asset://`, `assetid://` -> local asset table) and `rbxtemp://` equivalent
- [ ] Replace `rbxasset://` (224 uses), `rbxassetid://` (132), `rbxtemp://` (58), `rbxthumb://` (8), `rbxlocaltheme://` (11)
- [ ] Define our own scene/project format (`.scene`); keep `.rbxl/.rbxm` import only as an optional converter or drop it
- [ ] Keep Rojo-style `*.project.json` only if we adopt it for ourselves; otherwise rename
- [ ] Remove `api-dump.json` dependence: own class/property catalog generated from our engine
- [ ] Move `mechanics.json` numbers that are Roblox measurements into our own tunables
- [ ] Rename crates, binary and strings: no "Roblox", "Studio" or `rbx` in user-facing text or paths
- [ ] Replace icons, logo, window title, installers (`tools/linux|macos|windows`) with our own branding
- [ ] Rewrite README, docs (`UI-PARITY.md`, `TEAMCREATE.md`, `PROTOCOL.md`, `BUILTIN_PLUGINS.md`); drop Roblox screenshots

## Phase 6: plugins and scripting
- [ ] Keep Plugin API host (Studio-like), remove Roblox permission/store assumptions
- [ ] Rename Roblox-specific Lua globals and services only where they expose Roblox web features
- [ ] Rewrite built-in suite plugins that depend on Roblox services (Toolbox, Asset Manager natives, TOOLBOX_ID / ASSET_MANAGER_ID registrations)
- [ ] Review Luau patches in `vendor/luau0-src` (Luau itself is MIT, keep)

## Phase 7: verification and release
- [ ] Grep gate in CI: fail if `rbx*://`, `roblox`, `rbxcdn`, `ROBLOSECURITY`, `rustudio_account|net` appear outside an allow-list (`rbx_*` crate names)
- [ ] Offline run test: editor starts, new place, Play, save/load with network disabled
- [ ] Self-test suite trimmed to remaining features and passing in CI
- [ ] Release build job (Linux first), upload artifact; add Windows/macOS jobs later
- [ ] Legal pass: confirm no Roblox-owned assets, names or logos remain; keep MIT/Apache notices for upstream and vendored crates
