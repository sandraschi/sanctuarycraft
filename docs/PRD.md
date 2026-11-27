---
title: "PRD: SanctuaryCraft"
category: project
status: building
audience: internal
last_updated: 2026-11-27
---

# PRD: SanctuaryCraft

## 0. One Paragraph

SanctuaryCraft is a pure-Rust, local-first governed memory vault and cross-node delegation boundary for sovereign multi-agent systems. Backed by embedded SQLite `WAL` + `FTS5` with zero cloud lock-in, it partitions agent memory into strict privacy tiers (`private_sanctuary`, `swarm_shared`, `export_candidate`), tracks cryptographic provenance and untrusted-input taint below the LLM prompt layer, requires explicit human approval in an Egress Diff Queue before private context can leave local scope, and issues/verifies capability-attenuated MCP/A2A handoff envelopes with hard TTLs, tool allowlists, budget caps, and `no_re_delegation` bounds.

## 1. Problem and Users

- **Operator problem today:** Ephemeral chat windows forget durable context, while shared markdown folders and unguarded blackboards allow private workstation context to leak across trust boundaries and let untrusted external text (poisoned repo READMEs, issue comments, remote peer summaries) percolate transitively into downstream workers ("interbotnet confused-deputy escalation").
- **Agent users:** Local agents on Goliath (Claude Code, Antigravity, OpenCode, Cursor, Fritz `fleet-agent-mcp`, `SpringboardCraft` triggers) calling `sanctuary_store_memory`, `sanctuary_recall`, `sanctuary_propose_export`, and `handoff_issue_envelope` / `handoff_verify_receipt` over MCP `2026-07-28` stdio.
- **Human users:** Primary operator Sandra Schipal reviewing staged egress diffs, pruning/redacting stale or tainted memories, and auditing capability envelopes in the native `egui` desktop console (`sanctuarycraft`).

## 2. Premise Check (Six Questions)

1. **Why a standalone repo rather than inside `databasecraft` or `advanced-memory-mcp`?** `databasecraft` is a general SQLite/vector studio and `advanced-memory-mcp` is a Python markdown knowledge graph. Neither enforces privacy-tier ceilings, taint propagation, human-only egress diff approvals, or cryptographically verified capability-attenuated handoff envelopes.
2. **Status quo alternative:** Flat markdown notes, raw RAG vector DBs, or unguarded MCP/A2A message passing. None provide deterministic below-prompt taint isolation or non-transitive capability attenuation.
3. **Why now (2026-11-27)?** Second pillar of the Sovereign Agent Control Plane Trio (alongside `AuditCraft` and `SpringboardCraft`), directly addressing interbotnet transitive prompt-injection risks as MCP and A2A v1.0 ecosystems mature.
4. **Smallest concrete proof of value:** Proving via deterministic tests and UI that: (a) a `swarm_shared` caller cannot read `private_sanctuary` rows, (b) combining `human_verified` + `untrusted_external` content inherits `untrusted_external` taint, (c) autonomous MCP cannot self-approve `export_staging`, and (d) expired, tampered, or over-hop handoff envelopes are rejected.
5. **What fails if we skip it?** `SpringboardCraft` triggers and cross-node peers have no governed context boundary or signed capability envelopes.
6. **Reversibility:** Single local SQLite file (`sanctuarycraft.db`) with open schema and JSON export; zero cloud dependencies.

## 3. Prior Art and Upstream

| Thing | Relationship | Version / License | Notes |
|---|---|---|---|
| `auditcraft` | Companion causal ledger | MIT OR Apache-2.0 | Receives mutation, egress, and envelope audit events |
| `springboardcraft` | Companion zero-watt scheduler | MIT OR Apache-2.0 | Consumes bounded context slices and capability scopes |
| `tethercraft` | Encrypted LAN/Tailscale transport | MIT OR Apache-2.0 | Carries signed SanctuaryCraft envelopes between nodes |
| `advanced-memory-mcp` | Read-only human knowledge bridge | Legacy Python (NSSM 10705) | Curated notes stay there; SanctuaryCraft owns agent runtime governance |
| `storytold/craft-libs` | Adopt Tier A leaf crates (post-v0.1) | MIT OR Apache-2.0 | `craft-atomic`, `craft-mcp-server`, `craft-testkit`, `craft-openpgp` |

