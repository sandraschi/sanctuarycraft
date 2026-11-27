# Changelog

All notable changes to SanctuaryCraft are documented in this file.

## [Unreleased]

### Changed
- Deepened `HELP.md` into a 10-section operator manual with full CLI reference, MCP probe guide, trade-dress guide, troubleshooting matrix, and FAQ.

## [0.1.0-alpha.1] - 2026-11-27

### Added
- Initial 3-crate Pure-Rust ArtCraft workspace (`sanctuarycraft-core`, `sanctuarycraft-mcp`, `sanctuarycraft-app`).
- Tiered local-first SQLite `WAL` + `FTS5` memory sanctuary (`private_sanctuary`, `swarm_shared`, `export_candidate`) with scope-prefix and tier-ceiling isolation.
- Provenance and taint tracking (`human_verified`, `local_agent`, `remote_peer`, `untrusted_external`) with deterministic lowest-trust taint inheritance.
- Append-only `memory_mutations` audit table protected by SQLite `BEFORE UPDATE`/`BEFORE DELETE` triggers.
- Human-gated `export_staging` diff queue (blocked from autonomous MCP self-approval).
- Cryptographically keyed `BLAKE3` capability-scoped `handoff_envelopes` with explicit tool allowlists, TTL expiration, compute budget caps, and `max_hops` (`0` = `no_re_delegation`).
- Native `egui 0.37` Sanctuary Vault, Egress Diff Queue, and Handoff Inspector (`SanctuaryCraftView`) with Light/Dark high-contrast themes, `Ctrl+Wheel` zoom, and `--smoke`.
- Vendored `start.ps1`, `scripts/craft-common.ps1`, `scripts/craft.config.psd1`, and `mcp-central-docs/starts/sanctuarycraft-start.bat`.
