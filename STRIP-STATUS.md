# Roblox strip status

CI (`cargo check --workspace`) is green at this commit.

Done:
- removed toolbox, plugin store, account/cloud/join UI, asset manager, MCP server/tools, Team Create live modules
- engine web_social (Marketplace/Social/Teleport...) stubbed out
- src/cloud_ui.rs is an inert offline shim (kept so Start Page / Experience Settings still compile)

Todo:
1. delete rustudio-account + rustudio-net crates; make start_page and game_settings_ui local-only, drop cloud_ui shim
2. core/assets.rs, data_store, data_messaging, assets_cloud_web, avatar_web, players_chat_web: local implementations
3. remove studio_content download + CREDITS.md; ship own default content
4. rbxasset/rbxassetid/rbxtemp/rbxthumb/rbxlocaltheme:// -> own scheme; rename Roblox/rbx strings
