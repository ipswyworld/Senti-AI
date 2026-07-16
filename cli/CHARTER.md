# CHARTER: cli/

**Scope:** The Developer Platform CLI.

**Status (corrected — this file previously said "currently completely empty", which was stale): real, built.**
`cli/src/main.rs` is a real `clap`-based binary (`senti-cli`) with 4 real subcommands
(`Login`, `DeployPlugin`, `TestPlugin`, `Status`), each delegating into
`commands/{login,deploy_plugin,test_plugin,status}` — not scaffolding.

**Existing sub-structure:** `commands/`, `config/`, `output/` — all real, wired via `#[path]`
into `main.rs` (not empty pre-scaffolding as this file previously claimed).

**Build note (audit finding, 2026-07-17):** `cli/Cargo.toml` declares its own empty
`[workspace]` table, which makes it a standalone Cargo workspace root — intentionally
excluded from the repo-root `Cargo.toml`'s `[workspace] members` list and from a plain
`cargo build`/`cargo check` run at repo root. This was undocumented until now. To build
the CLI: `cd cli && cargo build`. Rationale for keeping it standalone (rather than adding
it to the root workspace): the CLI is a distributable end-user binary with its own
dependency/version lifecycle (clap, reqwest client versions users may want to pin
independently of the rest of the monorepo), not a library other crates depend on.

**Canonical decision (Track 0):** builds on top of the SDKs already scaffolded in `sdk/` and the OpenAPI spec at repo root (`openapi.yaml`) — not a parallel API client.

**Backlog reference:** referenced in the Developer Platform track; ties to Plugin SDK (Track 2 [Backend] #29) once that exists, since a CLI is typically how developers scaffold/test plugins.

**Do not build here:** A new API client layer (→ `sdk/`, already scaffolded per language).
