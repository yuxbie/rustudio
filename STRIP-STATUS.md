# Roblox strip: status (stage 2, NOT compiling yet)

Done:
- removed src/{toolbox,plugin_store,account_ui,cloud_ui,join_ui,account_destination,cloud_mcp,live_*} + lib.rs mods
- app.rs: removed Tab::Toolbox, cloud/toolbox/plugin_store fields; plugins_tick/plugins_ui stubbed
- engine domains/web_social*: replaced by no-op stub (Marketplace/Social/Teleport/Group/etc.)

Todo (compiler-driven, run `cargo check --workspace`):
1. fix dangling refs: app.rs (toolbox_ui/tick/action, live_status, cloud, Harness roblox_* fields + CLI flags in main.rs), studio_actions.rs, asset_manager, viewport, core/doc.rs (CloudOrigin), rustudio_settings.rs
2. remove crates rustudio-account + rustudio-net (Cargo.toml workspace/deps); replace callers:
   core/assets.rs (asset download -> local files), render/matpack.rs, player/account.rs,
   engine: data_store, data_messaging, assets_cloud_web, avatar_web, players_chat_web, avatar.rs, game_avatar.rs
3. delete core/studio_content.rs download + CREDITS.md; ship own default content
4. rbxasset/rbxassetid/rbxtemp/rbxthumb/rbxlocaltheme:// -> own scheme; rename Roblox/rbx strings
Build needs Rust >= 1.95 (apt: rustc-1.97 cargo-1.97).
