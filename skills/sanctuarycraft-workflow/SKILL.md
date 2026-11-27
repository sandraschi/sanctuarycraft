---
name: sanctuarycraft-workflow
description: Use when storing tiered agent memories, recalling scope-bounded context, redacting poisoned entries, staging human-gated exports, or issuing/verifying signed MCP/A2A handoff envelopes.
---

# SanctuaryCraft Workflow Skill

SanctuaryCraft is a pure-Rust, local-first governed memory vault and cross-node delegation boundary backed by SQLite WAL + FTS5.

## Core Tools
- `sanctuary_store_memory`: Store a memory entry in `private_sanctuary`, `swarm_shared`, or `export_candidate` with explicit `trust_tier` and `BLAKE3` provenance.
- `sanctuary_recall`: Recall memories strictly bounded by `caller_max_tier`, `scope_prefix`, taint filter (`include_tainted: false` default), and FTS5 search.
- `sanctuary_redact_memory`: Redact a stale or poisoned memory while preserving the append-only `memory_mutations` audit trail.
- `sanctuary_propose_export`: Stage a sanitized diff into `export_staging` for human review (autonomous approval is blocked over MCP).
- `sanctuary_list_exports`: Inspect pending, approved, and rejected egress records.
- `handoff_issue_envelope`: Issue a keyed `BLAKE3` capability-attenuated handoff envelope with explicit `allowed_tools`, `ttl_ms`, `budget_cap_micro_usd`, and `max_hops` (`0` = `no_re_delegation`).
- `handoff_verify_receipt`: Verify an envelope's signature, TTL, and hop limit.
- `sanctuary_backup_snapshot`: Export an atomic SQLite `VACUUM INTO` snapshot safe for LifeboatCraft backup.
- `sanctuary_seed_demo`: Idempotently seed demo memories, a tainted snippet, a pending export diff, and a signed envelope.
- `sanctuary_skill_read`: Read bundled skills from inside the binary.
