# AGENTS.md - SanctuaryCraft

This repository is part of the Sovereign Craft Suite (`D:\Dev\repos\mcp-central-docs`).

## Mandatory Invariants
1. **Rust Edition 2024, Zero Unsafe, Zero Panic:** `#![forbid(unsafe_code)]`, `clippy::unwrap_used = deny`, `expect_used = deny`, `panic = deny`, `todo = deny`, `unimplemented = deny`.
2. **3-Crate ArtCraft Seam:**
   - `crates/sanctuarycraft-core` (L1): Tiered SQLite `WAL` + `FTS5` memory vault, taint tracking, append-only `memory_mutations`, human-gated `export_staging`, signed `handoff_envelopes`, universal `Command::dispatch`. Zero UI/CLI/MCP dependencies.
   - `crates/sanctuarycraft-mcp` (L2): `clap` CLI + MCP `2026-07-28` stdio server. `stdout` in `mcp` mode is 100% pure JSON-RPC; logs go strictly to `stderr`.
   - `crates/sanctuarycraft-app` (L3): Pure-Rust `eframe`/`egui` Sanctuary Vault & Egress Diff Console + embeddable `SanctuaryCraftView`. Zero network ports.
3. **Human Sovereignty on Egress:** `sanctuary_decide_export` (approving promotions out of `private_sanctuary`) is strictly a human CLI/GUI action and MUST NEVER be exposed for autonomous agent self-approval over MCP.
4. **Append-Only Mutation Audit:** `memory_mutations` has SQL triggers blocking `UPDATE`/`DELETE`.
5. **No Sibling Path Dependencies:** Pin Git SHAs for any shared crates and commit `Cargo.lock`.
6. **egui & Hygiene:** High contrast in Light/Dark modes, `Ctrl + mouse wheel` zoom, `--smoke` exit 0, LF endings, single trunk (`main`), zero em dashes.
