# SanctuaryCraft Help & Operator Manual

## 1. Get Started
1. **Launch:** Run `.\start.ps1` (or `mcp-central-docs\starts\sanctuarycraft-start.bat`).
2. **Seed Demo Vault:** Click **Seed Demo** to populate `private_sanctuary`, `swarm_shared`, an `untrusted_external` tainted snippet, a pending export diff, and a signed handoff envelope.
3. **Test Privacy-Tier Isolation:** Switch the Caller Tier View between `private_sanctuary` and `swarm_shared` to see how private rows disappear from lower-privilege callers.
4. **Review Egress Diffs:** Open **Egress Diff Queue** in the left sidebar and click **Approve Egress (Human)** or **Reject Egress**. Autonomous MCP callers are strictly blocked from self-approving.
5. **Take an Atomic Backup:** Use `File -> Export Atomic WAL Snapshot...` (or `sanctuarycraft-mcp backup <path>`) for a LifeboatCraft-safe single-file SQLite snapshot.

## 2. Functions
- **Privacy-Tiered SQLite WAL + FTS5 Vault:** Enforces `tier_rank` ceilings (`export_candidate < swarm_shared < private_sanctuary`) and `scope_prefix` isolation.
- **Provenance & Taint Engine:** Lowest-trust inheritance (`TrustTier::combine`) prevents untrusted external text from masquerading as verified local knowledge.
- **Append-Only Mutation Ledger:** `memory_mutations` has SQLite `BEFORE UPDATE`/`BEFORE DELETE` triggers blocking tampering.
- **Capability-Attenuated Handoff Envelopes:** Keyed `BLAKE3` digests bind `allowed_tools`, `ttl_ms`, `budget_cap_micro_usd`, and `max_hops`.
- **Full Craft Workstation UI:** 9 trade-dress skins (including high-contrast Daylight Studio), hideable left navigation sidebar, hideable right AI Chat (`Ctrl+J`) & Metadata sidebar, and full LLM Settings.

## 3. Usage (GUI, CLI & MCP)
- **GUI:** `.\start.ps1` or `.\start.ps1 -Smoke`.
- **CLI (`--json`):** `sanctuarycraft-mcp demo|store|recall|redact|propose-export|decide-export|exports|issue-envelope|verify-envelope|backup|skills`.
- **MCP `2026-07-28` Stdio:** `sanctuarycraft-mcp mcp` (10 tools + `skill://sanctuarycraft-workflow/SKILL.md` resource).

## 4. Tips & Tricks
- Press **`Ctrl+K`** for Command Palette, **`Ctrl+J`** for the right AI Chat / Metadata dock, **`Ctrl+B`** to hide/show the horizontal tab bar, and **`Ctrl + Mouse Wheel`** to zoom.
- Set `SANCTUARY_SIGNING_KEY` in the environment on Goliath to bind handoff envelope signatures to a host-specific secret without storing keys in the database.

## 5. Common Pitfalls & Safety
- **Never raw-copy `sanctuarycraft.db` while active:** Use `sanctuarycraft-mcp backup <dest>` (`VACUUM INTO`) or VSS-quiesced LifeboatCraft snapshots so the `memory_mutations` audit table is never split across WAL checkpoints.
- **Tainted memories are hidden from recall by default:** Pass `--include-tainted` only when explicitly auditing external/peer inputs.

## 6. Planned Extensions
- v0.2: Local neural embeddings + Reciprocal Rank Fusion (`RRF`).
- v0.2: Live A2A v1.0 `.well-known/agent-card.json` transport and `CSECraft` secret-scanner gate on `export_staging`.

## 7. Other Crafts
| Craft App | Relationship |
|---|---|
| `AuditCraft` | Receives causal telemetry events for memory mutations, egress approvals, and envelope verifications. |
| `SpringboardCraft` | Reads bounded context slices and capability scopes when firing scheduled triggers. |
| `TetherCraft` | Encrypted LAN/Tailscale transport for cross-node handoff envelopes. |
| `LifeboatCraft` | Backs up SanctuaryCraft's SQLite WAL vault via `VACUUM INTO` / VSS snapshots. |
