# SanctuaryCraft

**Pure-Rust, local-first governed memory sanctuary, provenance/taint tracker, human-gated egress vault, and capability-scoped MCP/A2A handoff engine.**

Part of the **Sovereign Craft Suite / Agent Control Plane Trio** (alongside `AuditCraft` and `SpringboardCraft`).

---

## Why SanctuaryCraft?

When agents share unguarded memory stores or delegate tasks across MCP/A2A boundaries, two failure modes emerge immediately: private context leaks out of local scope, and untrusted external text percolates transitively into downstream workers ("interbotnet confused-deputy escalation").

SanctuaryCraft enforces governance **below the LLM prompt layer** in a zero-dependency Rust + SQLite `WAL` + `FTS5` vault:

- **Strict Privacy Tiers:** Every memory lives in `private_sanctuary`, `swarm_shared`, or `export_candidate` with caller ceiling and scope-prefix isolation.
- **Provenance & Taint Tracking:** Every row records `source_actor`, `trust_tier` (`human_verified`, `local_agent`, `remote_peer`, `untrusted_external`), and `BLAKE3` digest. Derived artifacts inherit the lowest trust tier.
- **Human Egress Diff Gate:** Agents can stage sanitized exports via `sanctuary_propose_export`, but approval (`decide_export`) is strictly a human CLI/GUI action -- never exposed to autonomous MCP self-approval.
- **Capability-Attenuated Handoff Envelopes:** Keyed `BLAKE3` envelopes bind every cross-node delegation to explicit `allowed_tools`, hard `ttl_ms`, `budget_cap_micro_usd`, and `max_hops` (`0` = `no_re_delegation`).

---

## Feature Matrix (Implementation Honesty Standard)

| Feature | Status | Notes |
|---|---|---|
| Tiered SQLite `WAL` + `FTS5` memory vault (`private_sanctuary`/`swarm_shared`/`export_candidate`) | `Implemented` | `sanctuarycraft-core::store` |
| Provenance & lowest-trust taint inheritance | `Implemented` | `TrustTier::combine` + `BLAKE3` digests |
| Append-only `memory_mutations` table with SQL mutation-blocking triggers | `Implemented` | `BEFORE UPDATE`/`BEFORE DELETE` abort |
| Human-gated `export_staging` queue (blocked from MCP self-approval) | `Implemented` | CLI + `egui` Egress Diff View |
| Signed capability-scoped `handoff_envelopes` with TTL & hop-limit verifier | `Implemented` | Rejects tampered, expired, or over-hop envelopes |
| CLI (`--json`) + MCP `2026-07-28` stdio server (`sanctuarycraft-mcp`) | `Implemented` | 8 MCP tools; pure JSON-RPC on `stdout` |
| Native `egui 0.37` Vault & Egress Console + embeddable `SanctuaryCraftView` | `Implemented` | High-contrast Light/Dark, `Ctrl+Wheel` zoom, `--smoke` |
| Local neural embeddings + Reciprocal Rank Fusion (`RRF`) | `Planned` | v0.2.0 |
| Live A2A v1.0 `.well-known/agent-card.json` HTTP transport | `Planned` | v0.2.0 |

---

## Quick Start

```powershell
# Launch desktop console (incremental build + run)
.\start.ps1

# Headless CI smoke (app + CLI on throwaway DB)
.\start.ps1 -Smoke

# Seed demo sanctuary (3 tiers + tainted snippet + pending egress + signed envelope)
cargo run -p sanctuarycraft-mcp -- demo --json

# Run as an MCP 2026-07-28 stdio server
cargo run -p sanctuarycraft-mcp -- mcp
```

---

## Documentation & Licensing

- **Product Requirements:** [docs/PRD.md](docs/PRD.md)
- **Agent Guidelines:** [AGENTS.md](AGENTS.md)
- **Changelog:** [CHANGELOG.md](CHANGELOG.md)
- **License:** Dual-licensed under **MIT OR Apache-2.0** ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)). See [NOTICE](NOTICE) and [ATTRIBUTION.md](ATTRIBUTION.md).
