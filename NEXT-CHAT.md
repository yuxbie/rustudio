# Prompt for a new chat (paste as the first message)

I am continuing a long project. Repo: https://github.com/yuxbie/rustudio (mine, private). It is a fork of
github.com/rippelz/rustudio (a native Rust Roblox Studio clone). Goal: remove ALL Roblox dependency (services, content,
assets, rbx*:// URIs, branding, protocol) and turn it into my own game engine whose editor UI and Luau API match
Roblox Studio 1:1. People will make their own games with it and ship to Steam or anywhere; data is local by default
with pluggable providers (Supabase, Firebase, own server), multiplayer is opt-in with our own transport.

Read first, in the repo: PLAN.md (master plan with done/todo checkboxes), docs/DATA-AND-SERVERS.md,
docs/CODEBASE-AUDIT.md, STRIP-STATUS.md. Continue from the first unchecked item in the suggested order.

How we work: there is no local Rust toolchain; GitHub Actions is the compiler. Push to `main`, then read the file
`check.log` on branch `ci-log` (GitHub contents API, ref=ci-log); its commit message contains the pushed short SHA.
Fix errors in batches, repeat until `cargo check --workspace` is green. The workflow is
.github/workflows/build.yml (cargo cache enabled). Keep CI green at every push.

Rules: only touch yuxbie/rustudio. Do not store or echo my GitHub token. In code, avoid unnecessary comments; short
professional English comments only. Finish tasks quickly with minimal token use. Reply in Turkish. Deliver a zip when I
ask for a code snapshot. Update PLAN.md checkboxes after every step.

Please connect to my GitHub (I will give a token with contents:write, workflow and actions:read for that one repo)
and continue with the next unchecked item in PLAN.md.
