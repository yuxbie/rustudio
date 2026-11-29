# Data and servers: design

Roblox hosts everything (saves, servers, matchmaking). A normal engine does not. Unity, Unreal and Godot give you
local saving, networking primitives and HTTP; the backend is the developer's choice. We do the same, with good defaults.

## Three layers
1. Local saves (default). A single-player game needs nothing: data goes to the player's machine.
   - Folder: Windows `%APPDATA%/<Game>`, macOS `~/Library/Application Support/<Game>`, Linux `~/.local/share/<Game>`.
   - Atomic write (temp file + rename), schema version, rolling backup. Steam Cloud can sync that folder.
2. Data providers (pluggable). One Lua API, several backends.
   - `DataStoreService:GetDataStore(name)`, `GetAsync`, `SetAsync`, `UpdateAsync`, `IncrementAsync`, `RemoveAsync`.
   - Providers: Local (default), SQLite, HTTP (our REST contract), Supabase, Firebase, later PlayFab/Nakama.
   - Chosen in Game Settings and per build profile: editor test uses Local, release can use HTTP/Supabase.
3. Networking (opt-in). Off by default.
   - Listen server: one player hosts (LAN, friends, Steam relay).
   - Dedicated server: the same game, headless (`--server`), in Docker on any VPS or game-hosting service.
   - The client never holds service keys; it talks to the game server, or to a backend with a per-user token.

## How other engines do it
- Unity: PlayerPrefs/JSON in `persistentDataPath`; Netcode/Mirror/Photon/Fish-Net for networking; Unity Gaming Services,
  PlayFab, Firebase or Supabase through SDK or REST for cloud data.
- Unreal: SaveGame objects locally; built-in replication and dedicated servers; Online Subsystem plugins (Steam, EOS).
- Godot: `user://` files; high-level multiplayer (ENet/WebSocket/WebRTC); `HTTPRequest`, Nakama or Supabase add-ons.
So yes, this is the usual model: local save + network primitives + HTTP, backend of your choice.

## Rules for developers (shown in docs and editor warnings)
- Never ship a Supabase service-role key or Firebase admin credential in a game build. Use row-level security with
  per-user tokens, or put the key on your game server and let clients call the server.
- Trust the server, not the client: validate purchases, currency, inventory on the server.
- Anonymous guests are fine; link to Steam/other identity later.
- Cloud saves need conflict rules: last-write-wins by default, `UpdateAsync` for atomic changes.

## HTTP provider contract (draft)
- `GET /v1/stores/{store}/keys/{key}` returns `{ value, version }` or 404.
- `PUT /v1/stores/{store}/keys/{key}` with `{ value, expectedVersion? }` returns `{ version }` or 409.
- `DELETE /v1/stores/{store}/keys/{key}`; `GET /v1/stores/{store}/keys?prefix=&cursor=`.
- Auth: `Authorization: Bearer <token>` issued by the game's auth (Steam ticket exchange, guest, own login).
Supabase and Firebase adapters map the same calls to PostgREST and Firestore REST.

## Open decisions
- Transport: build on `quinn` (QUIC) or an ENet-like UDP library; WebSocket for web builds.
- Replication scope: reuse the existing Roblox-style client/server replication code over our transport.
- Whether to ship a reference dedicated-server template (Docker + health check) in `examples/`.