## 4. Goals (Testable)

1. **Zero-panic, zero-unsafe core:** `cargo clippy --workspace --all-targets --all-features -- -D warnings` with `#![forbid(unsafe_code)]` and `deny(unwrap_used, expect_used, panic, todo, unimplemented)`.
2. **Strict privacy-tier & scope isolation:** Queries specify `(caller_max_tier, scope_prefix)`; `private_sanctuary` entries are never returned to `swarm_shared` or `export_candidate` callers.
3. **Deterministic provenance & taint tracking:** Every memory carries `source_actor`, `trust_tier`, `blake3_hash`, and `taint_combine` always propagates the lowest trust tier.
4. **Append-only mutation history:** `memory_mutations` has SQLite `BEFORE UPDATE` and `BEFORE DELETE` triggers blocking tampering.
5. **Human sovereignty on egress:** `sanctuary_propose_export` stages a diff in `export_staging`; approval (`decide_export`) is strictly blocked from MCP and requires explicit human CLI/GUI action.
6. **Capability-attenuated handoff envelopes:** Issue and verify keyed `BLAKE3` envelopes enforcing `allowed_tools`, `ttl_ms`, `budget_cap_micro_usd`, and `max_hops` (`0` = `no_re_delegation`).
7. **Zero-port desktop & MCP parity:** Zero network ports bound; CLI (`--json`), MCP `2026-07-28` stdio, and `egui 0.37` desktop console (`--smoke`, Light/Dark high contrast, `Ctrl+Wheel` zoom) share `sanctuarycraft_core::dispatch`.

## 5. Non-Goals

- Cloud sync, hosted vector databases, or multi-tenant SaaS auth (permanently out of scope).
- Local neural embeddings + Reciprocal Rank Fusion (`RRF`) (deferred to v0.2 after FTS5 baseline).
- Live A2A v1.0 HTTP `.well-known/agent-card.json` server (deferred to v0.2).
- `CSECraft` automated secret-scanner hook on `export_staging` (deferred to v0.2).

## 6. Surfaces

- [x] Core library (`crates/sanctuarycraft-core`) -- SQLite `WAL` + `FTS5`, privacy tiers, taint engine, append-only `memory_mutations`, `export_staging`, `handoff_envelopes`, `Command::dispatch`
- [x] Storage (`sanctuarycraft.db`, SQLite `WAL` in `%LOCALAPPDATA%\SanctuaryCraft\` or `--db <PATH>`)
- [x] MCP server (`crates/sanctuarycraft-mcp`, MCP `2026-07-28` stdio, 8 tools; `decide_export` intentionally excluded from MCP)
- [x] CLI verbs (`sanctuarycraft-mcp store|recall|redact|propose-export|decide-export|exports|issue-envelope|verify-envelope|demo|mcp`)
- [x] `egui` desktop app (`crates/sanctuarycraft-app`, `sanctuarycraft` binary + embeddable `SanctuaryCraftView`, `--smoke`)
- [x] Fleet launchers (`start.ps1`, `scripts/craft.config.psd1`, `mcp-central-docs/starts/sanctuarycraft-start.bat`)

## 7. Security & Hostile-Input Boundary

- Bounded `content` (`<= 512 KiB`), bounded identifiers (`<= 256` bytes), safe FTS5 query quoting, clamped query limits (`1..=2000`).
- Envelopes reject empty `allowed_tools`, expired `expires_at_ms`, tampered `signature_digest`, and `hop_count > max_hops` (`no_re_delegation`).
- Redacted memories (`redacted_flag = 1`) are excluded from recall by default while preserving their mutation audit trail.
